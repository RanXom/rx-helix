//! Interactive search-and-replace, Vim's `:s/old/new/gc` spelled `x/old/new/gc`.
//!
//! Confirmation highlights every pending match by turning them into selections,
//! so the visual-mode palette (`ui.selection` / `ui.selection.primary`) is used
//! without any extra theme scopes. `y` replaces the current match and moves on,
//! `n` skips it, `a` replaces the rest, `l` replaces the current match and
//! stops, `q`/`Esc` stops.

use std::iter;

use helix_core::{Range, RopeSlice, Selection, SmallVec, Tendril, Transaction};
use helix_stdx::rope::{self, RopeSliceExt};
use helix_view::{document::Document, editor::Editor, graphics::Rect, DocumentId, ViewId};
use tui::buffer::Buffer as Surface;

use crate::{
    compositor::{Component, Context, Event, EventResult},
    ctrl, key,
};

/// One piece of a replacement template.
#[derive(Debug, Clone)]
pub enum Token {
    Literal(String),
    Group(usize),
    NamedGroup(String),
}

/// A parsed `x/pattern/replacement/[flags]` expression.
pub struct SubstituteSpec {
    pub pattern: String,
    pub replacement: Vec<Token>,
    /// Replace every match instead of only the first match of each line.
    pub global: bool,
    /// Ask for confirmation before each replacement.
    pub confirm: bool,
    pub ignore_case: bool,
    pub match_case: bool,
}

impl SubstituteSpec {
    pub fn parse(input: &str) -> anyhow::Result<Self> {
        let mut chars = input.chars();
        let delimiter = chars
            .next()
            .ok_or_else(|| anyhow::anyhow!("empty substitute expression"))?;

        let mut parts: Vec<String> = vec![String::new()];
        let mut escaped = false;
        for ch in chars {
            if escaped {
                if ch == delimiter {
                    parts.last_mut().unwrap().push(ch);
                } else {
                    parts.last_mut().unwrap().push('\\');
                    parts.last_mut().unwrap().push(ch);
                }
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == delimiter {
                parts.push(String::new());
            } else {
                parts.last_mut().unwrap().push(ch);
            }
        }
        if escaped {
            parts.last_mut().unwrap().push('\\');
        }

        if !(2..=3).contains(&parts.len()) {
            anyhow::bail!("invalid substitute: expected x/pattern/replacement/[flags]");
        }
        if parts[0].is_empty() {
            anyhow::bail!("empty substitute pattern");
        }

        let mut spec = Self {
            pattern: parts[0].clone(),
            replacement: parse_replacement(&parts[1]),
            global: false,
            confirm: false,
            ignore_case: false,
            match_case: false,
        };

        if let Some(flags) = parts.get(2) {
            for flag in flags.chars() {
                match flag {
                    'g' => spec.global = true,
                    'c' => spec.confirm = true,
                    'i' => spec.ignore_case = true,
                    'I' => spec.match_case = true,
                    other => anyhow::bail!("unknown substitute flag: {other}"),
                }
            }
        }

        Ok(spec)
    }
}

/// Parse the replacement side. Vim's `&` and `\1`..`\9` are supported, along
/// with the regex crate's `$1`, `${name}` and `$$`.
fn parse_replacement(input: &str) -> Vec<Token> {
    fn flush(literal: &mut String, tokens: &mut Vec<Token>) {
        if !literal.is_empty() {
            tokens.push(Token::Literal(std::mem::take(literal)));
        }
    }

    let mut tokens = Vec::new();
    let mut literal = String::new();
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\\' => match chars.next() {
                Some('n') => literal.push('\n'),
                Some('t') => literal.push('\t'),
                Some('r') => literal.push('\r'),
                Some(digit @ '0'..='9') => {
                    flush(&mut literal, &mut tokens);
                    tokens.push(Token::Group(digit as usize - '0' as usize));
                }
                Some('&') => literal.push('&'),
                Some('\\') => literal.push('\\'),
                // Vim drops the backslash for escapes it does not know.
                Some(other) => literal.push(other),
                None => literal.push('\\'),
            },
            '&' => {
                flush(&mut literal, &mut tokens);
                tokens.push(Token::Group(0));
            }
            '$' => match chars.peek().copied() {
                Some('$') => {
                    chars.next();
                    literal.push('$');
                }
                Some('{') => {
                    chars.next();
                    let mut name = String::new();
                    let mut closed = false;
                    for ch in chars.by_ref() {
                        if ch == '}' {
                            closed = true;
                            break;
                        }
                        name.push(ch);
                    }
                    if closed {
                        flush(&mut literal, &mut tokens);
                        tokens.push(Token::NamedGroup(name));
                    } else {
                        literal.push('$');
                        literal.push('{');
                        literal.push_str(&name);
                    }
                }
                Some(digit) if digit.is_ascii_digit() => {
                    let mut index = String::from(digit);
                    chars.next();
                    while let Some(next) = chars.peek().copied() {
                        if next.is_ascii_digit() {
                            index.push(next);
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    if let Ok(index) = index.parse::<usize>() {
                        flush(&mut literal, &mut tokens);
                        tokens.push(Token::Group(index));
                    } else {
                        literal.push('$');
                        literal.push_str(&index);
                    }
                }
                _ => literal.push('$'),
            },
            other => literal.push(other),
        }
    }

    flush(&mut literal, &mut tokens);
    tokens
}

fn expand(
    tokens: &[Token],
    text: RopeSlice,
    group: impl Fn(usize) -> Option<(usize, usize)>,
    named_group: impl Fn(&str) -> Option<(usize, usize)>,
) -> String {
    let mut out = String::new();
    for token in tokens {
        match token {
            Token::Literal(literal) => out.push_str(literal),
            Token::Group(index) => {
                if let Some((start, end)) = group(*index) {
                    out.extend(text.byte_slice(start..end).chars());
                }
            }
            Token::NamedGroup(name) => {
                if let Some((start, end)) = named_group(name) {
                    out.extend(text.byte_slice(start..end).chars());
                }
            }
        }
    }
    out
}

fn replacement_for(regex: &rope::Regex, tokens: &[Token], text: RopeSlice, range: Range) -> String {
    let mut caps = regex.create_captures();
    regex.captures(text.regex_input_at(range.from()..range.to()), &mut caps);
    expand(
        tokens,
        text,
        |index| caps.get_group(index).map(|span| (span.start, span.end)),
        |name| {
            caps.get_group_by_name(name)
                .map(|span| (span.start, span.end))
        },
    )
}

fn collect_matches(
    regex: &rope::Regex,
    text: RopeSlice,
    resume: usize,
    global: bool,
) -> Vec<Range> {
    let resume = resume.min(text.len_chars());
    let byte_start = text.char_to_byte(resume);
    let mut matches = Vec::new();
    let mut last_line = None;

    for mat in regex.find_iter(text.regex_input_at_bytes(byte_start..)) {
        // Offsets from the regex cursor are absolute byte offsets into the rope.
        let (start, end) = (mat.start(), mat.end());
        if start == end {
            // Empty matches have no sensible replacement span.
            continue;
        }
        let start = text.byte_to_char(start);
        let end = text.byte_to_char(end);
        if !global {
            let line = text.char_to_line(start);
            if last_line == Some(line) {
                continue;
            }
            last_line = Some(line);
        }
        matches.push(Range::new(start, end));
    }

    matches
}

fn next_line_start(text: RopeSlice, pos: usize) -> usize {
    let pos = pos.min(text.len_chars());
    let line = text.char_to_line(pos);
    text.line_to_char((line + 1).min(text.len_lines()))
}

/// Replace every match in one transaction. Used when `c` is not given.
pub fn substitute_all(
    doc: &mut Document,
    view_id: ViewId,
    regex: &rope::Regex,
    tokens: &[Token],
    global: bool,
) -> usize {
    let matches = collect_matches(regex, doc.text().slice(..), 0, global);
    if matches.is_empty() {
        return 0;
    }

    let mut changes = Vec::with_capacity(matches.len());
    let mut shift: isize = 0;
    let mut last_end = 0;
    {
        let text = doc.text().slice(..);
        for range in &matches {
            let new_text = Tendril::from(replacement_for(regex, tokens, text, *range));
            let new_len = new_text.chars().count();
            let old_len = range.to() - range.from();
            last_end = (range.from() as isize + shift + new_len as isize).max(0) as usize;
            shift += new_len as isize - old_len as isize;
            changes.push((range.from(), range.to(), Some(new_text)));
        }
    }

    let transaction = Transaction::change(doc.text(), changes.into_iter());
    doc.apply(&transaction, view_id);
    doc.set_selection(view_id, Selection::point(last_end));

    matches.len()
}

pub struct Substitute {
    doc_id: DocumentId,
    view_id: ViewId,
    regex: rope::Regex,
    tokens: Vec<Token>,
    global: bool,
    /// Selection to put back if nothing was replaced.
    origin: Selection,
    /// Character offset to resume scanning from.
    resume: usize,
    /// Pending matches, current match first.
    matches: Vec<Range>,
    replaced: usize,
    /// End of the last replacement, for the final cursor position.
    last: Option<usize>,
    preview: String,
}

impl Substitute {
    /// Build the confirmation session. Returns `None` when the pattern matches
    /// nothing; the caller reports that.
    pub fn new(
        editor: &mut Editor,
        doc_id: DocumentId,
        view_id: ViewId,
        regex: rope::Regex,
        spec: SubstituteSpec,
    ) -> Option<Self> {
        let origin = editor.documents[&doc_id].selection(view_id).clone();
        let matches = collect_matches(
            &regex,
            editor.documents[&doc_id].text().slice(..),
            0,
            spec.global,
        );
        if matches.is_empty() {
            return None;
        }

        let mut substitute = Self {
            doc_id,
            view_id,
            regex,
            tokens: spec.replacement,
            global: spec.global,
            origin,
            resume: 0,
            matches,
            replaced: 0,
            last: None,
            preview: String::new(),
        };
        substitute.refresh(editor);
        Some(substitute)
    }

    /// Recompute the pending matches from `resume`, highlight them and scroll
    /// to the current one. Returns false when there is nothing left to do.
    fn refresh(&mut self, editor: &mut Editor) -> bool {
        let scrolloff = editor.config().scrolloff;
        let matches = collect_matches(
            &self.regex,
            editor.documents[&self.doc_id].text().slice(..),
            self.resume,
            self.global,
        );
        self.matches = matches;
        if self.matches.is_empty() {
            return false;
        }

        self.preview = replacement_for(
            &self.regex,
            &self.tokens,
            editor.documents[&self.doc_id].text().slice(..),
            self.matches[0],
        );

        let ranges: SmallVec<[Range; 1]> = self.matches.iter().copied().collect();
        let doc = editor.documents.get_mut(&self.doc_id).unwrap();
        doc.set_selection(self.view_id, Selection::new(ranges, 0));

        let doc = editor.documents.get_mut(&self.doc_id).unwrap();
        let view = editor.tree.get_mut(self.view_id);
        view.ensure_cursor_in_view(doc, scrolloff);
        true
    }

    fn replace_current(&mut self, editor: &mut Editor) {
        let Some(range) = self.matches.first().copied() else {
            return;
        };
        let doc = editor.documents.get_mut(&self.doc_id).unwrap();
        let new_text = {
            let text = doc.text().slice(..);
            Tendril::from(replacement_for(&self.regex, &self.tokens, text, range))
        };
        let new_len = new_text.chars().count();
        let transaction = Transaction::change(
            doc.text(),
            iter::once((range.from(), range.to(), Some(new_text))),
        );
        doc.apply(&transaction, self.view_id);

        self.replaced += 1;
        let end = range.from() + new_len;
        self.last = Some(end);
        self.resume = if self.global {
            end
        } else {
            next_line_start(doc.text().slice(..), end)
        };
    }

    fn skip_current(&mut self, editor: &Editor) {
        if let Some(range) = self.matches.first().copied() {
            self.resume = if self.global {
                range.to()
            } else {
                next_line_start(editor.documents[&self.doc_id].text().slice(..), range.to())
            };
        }
    }

    fn replace_remaining(&mut self, editor: &mut Editor) {
        if self.matches.is_empty() {
            return;
        }
        let doc = editor.documents.get_mut(&self.doc_id).unwrap();
        let mut changes = Vec::with_capacity(self.matches.len());
        let mut shift: isize = 0;
        let mut last_end = 0;
        {
            let text = doc.text().slice(..);
            for range in &self.matches {
                let new_text =
                    Tendril::from(replacement_for(&self.regex, &self.tokens, text, *range));
                let new_len = new_text.chars().count();
                let old_len = range.to() - range.from();
                last_end = (range.from() as isize + shift + new_len as isize).max(0) as usize;
                shift += new_len as isize - old_len as isize;
                changes.push((range.from(), range.to(), Some(new_text)));
            }
        }
        let transaction = Transaction::change(doc.text(), changes.into_iter());
        doc.apply(&transaction, self.view_id);

        self.replaced += self.matches.len();
        self.last = Some(last_end);
        self.resume = doc.text().len_chars();
        self.matches.clear();
    }

    fn step(&mut self, ctx: &mut Context) -> EventResult {
        if self.refresh(ctx.editor) {
            let preview = self.preview.replace('\n', "\\n");
            ctx.editor.set_status(format!(
                "replace with '{preview}'? (y)es (n)o (a)ll (q)uit (l)ast"
            ));
            EventResult::Consumed(None)
        } else {
            self.finish(ctx, false)
        }
    }

    fn finish(&mut self, ctx: &mut Context, aborted: bool) -> EventResult {
        let scrolloff = ctx.editor.config().scrolloff;
        {
            let doc = ctx.editor.documents.get_mut(&self.doc_id).unwrap();
            let len = doc.text().len_chars();
            let selection = if self.replaced == 0 {
                self.origin.clone()
            } else {
                Selection::point(self.last.unwrap_or(0).min(len))
            };
            doc.set_selection(self.view_id, selection);
        }
        {
            let doc = ctx.editor.documents.get_mut(&self.doc_id).unwrap();
            let view = ctx.editor.tree.get_mut(self.view_id);
            doc.append_changes_to_history(view);
        }
        {
            let doc = ctx.editor.documents.get_mut(&self.doc_id).unwrap();
            let view = ctx.editor.tree.get_mut(self.view_id);
            view.ensure_cursor_in_view(doc, scrolloff);
        }

        if self.replaced == 0 {
            ctx.editor.set_status(if aborted {
                "Substitution cancelled"
            } else {
                "No substitutions made"
            });
        } else {
            ctx.editor.set_status(format!(
                "{} substitution{}",
                self.replaced,
                if self.replaced == 1 { "" } else { "s" }
            ));
        }

        EventResult::Consumed(Some(Box::new(|compositor, _ctx| {
            compositor.pop();
        })))
    }
}

impl Component for Substitute {
    fn render(&mut self, _area: Rect, _frame: &mut Surface, _ctx: &mut Context) {}

    fn handle_event(&mut self, event: &Event, ctx: &mut Context) -> EventResult {
        let Event::Key(key) = event else {
            return match event {
                Event::Resize(..) | Event::Mouse(_) => EventResult::Ignored(None),
                _ => EventResult::Consumed(None),
            };
        };

        match *key {
            key!(Esc) | ctrl!('c') | key!('q') => self.finish(ctx, true),
            key!('y') => {
                self.replace_current(ctx.editor);
                self.step(ctx)
            }
            key!('n') => {
                self.skip_current(ctx.editor);
                self.step(ctx)
            }
            key!('a') => {
                self.replace_remaining(ctx.editor);
                self.finish(ctx, false)
            }
            key!('l') => {
                self.replace_current(ctx.editor);
                self.finish(ctx, false)
            }
            _ => EventResult::Consumed(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helix_core::Rope;

    fn regex(pattern: &str) -> rope::Regex {
        rope::RegexBuilder::new()
            .syntax(rope::Config::new().multi_line(true))
            .build(pattern)
            .unwrap()
    }

    #[test]
    fn parses_expression() {
        let spec = SubstituteSpec::parse("/foo/bar/gc").unwrap();
        assert_eq!(spec.pattern, "foo");
        assert!(spec.global);
        assert!(spec.confirm);
        assert!(!spec.ignore_case);
        assert_eq!(
            expand(
                &spec.replacement,
                Rope::from("").slice(..),
                |_| None,
                |_| None
            ),
            "bar"
        );
    }

    #[test]
    fn parses_escaped_delimiter() {
        let spec = SubstituteSpec::parse(r"/a\/b/c/").unwrap();
        assert_eq!(spec.pattern, r"a/b");
        assert!(!spec.global);

        let spec = SubstituteSpec::parse("#a#b#g").unwrap();
        assert_eq!(spec.pattern, "a");
        assert!(spec.global);
    }

    #[test]
    fn rejects_malformed_expressions() {
        assert!(SubstituteSpec::parse("").is_err());
        assert!(SubstituteSpec::parse("/only-pattern").is_err());
        assert!(SubstituteSpec::parse("//bar/").is_err());
        assert!(SubstituteSpec::parse("/foo/bar/z").is_err());
    }

    #[test]
    fn expands_vim_and_regex_references() {
        let rope = Rope::from("John Smith");
        let text = rope.slice(..);
        let regex = regex(r"(\w+) (\w+)");
        let tokens = parse_replacement(r"$2, & <\1>");
        let out = replacement_for(&regex, &tokens, text, Range::new(0, text.len_chars()));
        assert_eq!(out, "Smith, John Smith <John>");
    }

    #[test]
    fn expands_literals() {
        let rope = Rope::from("x");
        let text = rope.slice(..);
        let regex = regex("x");
        let tokens = parse_replacement(r"\n\t\\\&$$");
        let out = replacement_for(&regex, &tokens, text, Range::new(0, 1));
        assert_eq!(out, "\n\t\\&$");
    }

    #[test]
    fn collect_honours_global_and_lines() {
        let rope = Rope::from("foo foo\nfoo\n");
        let text = rope.slice(..);
        let regex = regex("foo");

        let all = collect_matches(&regex, text, 0, true);
        assert_eq!(
            all,
            vec![Range::new(0, 3), Range::new(4, 7), Range::new(8, 11)]
        );

        let per_line = collect_matches(&regex, text, 0, false);
        assert_eq!(per_line, vec![Range::new(0, 3), Range::new(8, 11)]);
    }

    #[test]
    fn collect_skips_empty_matches() {
        let rope = Rope::from("abc");
        let text = rope.slice(..);
        let regex = regex("x*");
        assert!(collect_matches(&regex, text, 0, true).is_empty());
    }

    #[test]
    fn collect_resumes_from_offset() {
        let rope = Rope::from("foo foo foo");
        let text = rope.slice(..);
        let regex = regex("foo");
        let matches = collect_matches(&regex, text, 4, true);
        assert_eq!(matches, vec![Range::new(4, 7), Range::new(8, 11)]);
    }
}

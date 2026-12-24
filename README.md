# RX-Helix

RX-Helix is a custom fork of [Helix](https://github.com/helix-editor/helix) meant
to provide the best no-hassle experience: a single bottom line, inline
command/search prompts, and a startup dashboard that stays out of your way —
all driven by plain `config.toml`, with no plugins or package manager.

## Screenshots

![RX-Helix dashboard](screenshot.png)

![Editing a Rust codebase in RX-Helix, with the current function definition highlighted](screenshot-editing.png)

## Highlights

- **One-line UI** — the statusline, `:` command line, and `/` search share the
  bottom row.
- **Inline prompts** — `COMMAND` / `SEARCH` chips, inline text and cursor, no
  echoed `:` prefix.
- **Configurable statusline** — per-region transparency, responsive short mode
  labels, reserved-space control, accent elements.
- **Startup dashboard** — `auto` layout, live resize switching, content-sized
  menus, built-in dot-matrix logo (RX-HELIX caption, HELIX wordmark), and
  shortcuts that run any Helix command.
- **Bufferline** — a transparent bar with fixed 20-cell tabs, muted separators,
  a dark highlight on the current tab, 10-character labels with `...`, and a
  modified dot.
- **Themed pickers** — Telescope/mini.pick-style roles, centered Quick Switch
  titles, colored directory prefixes, and live theme reloads.
- **Markdown workspace** — rendered headings, nested and ordered lists,
  callouts, wrapped tables, inline code backgrounds, inline images (Kitty
  graphics or sixel), wiki links, whitespace word wrap, and Hunspell spell
  checking.
- **Snippet completion** — the full friendly-snippets library for every
  language, with placeholders, mirrors, and `Tab`/`S-Tab` navigation that match
  a Neovim blink.cmp + LuaSnip setup, plus per-language custom templates.
- **Man pages** — `:man`, `man_page` (`<space>K`), and `man_picker`
  (`<space>M`) open read-only, color-coded pages that reflow to the view width.
- **Substitution** — Vim-style `x/old/new/gc` (and `:substitute`) with
  `g`/`c`/`i`/`I` flags, highlighted matches, and a single undo step for
  confirmations.
- **Format on save** — Prettier (`prettierd`) formats JavaScript, TypeScript,
  JSX/TSX, JSON/JSONC/JSON5, CSS/SCSS/Less, HTML, and YAML on every write
  (`:w`, `:wq`, `:wa`, `:wqa`, ...), falling back to language-server formatting;
  Markdown is left untouched.
- **Syntax on by default** — 300+ Tree-sitter grammars built into the install,
  with a generic `.conf` fallback and targeted nginx/systemd/hyprlang/bitbake,
  tmux, and fontconfig detection.
- **No plugins** — the whole experience is compiled in and configured through
  `~/.config/helix/config.toml`.
- **Upstream-safe** — `master` is a pure mirror of Helix; the daily workflow
  rebases `main` onto it automatically.

## Features

### One-line statusbar

The statusline and the command/status area share a single bottom row.

- `:` opens an inline command line: a `COMMAND` / `C` chip, one blank cell, then
  the command text and cursor. The `:` prefix is not echoed.
- `/` opens an inline search prompt: a `SEARCH` / `S` chip, the pattern, and the
  current `line:column` right-aligned with the accent style.
- Status messages and pending keys render in the middle region instead of
  painting over the mode chip and the right-side modules.

### Statusbar configuration

- Per-region transparency (`left`, `center`, `right`).
- Responsive mode labels: full labels on wide terminals, short labels below a
  configurable column count.
- Configurable labels for normal, insert, select, command, and search.
- `reserve-space` to stop empty spinner/modification elements from leaving
  padded blocks.
- `accent` to paint selected elements with the current mode colors.

### Bufferline

`bufferline = "multiple"` shows open buffers above the editor. The bar is
transparent so the wallpaper shows through; tabs have a fixed 20-cell width
and are separated by a muted rule. The current tab uses the statusline's dark
side-element background, inactive tabs are italic, and names are capped at
10 characters plus `...`. A modified dot marks changed buffers.

### Dashboard

Shown when Helix starts without files:

- `auto`, `vertical`, or `horizontal` layout. `auto` recomputes on resize, makes
  the item block shrink to fit, and falls back to the orientation with the
  smallest overflow.
- Optional header text, `header-file`, or the built-in dot-matrix mark (paired
  with the `HELIX` wordmark in vertical layout).
- Shortcut rows with icons, descriptions, and any Helix command as the action.
- Key-hint and hover popups stay above the statusline.
- Unbound keys are swallowed while the dashboard is visible; cancelling a picker
  returns to it, opening a file dismisses it.

### Pickers and theme

Pickers follow the Neovim Telescope/mini.pick roles instead of collapsing to a
single accent color:

- `ui.picker.selected` selects a row, `ui.picker.match` highlights fuzzy
  matches, `ui.picker.border` draws the frame, and `ui.picker.title` labels it.
- Quick Switch centers its title and colors directory prefixes with
  `ui.text.directory`, keeping filenames in `ui.text`.
- Picker columns resolve styles from the live theme on every render, so folder
  colors update after a theme reload without reopening the picker.

The `rx-theme` child theme maps Helix UI colors to Neovim highlight roles,
including the dashboard, which-key/Info popup, Telescope-style pickers, and the
`Pmenu` selection colors.

### Obsidian vault

Optional built-in vault integration:

- `:obsidian-quick-switch` note picker.
- `:obsidian-search` vault-wide ripgrep search.
- `:obsidian-new` notes in the configured notes folder.
- `:obsidian-follow-link` for `[[wiki]]` and markdown links.
- `:obsidian-backlinks` for the current note.

### Markdown rendering

`[editor.markdown] render = true` replaces heading markers with icons, bullets
with `•`, task boxes with `󰄱`/`󰱒`, quotes with `│`, and rules with `─` using
buffer overlays, so the file text is unchanged.

- Callouts use `markup.callout.*` colors and never inherit diagnostic underlines.
- Tables render inline code, emphasis, strong text, strikethrough, links, wiki
  links, footnotes, and autolinks. Wide tables wrap cell text inside its own
  column with aligned borders; edited rows show raw Markdown in insert mode so
  the caret and snippet placeholders line up, while navigation keeps them
  rendered.
- Ordered lists keep their numbers and use `markup.list`; nested lists work with
  spaces or tabs. Markdown enables soft wrap at whitespace boundaries so long
  prose and list items wrap without splitting words, paths, or quoted strings.
- Inline code backgrounds cover the whole span, not just the backticks.
- `images = true` draws local markdown images inline using Kitty graphics or
  sixel (`[editor.markdown] image-protocol = "auto" | "kitty" | "sixel" |
  "none"`), with alt text kept visible below the anchor.

### Snippets

The MIT-licensed [friendly-snippets](https://github.com/rafamadriz/friendly-snippets)
set is vendored under `runtime/snippets/` and loaded for every language it
covers, not just Markdown: C/C++, Rust, Python, JavaScript/TypeScript, Go, Lua,
Java, C#, shell, LaTeX, and more. Helix-specific language names (`c-sharp`,
`jsx`, `tsx`, `bash`, `latex`) resolve to their snippet mappings.

Type a prefix such as `for`, `gfor`, `fn`, or `if` and pick the `snippet`
item. Typing replaces the first placeholder, `Tab`/`S-Tab` walk tabstops, and
repeated `$n` placeholders are mirrors that update together. The session ends
when you Tab past the last placeholder or move the cursor outside the snippet,
and auto-completion pauses while a snippet is active so `Tab` navigates
placeholders. Markdown adds tables from `2x1table` through `7x7table`, extra
callouts, underline/highlight, and C++ gets a `gfor` loop with editable parts.

Custom templates live under `[[editor.custom-templates.<language>]]` with a
`prefix`, `body` using `${1:placeholder}` and `$0` tabstops, and an optional
`description`. They appear beside friendly-snippets entries and can override
vendored prefixes.

### Man pages

`:man <page>` renders a man page in the current view as a strict read-only
buffer (`man/<page>.txt`), colorizing headings, option flags, list bullets,
and URLs. `man_page` (bound to `<space>K` in the sample config) prefills the
prompt with the word under the cursor, and `man_picker` (`<space>M`) searches
`man -k .`. Pages re-render at the current view width so prose wraps and
tables keep aligned borders.

### Substitution

`x/old/new/gc` and `:substitute /old/new/gc` implement Vim-style substitution:
`g` replaces every match (otherwise the first per line), `c` confirms each
replacement (`y`/`n`/`a`/`l`/`q`), and `i`/`I` override case matching.
Confirmations highlight pending matches using the visual selection palette,
accumulate as one undo step, and support `&`, `\1`–`\9`, `$1`, `${name}`,
`$$`, and custom delimiters. `:x`, `:x path`, `:xit`, and `:x!` keep their
write/quit meanings.

### Formatting on save

Every write command auto-formats through Prettier when `prettierd` is in
`$PATH`: `:w`, `:w!`, `:wq`, `:wa`, `:wqa`, `:x`, and the Vim aliases `:wall`,
`:wqall`, and `:xall`. Built-in languages using Prettier are JavaScript/JSX,
TypeScript/TSX, JSON/JSONC/JSON5, CSS/SCSS/Less, HTML, and YAML. Prettier adds
missing semicolons, removes stray/trailing commas where appropriate, and
normalizes general code layout. When `prettierd` is unavailable, Helix falls
back to a language server formatter. Markdown is skipped so Obsidian notes keep
their hand-written line wrapping. Use `:w --no-format` to skip formatting for a
single write.

Install the daemon with your Node package manager, for example
`npm install -g @fsouza/prettierd`, and override or disable the formatter per
language in `~/.config/helix/languages.toml` as usual (`formatter = ...`,
`auto-format = false`).

### Soft wrapping

Soft wrap breaks only at whitespace, so words, paths, and quoted strings stay
intact; words wider than a line are split only as a last resort. TypeScript
and TSX enable soft wrap so long lines with LSP inlay hints wrap at word
boundaries.

### Syntax highlighting

Tree-sitter grammars provide syntax highlighting, while language servers remain
optional for completion and diagnostics. The optimized install ships 300+
compiled grammars, so no separate grammar step is required.

Generic `.conf` files fall back to the `properties` grammar, and keys render in
the theme's bold `property` color while values use `string`. More specific
globs still win: nginx, systemd, hyprlang, and bitbake keep their grammars, tmux
config fragments use `bash`, and fontconfig XML uses `xml`.

### Spell checking

Hunspell integration underlines misspellings in red, offers `[s` / `]s` to jump
between diagnostics, and opens numbered or lettered suggestions with `z=`.

### Upstream sync

A daily GitHub Actions workflow fast-forwards `master`, rebases `main`, runs a
build check, and opens an issue if a human is needed. See
[FORK.md](FORK.md).

## Build and run

```sh
cargo build -p helix-term
cargo run -p helix-term -- path/to/file
```

> **Important:** run the development build through `cargo run`, or point it at
> the repo's runtime explicitly:
>
> ```sh
> HELIX_RUNTIME="$PWD/runtime" ./target/debug/hx path/to/file
> ```
>
> A binary compiled from this checkout also records the source tree's
> `runtime/` directory at build time and falls back to it when no runtime is
> found next to the executable. `cargo install --path helix-term` therefore
> keeps syntax highlighting as long as the checkout stays in place. Set
> `HELIX_RUNTIME` to override the fallback.

First build note: `helix-term/build.rs` fetches tree-sitter grammars. If your
DNS is flaky, the fetch can take minutes; once the grammars and `.so` files are
built, later builds only do fast revision checks.

## Configuration

Helix reads `~/.config/helix/config.toml` and `~/.config/helix/themes/*.toml`.
Additional `~/.config/helix/config.d/*.toml` modules are merged alphabetically
on top of `config.toml`, including nested tables and appended arrays. A
ready-to-copy Vim keybind module lives in `contrib/config.d/vim.toml`.

A complete drop-in example is in
[`contrib/rx-helix/config.toml`](contrib/rx-helix/config.toml). Copy it to
`~/.config/helix/config.toml` to see all the fork features at once:

```sh
mkdir -p ~/.config/helix
cp contrib/rx-helix/config.toml ~/.config/helix/config.toml
```

You must actually use the config for the fork features to appear: with no
`[editor.statusline]`/`[editor.dashboard]` section, Helix uses its upstream
defaults. The dashboard is disabled unless `enable = true`.

Detailed documentation:

- [Customization guide](docs/CUSTOMIZATION.md) — statusline, dashboard, themes,
  sample config, and troubleshooting.
- [Statusline reference](book/src/editor.md#editorstatusline-section)
- [Dashboard reference](book/src/editor.md#editordashboard-section)

`:config-reload` re-reads the config. Dashboard layout changes take effect on the
next redraw and orientation switches live as the terminal is resized.

## What this fork is not

- Not a Vim emulation layer. Helix motions are the point; learn them and keep
  the selection-first model.
- Not a plugin-based configuration. Everything is compiled in; configuration is
  data-driven through `config.toml` and themes.

## Credits

- [Helix](https://github.com/helix-editor/helix) — the editor this fork is built
  on.
- [rx-neovim](https://github.com/RanXom) — the statusline and dashboard layout
  this fork ports to Helix.
- The dot-matrix logo and shading scheme come from
  [helix-editor/helix#13197](https://github.com/helix-editor/helix/pull/13197).

## License

MPL-2.0, same as Helix. See [LICENSE](LICENSE).

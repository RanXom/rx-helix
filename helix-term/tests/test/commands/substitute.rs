use helix_view::doc;

use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn test_substitute_global() -> anyhow::Result<()> {
    test(("#[o|]#ne two one", ":x/one/1/g<ret>", "1 two 1#[\n|]#")).await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_substitute_first_per_line() -> anyhow::Result<()> {
    test(("#[f|]#oo foo", ":x/foo/bar/<ret>", "bar#[ |]#foo")).await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_substitute_replacement_keeps_spaces() -> anyhow::Result<()> {
    test((
        "#[f|]#oo bar",
        ":x/foo/hello world/g<ret>",
        "hello world#[ |]#bar",
    ))
    .await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_substitute_trailing_delimiter() -> anyhow::Result<()> {
    test(("#[a|]# b a", ":x/a/c/g<ret>", "c b c#[\n|]#")).await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_substitute_missing_pattern_is_an_error() -> anyhow::Result<()> {
    test((
        "#[a|]# b",
        ":x/nope/x/g<ret>",
        // The buffer is untouched and the error is shown in the statusline.
        "#[a|]# b",
    ))
    .await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_substitute_confirm() -> anyhow::Result<()> {
    let mut app = helpers::AppBuilder::default().build()?;

    // The confirmation layer is pushed once the command prompt has closed, so
    // send the y/n keys in a second batch after the event loop settles.
    helpers::test_key_sequences(
        &mut app,
        vec![
            (Some("ifoo bar foo baz foo<esc>:x/foo/FOO/gc<ret>"), None),
            (
                Some("yny"),
                Some(&|app| {
                    let doc = doc!(app.editor);
                    assert_eq!("FOO bar foo baz FOO\n", doc.text().to_string());
                }),
            ),
        ],
        false,
    )
    .await?;

    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_substitute_confirm_cancel_restores_buffer() -> anyhow::Result<()> {
    let mut app = helpers::AppBuilder::default().build()?;

    helpers::test_key_sequences(
        &mut app,
        vec![
            (Some("ifoo bar<esc>:x/foo/bar/gc<ret>"), None),
            (
                Some("<esc>"),
                Some(&|app| {
                    let doc = doc!(app.editor);
                    assert_eq!("foo bar\n", doc.text().to_string());
                }),
            ),
        ],
        false,
    )
    .await?;

    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_substitute_confirm_is_one_undo_step() -> anyhow::Result<()> {
    let mut app = helpers::AppBuilder::default().build()?;

    helpers::test_key_sequences(
        &mut app,
        vec![
            (Some("ifoo foo foo<esc>:x/foo/BAR/gc<ret>"), None),
            (
                Some("yny"),
                Some(&|app| {
                    let doc = doc!(app.editor);
                    assert_eq!("BAR foo BAR\n", doc.text().to_string());
                }),
            ),
            (
                Some("u"),
                Some(&|app| {
                    let doc = doc!(app.editor);
                    assert_eq!("foo foo foo\n", doc.text().to_string());
                }),
            ),
        ],
        false,
    )
    .await?;

    Ok(())
}

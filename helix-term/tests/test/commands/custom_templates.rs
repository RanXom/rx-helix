use helix_view::doc;
use helix_view::editor::{CustomTemplate, TemplatePrefix};

use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn custom_template_completion_expands_placeholders() -> anyhow::Result<()> {
    let mut config = helpers::test_config();
    config.editor.custom_templates.insert(
        "cpp".to_string(),
        vec![CustomTemplate {
            prefix: TemplatePrefix::One("cc".to_string()),
            description: "Test template".to_string(),
            body: "using ${1:key} = ${2:value};\n$0".to_string(),
        }],
    );

    let mut app = helpers::AppBuilder::new()
        .with_config(config)
        .with_input_text("#[|]#")
        .build()?;

    helpers::test_key_sequences(
        &mut app,
        vec![
            (Some(":set-language cpp<ret>"), None),
            (Some("icc"), None),
            (
                Some("<C-n><ret>foo<tab>bar<tab>"),
                Some(&|app| {
                    let doc = doc!(app.editor);
                    assert_eq!("using foo = bar;\n", doc.text().to_string());
                }),
            ),
        ],
        false,
    )
    .await?;

    Ok(())
}

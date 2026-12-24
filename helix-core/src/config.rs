use helix_loader::workspace_trust::WorkspaceTrust;

use crate::syntax::{
    config::{Configuration, LanguageConfiguration},
    Loader, LoaderError,
};

/// Language configuration based on built-in languages.toml.
pub fn default_lang_config() -> Configuration {
    helix_loader::config::default_lang_config()
        .try_into()
        .expect("Could not deserialize built-in languages.toml")
}

/// Language configuration loader based on built-in languages.toml.
pub fn default_lang_loader() -> Loader {
    Loader::new(default_lang_config()).expect("Could not compile loader for default config")
}

#[derive(Debug)]
pub enum LanguageLoaderError {
    DeserializeError(toml::de::Error),
    ConfigError(toml::de::Error, String),
    LoaderError(LoaderError),
}

impl std::fmt::Display for LanguageLoaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DeserializeError(err) => write!(f, "Failed to parse language config: {err}"),
            Self::ConfigError(err, context) => {
                write!(f, "Failed to parse language config {context}: {err}")
            }
            Self::LoaderError(err) => write!(f, "Failed to compile language config: {err}"),
        }
    }
}

impl std::error::Error for LanguageLoaderError {}

/// Language configuration based on user configured languages.toml.
pub fn user_lang_config(trust: &WorkspaceTrust) -> Result<Configuration, toml::de::Error> {
    helix_loader::config::user_lang_config(trust)?.try_into()
}

/// Language configuration loader based on user configured languages.toml.
pub fn user_lang_loader(trust: &WorkspaceTrust) -> Result<Loader, LanguageLoaderError> {
    let config_val = helix_loader::config::user_lang_config(trust)
        .map_err(LanguageLoaderError::DeserializeError)?;
    let config = config_val.clone().try_into().map_err(|e| {
        if let Some(languages) = config_val.get("language").and_then(|v| v.as_array()) {
            for lang in languages.iter() {
                let res: Result<LanguageConfiguration, _> = lang.clone().try_into();
                if let Err(inner_err) = res {
                    let context = match lang.get("name") {
                        Some(name) => format!("for language {}", name),
                        None => "for unknown language".to_owned(),
                    };
                    return LanguageLoaderError::ConfigError(inner_err, context);
                }
            }
        }
        LanguageLoaderError::ConfigError(e, String::new())
    })?;
    Loader::new(config).map_err(LanguageLoaderError::LoaderError)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_languages_auto_format_with_prettierd() {
        let config = default_lang_config();
        for name in [
            "javascript",
            "jsx",
            "typescript",
            "tsx",
            "json",
            "jsonc",
            "json5",
            "css",
            "scss",
            "less",
            "html",
            "yaml",
        ] {
            let lang = config
                .language
                .iter()
                .find(|lang| lang.language_id == name)
                .unwrap_or_else(|| panic!("missing built-in language config for {name}"));
            assert!(lang.auto_format, "{name} should enable auto-format");
            let formatter = lang
                .formatter
                .as_ref()
                .unwrap_or_else(|| panic!("{name} should configure a formatter"));
            assert_eq!(formatter.command, "prettierd", "{name} formatter command");
            assert_eq!(
                formatter.args,
                vec!["%{file_path_absolute}".to_string()],
                "{name} formatter args"
            );
        }
    }
}

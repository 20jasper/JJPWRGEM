use jjpwrgem_parse::{
    SyntaxOptions,
    settings::{choice, choice_enum, settings},
};

choice_enum! {
    #[derive(::serde::Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum CheckParser default Json {
        /// A single json document
        Json = "json",
        /// A single json document with comments and trailing commas
        Jsonc = "jsonc",
        /// One json document per line
        Jsonlines = "jsonlines",
    }
}

settings! {
    #[derive(::serde::Deserialize)]
    #[serde(rename_all = "camelCase", default)]
    struct CheckInputSettings, table CHECK_INPUT_SETTINGS, id CheckInputSetting {
        /// Parser to use for input
        Parser parser: CheckParser = choice(),
    }
}

impl CheckParser {
    /// JSON Lines is many documents, so it has none
    pub fn syntax(self) -> Option<SyntaxOptions> {
        match self {
            Self::Json => Some(SyntaxOptions::JSON),
            Self::Jsonc => Some(SyntaxOptions::JSONC),
            Self::Jsonlines => None,
        }
    }
}

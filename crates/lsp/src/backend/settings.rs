use jjpwrgem_parse::{check::CheckSettings, format::FormatSettings};
use serde::Deserialize;
use serde_json::Value;

const SECTION: &str = "jjpwrgem";

#[derive(Deserialize, Default)]
pub(super) struct Settings {
    #[serde(default)]
    pub(super) format: FormatSettings,
    #[serde(default)]
    pub(super) check: CheckSettings,
}

pub(super) fn parse_settings(value: Value) -> Result<Settings, serde_json::Error> {
    let value = match value {
        Value::Object(mut map) => map.remove(SECTION).unwrap_or(Value::Object(map)),
        other => other,
    };
    serde_json::from_value::<Option<Settings>>(value).map(Option::unwrap_or_default)
}

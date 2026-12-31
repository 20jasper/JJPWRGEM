use jjpwrgem_parse::{
    format::{FormatSetting, serde::uglify_serializable},
    settings::SettingKind,
};
use serde::{Serialize, Serializer};

#[derive(Serialize)]
#[serde(tag = "type", rename = "object")]
struct Object<P> {
    properties: P,
}

#[derive(Serialize)]
struct Sections {
    format: Object<FormatProperties>,
}

struct FormatProperties;

impl Serialize for FormatProperties {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(FormatSetting::ALL.iter().map(|id| {
            let setting = id.setting();
            let property = Property {
                kind: setting.kind,
                description: setting.description,
            };
            (setting.key(), property)
        }))
    }
}

#[derive(Serialize)]
struct Property {
    #[serde(flatten)]
    kind: SettingKind,
    description: &'static str,
}

pub fn config_schema() -> String {
    let schema = Object {
        properties: Sections {
            format: Object {
                properties: FormatProperties,
            },
        },
    };
    uglify_serializable(&schema).expect("schema keys are strings")
}

#[cfg(test)]
mod tests {
    use jjpwrgem_parse::format::{DEFAULT_PREFERRED_WIDTH, FormatSettings};
    use serde_json::{Map, Value, json};

    use super::{super::format_settings, *};

    #[test]
    fn schema_defaults_are_accepted_settings() {
        let schema: Value = serde_json::from_str(&config_schema()).expect("schema is json");
        let defaults: Map<String, Value> = schema["properties"]["format"]["properties"]
            .as_object()
            .expect("format has properties")
            .iter()
            .map(|(key, property)| (key.clone(), property["default"].clone()))
            .collect();

        let settings = format_settings(json!({ "format": defaults })).expect("defaults are valid");

        assert_eq!(
            settings,
            FormatSettings {
                preferred_width: Some(DEFAULT_PREFERRED_WIDTH),
                ..Default::default()
            }
        );
    }
}

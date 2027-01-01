#![cfg_attr(test, feature(new_range))]

mod diagnostic;
mod error;
mod number;
mod primitive;
mod similar;

use core::{fmt, range::Range};

use jjpwrgem_parse::{Array, Kind, Node, Object, ast::Document};

use crate::primitive::value_as_primitive;
pub use crate::{
    diagnostic::Report,
    error::{Error, Fix, Missing, Names, Result},
    primitive::PrimitiveType,
};

pub fn validate<S: AsRef<str>>(doc: &Document<S>, schema: &Schema) -> Result<()> {
    validate_node(doc.root(), None, schema)
}

fn validate_node(node: Node<'_>, key_span: Option<Range<usize>>, schema: &Schema) -> Result<()> {
    match schema {
        // r[impl json-schema-v7.schema.boolean-true]
        Schema::Bool(true) => Ok(()),
        Schema::Bool(false) => Err(Error::FalseRoot { range: node.span() }),
        Schema::Object(schema) => {
            if let Some(types) = &schema.types
                && !value_as_primitive(node).is_subset_of_any(types)
            {
                return Err(Error::mismatched_types(node, types));
            }
            if let Some(object) = node.as_object() {
                let missing = schema.missing(object);
                if !missing.is_empty() {
                    return Err(Error::missing_properties(
                        object, key_span, &missing, schema,
                    ));
                }
                validate_properties(object, &schema.properties)?;
            }
            if let (Some(array), Some(items)) = (node.as_array(), &schema.items) {
                validate_items(array, items)?;
            }
            Ok(())
        }
    }
}

// r[impl json-schema-v7.object.properties]
fn validate_properties(object: Object<'_>, properties: &[(String, Schema)]) -> Result<()> {
    for (name, schema) in properties {
        if let Some((key, value)) = object.iter().find(|(key, _)| key.raw() == name) {
            validate_node(value, Some(key.span()), schema)?;
        }
    }
    Ok(())
}

// r[impl json-schema-v7.array.items-schema]
// r[impl json-schema-v7.array.items-tuple]
fn validate_items(array: Array<'_>, items: &Items) -> Result<()> {
    match items {
        Items::Schema(schema) => array
            .iter()
            .try_for_each(|element| validate_node(element, None, schema)),
        Items::Tuple(schemas) => array
            .iter()
            .zip(schemas)
            .try_for_each(|(element, schema)| validate_node(element, None, schema)),
    }
}

#[derive(Debug, PartialEq, Eq)]
#[expect(
    variant_size_differences,
    reason = "schemas are built once per call and not perf sensitive"
)]
pub enum Schema {
    Bool(bool),
    Object(ObjectSchema),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ObjectSchema {
    title: Option<String>,
    description: Option<String>,
    types: Option<Types>,
    properties: Vec<(String, Schema)>,
    required: Vec<String>,
    items: Option<Items>,
}

/// The `items` keyword: one schema for every element, or one schema per position.
#[derive(Debug, PartialEq, Eq)]
pub enum Items {
    Schema(Box<Schema>),
    Tuple(Vec<Schema>),
}

mod keyword {
    pub const TITLE: &str = "title";
    pub const DESCRIPTION: &str = "description";
    pub const TYPE: &str = "type";
    pub const PROPERTIES: &str = "properties";
    pub const ITEMS: &str = "items";
    pub const REQUIRED: &str = "required";
}

impl ObjectSchema {
    fn parse(object: Object<'_>) -> Result<Self> {
        Ok(Self {
            title: string_keyword(object, keyword::TITLE),
            description: string_keyword(object, keyword::DESCRIPTION),
            types: type_keyword(object)?,
            properties: properties_keyword(object)?,
            required: required_keyword(object)?,
            items: items_keyword(object)?,
        })
    }

    // r[impl json-schema-v7.object.required]
    fn missing(&self, object: Object<'_>) -> Vec<&str> {
        self.required
            .iter()
            .map(String::as_str)
            .filter(|name| object.get(name).is_none())
            .collect()
    }

    fn names(&self, key: &str) -> bool {
        self.required.iter().any(|name| name == key)
            || self.properties.iter().any(|(name, _)| name == key)
    }

    fn declared_type(&self, key: &str) -> Option<PrimitiveType> {
        self.properties
            .iter()
            .filter(|(name, _)| name == key)
            .find_map(|(_, schema)| schema.first_type())
    }
}

fn string_keyword(object: Object<'_>, key: &str) -> Option<String> {
    object.get(key)?.as_str().map(|s| s.raw().to_owned())
}

fn properties_keyword(object: Object<'_>) -> Result<Vec<(String, Schema)>> {
    let Some(value) = object.get(keyword::PROPERTIES) else {
        return Ok(Vec::new());
    };
    let Some(properties) = value.as_object() else {
        return Err(Error::InvalidProperties {
            range: value.span(),
            found: value_as_primitive(value),
        });
    };
    properties
        .iter()
        .map(|(name, node)| Ok((name.raw().to_owned(), Schema::parse_node(node)?)))
        .collect()
}

fn items_keyword(object: Object<'_>) -> Result<Option<Items>> {
    let Some(value) = object.get(keyword::ITEMS) else {
        return Ok(None);
    };
    let items = match value.kind() {
        Kind::Bool(_) | Kind::Object(_) => Items::Schema(Box::new(Schema::parse_node(value)?)),
        Kind::Array(array) => Items::Tuple(
            array
                .iter()
                .map(Schema::parse_node)
                .collect::<Result<_>>()?,
        ),
        _ => {
            return Err(Error::InvalidItems {
                range: value.span(),
                found: value_as_primitive(value),
            });
        }
    };
    Ok(Some(items))
}

// r[impl json-schema-v7.type.array]
fn type_keyword(object: Object<'_>) -> Result<Option<Types>> {
    let Some(value) = object.get(keyword::TYPE) else {
        return Ok(None);
    };
    let types = match value.as_array() {
        Some(array) if !array.is_empty() => array.iter().map(type_name).collect::<Result<_>>()?,
        _ => vec![type_name(value)?],
    };
    Ok(Some(Types(types)))
}

fn type_name(node: Node<'_>) -> Result<PrimitiveType> {
    node.as_str()
        .and_then(|s| PrimitiveType::from_name(s.raw()))
        .ok_or_else(|| Error::InvalidType {
            range: node.span(),
            found: node.text().to_owned(),
        })
}

// r[impl json-schema-v7.object.required]
fn required_keyword(object: Object<'_>) -> Result<Vec<String>> {
    let Some(value) = object.get(keyword::REQUIRED) else {
        return Ok(Vec::new());
    };
    let invalid = |node: Node<'_>| Error::InvalidRequired {
        range: node.span(),
        found: value_as_primitive(node),
    };
    let mut names = Vec::new();
    for entry in value.as_array().ok_or_else(|| invalid(value))? {
        let name = entry
            .as_str()
            .ok_or_else(|| invalid(entry))?
            .raw()
            .to_owned();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    Ok(names)
}

impl Schema {
    // r[impl json-schema-v7.schema.root]
    pub fn parse<S: AsRef<str>>(doc: &Document<S>) -> Result<Self> {
        Self::parse_node(doc.root())
    }

    fn parse_node(node: Node<'_>) -> Result<Self> {
        match node.kind() {
            Kind::Bool(b) => Ok(Schema::Bool(b)),
            Kind::Object(object) => Ok(Schema::Object(ObjectSchema::parse(object)?)),
            _ => Err(Error::InvalidSchemaRoot {
                range: node.span(),
                found: value_as_primitive(node),
            }),
        }
    }

    fn first_type(&self) -> Option<PrimitiveType> {
        match self {
            Schema::Object(schema) => schema.types.as_ref()?.first(),
            Schema::Bool(_) => None,
        }
    }
}

/// The names the `type` keyword allows, in the order listed
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Types(pub Vec<PrimitiveType>);

impl Types {
    fn first(&self) -> Option<PrimitiveType> {
        self.0.first().copied()
    }
}

impl fmt::Display for Types {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<_> = self.0.iter().map(ToString::to_string).collect();
        f.write_str(&names.join(" | "))
    }
}

#[cfg(test)]
mod tests {
    use jjpwrgem_parse::SyntaxOptions;

    use super::*;
    use crate::primitive::PrimitiveType;

    fn doc(json: &str) -> Document<&str> {
        Document::parse(json, SyntaxOptions::JSON)
            .into_result()
            .unwrap()
    }

    fn parse_schema(json: &str) -> Result<Schema> {
        Schema::parse(
            &Document::parse(json.to_string(), SyntaxOptions::JSON)
                .into_result()
                .unwrap(),
        )
    }

    fn check(schema: &str, instance: &str) -> Result<()> {
        validate(&doc(instance), &parse_schema(schema).unwrap())
    }

    fn type_schema(ty: PrimitiveType) -> Schema {
        Schema::Object(ObjectSchema {
            types: Some(Types(vec![ty])),
            ..Default::default()
        })
    }

    mod parse {
        use super::*;

        #[test]
        fn empty_object_has_no_constraints() {
            assert_eq!(
                parse_schema("{}"),
                Ok(Schema::Object(ObjectSchema::default()))
            );
        }

        #[test]
        fn title_and_description() {
            assert_eq!(
                parse_schema(r#"{"title": "Port", "description": "TCP port"}"#),
                Ok(Schema::Object(ObjectSchema {
                    title: Some("Port".to_string()),
                    description: Some("TCP port".to_string()),
                    types: None,
                    properties: Vec::new(),
                    required: Vec::new(),
                    items: None,
                }))
            );
        }

        // r[verify json-schema-v7.schema.root]
        #[rstest::rstest]
        #[case("5", PrimitiveType::Integer)]
        #[case(r#""text""#, PrimitiveType::String)]
        #[case("null", PrimitiveType::Null)]
        #[case("[1,2]", PrimitiveType::Array)]
        fn rejects_non_object_or_boolean_root(#[case] json: &str, #[case] found: PrimitiveType) {
            assert!(matches!(
                parse_schema(json),
                Err(Error::InvalidSchemaRoot { found: actual, .. }) if actual == found
            ));
        }

        // r[verify json-schema-v7.schema.root]
        #[rstest::rstest]
        #[case("true", true)]
        #[case("false", false)]
        fn boolean_schema(#[case] json: &str, #[case] value: bool) {
            assert_eq!(parse_schema(json), Ok(Schema::Bool(value)));
        }

        #[test]
        fn properties_parse_recursively() {
            assert_eq!(
                parse_schema(r#"{"properties": {"a": {"type": "string"}, "b": false}}"#),
                Ok(Schema::Object(ObjectSchema {
                    properties: vec![
                        ("a".to_string(), type_schema(PrimitiveType::String)),
                        ("b".to_string(), Schema::Bool(false)),
                    ],
                    ..Default::default()
                }))
            );
        }

        #[test]
        fn properties_must_be_an_object() {
            assert_eq!(
                parse_schema(r#"{"properties": []}"#),
                Err(Error::InvalidProperties {
                    range: 15..17,
                    found: PrimitiveType::Array,
                })
            );
        }

        #[test]
        fn items_must_be_a_schema_or_array() {
            assert_eq!(
                parse_schema(r#"{"items": 1}"#),
                Err(Error::InvalidItems {
                    range: 10..11,
                    found: PrimitiveType::Integer,
                })
            );
        }

        #[rstest::rstest]
        #[case::property(r#"{"properties": {"a": {"type": 1}}}"#, 30..31)]
        #[case::items(r#"{"items": {"type": 1}}"#, 19..20)]
        #[case::tuple(r#"{"items": [{}, {"type": 1}]}"#, 24..25)]
        fn nested_schema_errors_are_reported(
            #[case] schema: &str,
            #[case] range: core::range::Range<usize>,
        ) {
            assert_eq!(
                parse_schema(schema),
                Err(Error::InvalidType {
                    range,
                    found: "1".to_string(),
                })
            );
        }

        #[rstest::rstest]
        #[case("boolean", Some(PrimitiveType::Boolean))]
        #[case("string", Some(PrimitiveType::String))]
        #[case("null", Some(PrimitiveType::Null))]
        #[case("object", Some(PrimitiveType::Object))]
        #[case("array", Some(PrimitiveType::Array))]
        #[case("number", Some(PrimitiveType::Number))]
        #[case("integer", Some(PrimitiveType::Integer))]
        #[case("float", None)]
        #[case("Object", None)]
        fn type_from_name(#[case] name: &str, #[case] expected: Option<PrimitiveType>) {
            assert_eq!(PrimitiveType::from_name(name), expected);
        }
    }

    mod validate {
        use super::*;

        // r[verify json-schema-v7.type.primitive]
        #[rstest::rstest]
        #[case("true", PrimitiveType::Boolean, true)]
        #[case("false", PrimitiveType::Boolean, true)]
        #[case(r#""string""#, PrimitiveType::String, true)]
        #[case("null", PrimitiveType::Null, true)]
        #[case("-42", PrimitiveType::Integer, true)]
        #[case("[1,2,3]", PrimitiveType::Array, true)]
        #[case("{}", PrimitiveType::Object, true)]
        #[case("true", PrimitiveType::String, false)]
        #[case("false", PrimitiveType::String, false)]
        #[case("null", PrimitiveType::Boolean, false)]
        #[case("123", PrimitiveType::Boolean, false)]
        #[case("[1,2,3]", PrimitiveType::Boolean, false)]
        #[case("{}", PrimitiveType::Boolean, false)]
        #[case("true", PrimitiveType::Null, false)]
        #[case("false", PrimitiveType::Null, false)]
        fn checks_type(#[case] json: &str, #[case] ty: PrimitiveType, #[case] valid: bool) {
            assert_eq!(validate(&doc(json), &type_schema(ty)).is_ok(), valid);
        }

        #[rstest::rstest]
        #[case("null", PrimitiveType::String, PrimitiveType::Null, 0..4)]
        #[case("{}", PrimitiveType::Array, PrimitiveType::Object, 0..2)]
        #[case("[1]", PrimitiveType::Object, PrimitiveType::Array, 0..3)]
        #[case("123.5", PrimitiveType::Integer, PrimitiveType::Number, 0..5)]
        #[case("true", PrimitiveType::Number, PrimitiveType::Boolean, 0..4)]
        #[case(r#""text""#, PrimitiveType::Integer, PrimitiveType::String, 0..6)]
        fn mismatch_reports_expected_actual_and_range(
            #[case] json: &str,
            #[case] ty: PrimitiveType,
            #[case] actual: PrimitiveType,
            #[case] range: core::range::Range<usize>,
        ) {
            assert_eq!(
                validate(&doc(json), &type_schema(ty)),
                Err(Error::MismatchedTypes {
                    range,
                    expected: Types(vec![ty]),
                    actual,
                })
            );
        }

        #[rstest::rstest]
        #[case(
            "null",
            PrimitiveType::Boolean,
            "mismatched types. expected boolean but found null"
        )]
        #[case(
            "1.5",
            PrimitiveType::Object,
            "mismatched types. expected object but found number"
        )]
        fn mismatch_message_names_the_types(
            #[case] json: &str,
            #[case] ty: PrimitiveType,
            #[case] message: &str,
        ) {
            let error = validate(&doc(json), &type_schema(ty)).unwrap_err();
            assert_eq!(error.to_string(), message);
        }

        // r[verify json-schema-v7.schema.boolean-true]
        #[rstest::rstest]
        #[case("5")]
        #[case(r#""text""#)]
        #[case("null")]
        #[case("[1,2]")]
        fn empty_and_true_schemas_accept_any_value(#[case] json: &str) {
            assert!(validate(&doc(json), &parse_schema("{}").unwrap()).is_ok());
            assert!(validate(&doc(json), &Schema::Bool(true)).is_ok());
        }
    }

    mod type_list {
        use super::*;

        // r[verify json-schema-v7.type.array]
        #[rstest::rstest]
        #[case(r#"["string"]"#, "string")]
        #[case(r#"["string", "null"]"#, "string | null")]
        #[case(r#"["null", "object", "array"]"#, "null | object | array")]
        fn mismatch_names_every_type(#[case] types: &str, #[case] expected: &str) {
            let error = check(&format!(r#"{{"type": {types}}}"#), "1").unwrap_err();
            assert_eq!(
                error.to_string(),
                format!("mismatched types. expected {expected} but found integer")
            );
        }

        // r[verify json-schema-v7.type.array]
        #[rstest::rstest]
        #[case::empty(r#"{"type": []}"#, "[]", 9..11)]
        #[case::unknown_name(r#"{"type": ["string", "float"]}"#, r#""float""#, 20..27)]
        #[case::not_a_string(r#"{"type": ["string", 1]}"#, "1", 20..21)]
        fn invalid_entries_are_errors(
            #[case] schema: &str,
            #[case] found: &str,
            #[case] range: core::range::Range<usize>,
        ) {
            assert_eq!(
                parse_schema(schema),
                Err(Error::InvalidType {
                    range,
                    found: found.to_string(),
                })
            );
        }
    }

    mod properties {
        use super::*;

        // r[verify json-schema-v7.object.properties]
        #[rstest::rstest]
        #[case(r#"{"a": "x"}"#)]
        #[case("{}")]
        fn matching_or_missing_property_passes(#[case] instance: &str) {
            let schema = r#"{"properties": {"a": {"type": "string"}}}"#;
            assert!(check(schema, instance).is_ok());
        }

        // r[verify json-schema-v7.object.properties]
        #[test]
        fn mismatch_reports_nested_range() {
            assert_eq!(
                check(
                    r#"{"properties": {"a": {"type": "string"}}}"#,
                    r#"{"a": 1}"#
                ),
                Err(Error::MismatchedTypes {
                    range: 6..7,
                    expected: Types(vec![PrimitiveType::String]),
                    actual: PrimitiveType::Integer,
                })
            );
        }

        // r[verify json-schema-v7.object.properties]
        #[test]
        fn nests_two_levels() {
            let schema = r#"{"properties": {"a": {"properties": {"b": {"type": "integer"}}}}}"#;
            assert!(check(schema, r#"{"a": {"b": 1}}"#).is_ok());
            assert_eq!(
                check(schema, r#"{"a": {"b": "x"}}"#),
                Err(Error::MismatchedTypes {
                    range: 12..15,
                    expected: Types(vec![PrimitiveType::Integer]),
                    actual: PrimitiveType::String,
                })
            );
        }

        // r[verify json-schema-v7.object.properties]
        #[rstest::rstest]
        #[case("5")]
        #[case(r#""text""#)]
        #[case("[1]")]
        fn non_object_instance_ignores_properties(#[case] instance: &str) {
            let schema = r#"{"properties": {"a": false}}"#;
            assert!(check(schema, instance).is_ok());
        }

        // r[verify json-schema-v7.object.properties]
        #[test]
        fn extra_members_are_ignored() {
            let schema = r#"{"properties": {"a": {"type": "string"}}}"#;
            assert!(check(schema, r#"{"a": "x", "b": 1}"#).is_ok());
        }

        // r[verify json-schema-v7.object.properties]
        #[test]
        fn true_subschema_accepts_any_value() {
            assert!(check(r#"{"properties": {"a": true}}"#, r#"{"a": 1}"#).is_ok());
        }

        // r[verify json-schema-v7.object.properties]
        #[test]
        fn false_reports_nested_range() {
            let schema = r#"{"properties": {"a": false}}"#;
            assert_eq!(
                check(schema, r#"{"a": 1}"#),
                Err(Error::FalseRoot { range: 6..7 })
            );
            assert!(check(schema, "{}").is_ok());
        }

        // r[verify json-schema-v7.object.properties]
        #[test]
        fn escaped_names_match_by_raw_text() {
            let schema = r#"{"properties": {"a\u0062": false}}"#;
            assert!(check(schema, r#"{"a\u0062": 1}"#).is_err());
            assert!(check(schema, r#"{"ab": 1}"#).is_ok());
        }

        // r[verify json-schema-v7.object.required]
        #[test]
        fn escaped_required_names_match_by_raw_text() {
            let schema = r#"{"required": ["a\u0062"]}"#;
            assert!(check(schema, r#"{"a\u0062": 1}"#).is_ok());
            assert!(check(schema, r#"{"ab": 1}"#).is_err());
        }

        // r[verify json-schema-v7.object.required]
        #[test]
        fn repeated_required_names_are_listed_once() {
            let schema = r#"{"required": ["c", "a", "a"]}"#;
            assert_eq!(
                check(schema, "{}").unwrap_err().to_string(),
                "missing required properties: `c`, `a`"
            );
        }
    }

    mod items {
        use super::*;

        #[test]
        fn schema_form_reports_first_failing_element_range() {
            assert_eq!(
                check(r#"{"items": {"type": "string"}}"#, r#"["a", 1, null]"#),
                Err(Error::MismatchedTypes {
                    range: 6..7,
                    expected: Types(vec![PrimitiveType::String]),
                    actual: PrimitiveType::Integer,
                })
            );
        }

        #[test]
        fn tuple_form_reports_failing_position_range() {
            let schema = r#"{"items": [{"type": "string"}, {"type": "integer"}]}"#;
            assert_eq!(
                check(schema, r#"["a", "b"]"#),
                Err(Error::MismatchedTypes {
                    range: 6..9,
                    expected: Types(vec![PrimitiveType::Integer]),
                    actual: PrimitiveType::String,
                })
            );
        }
    }

    mod end_to_end {
        use super::*;

        // r[verify json-schema-v7.type.primitive]
        #[rstest::rstest]
        #[case(
            r#"{"title": "Port", "description": "TCP port", "type": "integer"}"#,
            "8080",
            true
        )]
        #[case(r#"{"type": "integer"}"#, "1.5", false)]
        #[case(r#"{"type": "object"}"#, "{}", true)]
        #[case(r#"{"type": "object"}"#, "[]", false)]
        fn top_level_type(#[case] schema: &str, #[case] instance: &str, #[case] valid: bool) {
            let schema = parse_schema(schema).unwrap();
            assert_eq!(validate(&doc(instance), &schema).is_ok(), valid);
        }

        #[test]
        fn top_level_unknown_type_is_an_error() {
            assert!(matches!(
                parse_schema(r#"{"type": "float"}"#),
                Err(Error::InvalidType { found, .. }) if found == r#""float""#
            ));
        }
    }
}

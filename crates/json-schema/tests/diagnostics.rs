use std::path::Path;

use jjpwrgem_parse::{
    SyntaxOptions,
    ast::Document,
    diagnostics::{Diagnostic, Patch, Source},
};
use jjpwrgem_schema::{Report, Schema, validate};
use jjpwrgem_ui::{Color, Style};

fn render(schema: &str, input: &str) -> String {
    let parse = |text: &'static str| {
        Document::parse(text.to_owned(), SyntaxOptions::JSONC)
            .into_result()
            .unwrap()
    };
    let schema = schema.to_owned().leak();
    let input = input.to_owned().leak();
    let error = match Schema::parse(&parse(schema)) {
        Ok(parsed) => validate(&parse(input), &parsed).unwrap_err(),
        Err(error) => error,
    };
    Style::Pretty(Color::Plain).render_diagnostic(Diagnostic::from(&Report {
        error: &error,
        input: Source::File {
            source: input,
            path: Path::new("input.json"),
        },
        schema: Source::File {
            source: schema,
            path: Path::new("schema.json"),
        },
    }))
}

const SERVER: &str = r#"{
  "properties": {
    "server": {
      "required": ["host", "port"],
      "properties": {
        "host": { "type": "string" },
        "port": { "type": "integer" }
      }
    }
  }
}"#;

#[rstest::rstest]
#[case(
    "several_missing",
    r#"{"required": ["host", "port", "user"]}"#,
    r#"{"debug": true}"#
)]
#[case("nested_under_key", SERVER, r#"{"server": {"host": "localhost"}}"#)]
#[case(
    "inside_array_item",
    r#"{"items": {"required": ["id"]}}"#,
    "[\n  { \"id\": 1 },\n  { \"name\": \"b\" }\n]"
)]
#[case("typo", SERVER, r#"{"server": {"host": "localhost", "prot": 80}}"#)]
#[case(
    "typo_and_another_missing",
    r#"{"required": ["host", "port", "user"]}"#,
    "{\n  \"Host\": \"localhost\",\n  \"usr\": \"root\"\n}"
)]
#[case("required_is_a_string", r#"{"required": "port"}"#, "{}")]
#[case("required_entry_is_not_a_string", r#"{"required": ["host", 1]}"#, "{}")]
#[case(
    "mismatched_type",
    r#"{"properties": {"port": {"type": "integer"}}}"#,
    r#"{"port": "80"}"#
)]
#[case(
    "false_schema",
    r#"{"properties": {"port": false}}"#,
    r#"{"port": 80}"#
)]
#[case("invalid_schema_root", r#"["port"]"#, "{}")]
#[case("invalid_schema_type", r#"{"type": "float"}"#, "{}")]
#[case("invalid_properties", r#"{"properties": []}"#, "{}")]
#[case("invalid_items", r#"{"items": 1}"#, "[]")]
fn renders(#[case] name: &str, #[case] schema: &str, #[case] input: &str) {
    insta::assert_snapshot!(name, render(schema, input));
}

fn parse(text: &str) -> Document<String> {
    Document::parse(text.to_owned(), SyntaxOptions::JSONC)
        .into_result()
        .unwrap_or_else(|errors| panic!("{text:?} does not parse: {errors:?}"))
}

#[rstest::rstest]
#[case::closest_key(r#"{"required": ["port"]}"#, r#"{"prot": 1, "Port": 2}"#, &[(r#""Port""#, r#""port""#)])]
#[case::one_name_per_key(
    r#"{"required": ["port", "post"]}"#,
    r#"{"pot": 1}"#,
    &[(r#""pot""#, r#""port""#)]
)]
#[case::two_typos(
    r#"{"required": ["host", "port"]}"#,
    r#"{"prot": 1, "hots": 2}"#,
    &[(r#""hots""#, r#""host""#), (r#""prot""#, r#""port""#)]
)]
#[case::required_key(r#"{"required": ["port", "sort"]}"#, r#"{"sort": 1}"#, &[])]
#[case::declared_key(r#"{"required": ["port"], "properties": {"sort": {}}}"#, r#"{"sort": 1}"#, &[])]
fn suggests_renames(#[case] schema: &str, #[case] input: &str, #[case] renames: &[(&str, &str)]) {
    let error = validate(&parse(input), &Schema::parse(&parse(schema)).unwrap()).unwrap_err();
    let patches = Vec::<Patch<'_>>::from(&Report {
        error: &error,
        input: Source::Stdin(input),
        schema: Source::Stdin(schema),
    });
    let patches: Vec<_> = patches
        .iter()
        .map(|patch| {
            (
                &input[patch.span.start..patch.span.end],
                &*patch.replacement,
            )
        })
        .collect();
    assert_eq!(patches, renames);
}

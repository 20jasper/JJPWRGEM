use std::{fs, path::Path};

use rstest::rstest;

use crate::common::{Output, cli, cli_snapshot, exec_cmd};

const FLAG: &str = "--experimental-schema-use-at-your-own-risk";

/// Runs in its own folder, so that errors show a relative path
fn check(name: &str, schema: &str, args: &[&str], input: &str) -> Output {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("schema.json"), schema).unwrap();
    exec_cmd(
        cli()
            .current_dir(folder)
            .args(["check", FLAG, "schema.json"])
            .args(args),
        Some(input.into()),
    )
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

#[rstest]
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
#[case("schema_syntax_error", r#"{"type": "object",}"#, "{}")]
#[case("input_syntax_error", SERVER, r#"{"server": 1,}"#)]
fn rejects(#[case] name: &str, #[case] schema: &str, #[case] input: &str) {
    let output = check(name, schema, &[], input);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    cli_snapshot!(format!("schema_{name}"), output.snapshot_display());
}

#[rstest]
#[case::json("accepts_json", &[], r#"{"server": {"host": "a", "port": 1}}"#)]
#[case::jsonc(
    "accepts_jsonc",
    &["--parser", "jsonc"],
    "{\"server\": {\"host\": \"a\", \"port\": 1}} // c"
)]
fn accepts(#[case] name: &str, #[case] args: &[&str], #[case] input: &str) {
    let output = check(name, SERVER, args, input);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn jsonlines_is_a_usage_error() {
    let output = check("jsonlines", SERVER, &["--parser", "jsonlines"], "{}");
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    cli_snapshot!("schema_jsonlines", output.snapshot_display());
}

#[test]
fn unreadable_schema() {
    let output = exec_cmd(
        cli().args(["check", FLAG, "no_such_schema.json"]),
        Some("{}".into()),
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        output
            .stderr
            .starts_with("error: failed to read schema `no_such_schema.json`: "),
        "{output:?}"
    );
}

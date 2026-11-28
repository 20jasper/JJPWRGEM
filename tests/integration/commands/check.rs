use rstest::rstest;

use crate::{
    common::{assert_cli_snapshot, cli, cli_snapshot, exec_cmd},
    test_json::*,
};

#[rstest]
#[case(crate::common::fixture_tuple!(OBJECT_MISSING_COLON_WITH_COMMA))]
#[case(crate::common::fixture_tuple!(OBJECT_MISSING_COLON_WITH_LEADING_WHITESPACE))]
#[case(crate::common::fixture_tuple!(OBJECT_MISSING_COLON_WITH_NULL))]
#[case(crate::common::fixture_tuple!(OBJECT_MISSING_COLON_WITH_CLOSED_CURLY))]
#[case(crate::common::fixture_tuple!(OBJECT_MISSING_COLON))]
#[case(crate::common::fixture_tuple!(OBJECT_MISSING_VALUE))]
#[case(crate::common::fixture_tuple!(OBJECT_MISSING_COMMA_BETWEEN_VALUES))]
#[case(crate::common::fixture_tuple!(OBJECT_MISSING_COMMA_OR_CLOSING_WITH_WHITESPACE))]
#[case(crate::common::fixture_tuple!(OBJECT_TRAILING_COMMA_WITH_CLOSED))]
#[case(crate::common::fixture_tuple!(OBJECT_TRAILING_COMMA))]
#[case(crate::common::fixture_tuple!(OBJECT_LINE_COMMENT))]
#[case(crate::common::fixture_tuple!(OBJECT_BLOCK_COMMENT))]
#[case(crate::common::fixture_tuple!(OBJECT_UNCLOSED_BLOCK_COMMENT))]
#[case(crate::common::fixture_tuple!(OBJECT_DOUBLE_OPEN_CURLY))]
#[case(crate::common::fixture_tuple!(OBJECT_OPEN_CURLY))]
#[case(crate::common::fixture_tuple!(CLOSED_CURLY))]
#[case(crate::common::fixture_tuple!(EMPTY_INPUT))]
#[case(crate::common::fixture_tuple!(DOUBLE_QUOTE))]
#[case(crate::common::fixture_tuple!(OBJECT_WITH_LINE_BREAK_VALUE))]
#[case(crate::common::fixture_tuple!(OBJECT_WITH_ADJACENT_STRINGS))]
#[case(crate::common::fixture_tuple!(OBJECT_EMPTY_THEN_OPEN))]
#[case(crate::common::fixture_tuple!(UNEXPECTED_CHARACTER))]
#[case(crate::common::fixture_tuple!(UNEXPECTED_ESCAPED_CHARACTER))]
#[case(crate::common::fixture_tuple!(LEADING_ZERO_MINUS_SIGN_NONZERO))]
#[case(crate::common::fixture_tuple!(LEADING_ZERO_MINUS_SIGN_ZERO))]
#[case(crate::common::fixture_tuple!(LEADING_ZERO_NON_ZERO))]
#[case(crate::common::fixture_tuple!(LEADING_ZERO_ZERO))]
#[case(crate::common::fixture_tuple!(MINUS_SIGN))]
#[case(crate::common::fixture_tuple!(UNEXPECTED_LETTER_IN_NEGATIVE))]
#[case(crate::common::fixture_tuple!(UNEXPECTED_LETTER_IN_NUMBER))]
#[case(crate::common::fixture_tuple!(NEGATIVE_FRACTION_MISSING_INTEGER))]
#[case(crate::common::fixture_tuple!(MISSING_FRACTION))]
#[case(crate::common::fixture_tuple!(EXPONENT_MISSING_TRAILING_DIGITS))]
#[case(crate::common::fixture_tuple!(EXPONENT_MISSING_DIGITS_AFTER_SIGN))]
#[case(crate::common::fixture_tuple!(ARRAY_OPEN))]
#[case(crate::common::fixture_tuple!(ARRAY_OPEN_WITH_VALUE))]
#[case(crate::common::fixture_tuple!(ARRAY_MISSING_VALUE))]
#[case(crate::common::fixture_tuple!(INVALID_HEX_DIGIT_IN_ESCAPE))]
#[case(crate::common::fixture_tuple!(INVALID_ESCAPED_CURLY))]
fn annotate_test_json_failure_snapshots(#[case] (name, json): (&str, &str)) {
    assert_cli_snapshot!(
        name.to_ascii_lowercase(),
        ["check"],
        Some(json.as_bytes()),
        false
    );
}

#[test]
fn check_help_snapshot() {
    assert_cli_snapshot!("check_help", ["check", "--help"], None, true);
}

#[test]
fn no_stdin() {
    assert_cli_snapshot!("no_stdin", ["check"], None, false);
}

#[rstest::rstest]
#[case(r#"{"coolKey"}"#, "failure")]
#[case(r#"{"hello I am valid": null} "#, "success")]
fn docs(#[case] input: &str, #[case] postfix: &str) {
    insta::with_settings!({
        prepend_module_to_snapshot => false,
    }, {
        let mut cmd = cli();
        cmd.args(["check"]);

        let output = exec_cmd(&mut cmd, Some(input.as_bytes().to_vec()));

        cli_snapshot!(format!("check_{postfix}"), output.docs_display_stdin());
    });
}

#[rstest]
#[case("jsonc_accepts_line_comment", OBJECT_LINE_COMMENT, true)]
#[case("jsonc_accepts_block_comment", OBJECT_BLOCK_COMMENT, true)]
#[case("jsonc_accepts_trailing_commas", r#"{"a": [1, 2,], }"#, true)]
#[case(
    "jsonc_accepts_nested_trailing_commas",
    r#"{"a": [1,], "b": {"c": 1,},}"#,
    true
)]
#[case("jsonc_rejects_missing_colon", OBJECT_MISSING_COLON, false)]
#[case(
    "jsonc_rejects_unclosed_block_comment",
    OBJECT_UNCLOSED_BLOCK_COMMENT,
    false
)]
fn jsonc(#[case] name: &str, #[case] input: &str, #[case] success: bool) {
    assert_cli_snapshot!(
        name,
        ["check", "--parser", "jsonc"],
        Some(input.as_bytes()),
        success
    );
}

#[test]
fn json_rejects_comments() {
    assert_cli_snapshot!(
        "json_rejects_comments",
        ["check", "--parser", "json"],
        Some(OBJECT_LINE_COMMENT.as_bytes()),
        false
    );
}

#[rstest]
#[case(
    "reports_every_comma_error",
    r#"{"a": [1 2,,3,], "b": 1 "c": 2,}"#,
    "json"
)]
#[case(
    "reports_every_comma_error_jsonc",
    r#"{"a": [1 2,,3,], "b": 1 "c": 2,}"#,
    "jsonc"
)]
#[case(
    "reports_every_comma_mistake_in_an_object",
    r#"{,"a": 1 "b": 2,, "c": 3,}"#,
    "json"
)]
#[case("reports_every_comma_mistake_in_an_array", "[,1 2,,3,]", "json")]
#[case(
    "reports_comma_mistakes_in_nested_values",
    r#"{"a": [1 2, {"b": 1,, "c": [3,]}], "d": {"e": 1 "f": 2}}"#,
    "json"
)]
#[case(
    "reports_comma_errors_then_unrecoverable",
    r#"{"a": 1 "b": 2,, "c": }"#,
    "json"
)]
fn reports_every_recovered_error(#[case] name: &str, #[case] input: &str, #[case] parser: &str) {
    assert_cli_snapshot!(
        name,
        ["check", "--parser", parser],
        Some(input.as_bytes()),
        false
    );
}

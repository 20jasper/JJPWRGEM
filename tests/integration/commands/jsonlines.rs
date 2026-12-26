use rstest::rstest;

use crate::common::{assert_cli_snapshot, cli, cli_snapshot, cli_snapshot_unless_same, exec_cmd};

#[rstest]
#[case("blank_line", "{\"a\":1}\n\n{\"b\":2}")]
#[case("invalid_json", "{\"a\":1}\n{bad}")]
fn check_invalid(#[case] name: &str, #[case] input: &str) {
    assert_cli_snapshot!(
        name,
        ["check", "--parser", "jsonlines"],
        Some(input.as_bytes()),
        false
    );
}

#[rstest]
#[case("errors_on_two_lines", "{\"a\" 1 \"b\":2}\n{\"c\":1}\n[1 2]\n")]
#[case("multiple_errors_on_one_line", "{\"a\" 1 \"b\" 2 \"c\":3}\n")]
fn every_error(#[case] name: &str, #[case] input: &str) {
    let check = exec_cmd(
        cli().args(["check", "--parser", "jsonlines"]),
        Some(input.into()),
    );
    let format = exec_cmd(
        cli().args(["format", "--parser", "jsonlines"]),
        Some(input.into()),
    );

    assert!(!check.status.success(), "{}", check.snapshot_display());
    assert!(!format.status.success(), "{}", format.snapshot_display());
    cli_snapshot!(format!("check_{name}"), check.snapshot_display());
    cli_snapshot_unless_same!(&format!("format_{name}"), &check, &format);
}

#[rstest]
#[case("format_single", "{ \"a\" : 1 }")]
#[case("format_multi", "{ \"a\" : 1 }\n{ \"b\" : 2 }")]
#[case("format_trailing_newline", "{ \"a\" : 1 }\n")]
fn format_valid(#[case] name: &str, #[case] input: &str) {
    assert_cli_snapshot!(
        name,
        ["format", "--parser", "jsonlines"],
        Some(input.as_bytes()),
        true
    );
}

#[rstest]
#[case(&["--end-of-line", "lf"], "{\"a\":1}\n{\"b\":2}\n")]
#[case(&["--end-of-line", "crlf"], "{\"a\":1}\r\n{\"b\":2}\n")]
#[case(&["--eol", "crlf"], "{\"a\":1}\r\n{\"b\":2}\n")]
fn format_line_endings(#[case] args: &[&str], #[case] expected: &str) {
    let output = exec_cmd(
        cli()
            .args(["format", "--parser", "jsonlines"])
            .args(args.iter().copied()),
        Some(b"{ \"a\" : 1 }\n{ \"b\" : 2 }".to_vec()),
    );
    assert!(output.status.success(), "{}", output.snapshot_display());
    assert_eq!(expected, output.stdout);
}

#[rstest]
#[case(&["--parser", "jsonlines", "--uglify"], "json_lines_conflicts_with_uglify")]
#[case(
    &["--parser", "jsonlines", "--preferred-width", "100"],
    "json_lines_conflicts_with_preferred_width"
)]
fn format_conflicts(#[case] args: &[&str], #[case] snapshot_name: &str) {
    assert_cli_snapshot!(
        snapshot_name,
        [&["format"], args].concat(),
        Some(b"{}"),
        false
    );
}

#[rstest]
#[case(
    &["--uglify", "--preferred-width", "24", "--parser", "jsonlines"],
    &["--parser", "jsonlines", "--uglify"],
    "json_lines_with_uglify_and_preferred_width_reports_uglify_first"
)]
#[case(
    &["--parser", "jsonlines", "--preferred-width", "80"],
    &["--parser", "jsonlines", "--preferred-width", "100"],
    "json_lines_conflicts_with_default_preferred_width"
)]
fn format_conflicts_reported_alike(
    #[case] args: &[&str],
    #[case] baseline: &[&str],
    #[case] snapshot_name: &str,
) {
    let baseline = exec_cmd(cli().arg("format").args(baseline), Some(b"{}".into()));
    let output = exec_cmd(cli().arg("format").args(args), Some(b"{}".into()));

    assert!(!output.status.success(), "{}", output.snapshot_display());
    cli_snapshot_unless_same!(snapshot_name, &baseline, &output);
}

#[test]
fn check_trailing_content_keeps_later_lines() {
    assert_cli_snapshot!(
        "check_trailing_content",
        ["check", "--parser", "jsonlines"],
        Some(b"1 2\n3\n4"),
        false
    );
}

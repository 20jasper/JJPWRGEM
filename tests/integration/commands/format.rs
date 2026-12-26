use jjpwrgem_parse::{SyntaxOptions, ast::Document, format::uglify_document};

use crate::{
    common::{
        assert_cli_snapshot, cli, cli_snapshot, cli_snapshot_unless_same, exec_cmd, format_template,
    },
    test_json::*,
};

#[test]
fn rejects_jsonc_parser() {
    assert_cli_snapshot!(
        "rejects_jsonc_parser",
        ["format", "--parser", "jsonc"],
        Some(b"{}"),
        false
    );
}

#[test]
fn reports_every_error() {
    assert_cli_snapshot!(
        "format_reports_every_error",
        ["format"],
        Some(b"{\"a\" 1 \"b\":[1 2]}"),
        false
    );
}

#[rstest::rstest]
#[case(crate::common::fixture_tuple!(STRAY_EXPONENT_IN_ARRAY))]
#[case(crate::common::fixture_tuple!(STRAY_EXPONENT_AS_OBJECT_VALUE))]
#[case(crate::common::fixture_tuple!(STRAY_EXPONENT_AFTER_SPACE))]
#[case(crate::common::fixture_tuple!(STRAY_ZERO_EXPONENT_AFTER_SPACE))]
#[case(crate::common::fixture_tuple!(EXPONENT_TWICE))]
#[case(crate::common::fixture_tuple!(STRAY_EXPONENT_STANDALONE))]
#[case(crate::common::fixture_tuple!(STRAY_EXPONENT_AFTER_VALUE))]
fn rejects_stray_exponent(#[case] (name, input): (&str, &str)) {
    let check = exec_cmd(cli().arg("check"), Some(input.into()));
    let format = exec_cmd(cli().arg("format"), Some(input.into()));

    assert!(!format.status.success(), "{}", format.snapshot_display());
    cli_snapshot_unless_same!(
        &format!("format_{}", name.to_ascii_lowercase()),
        &check,
        &format
    );
}

#[test]
fn drops_only_zero_exponents() {
    let mut cmd = cli();
    cmd.arg("format");

    let output = exec_cmd(&mut cmd, Some(b"[1e0, 1e5]".to_vec()));
    assert!(output.status.success(), "{}", output.snapshot_display());
    assert_eq!("[1, 1e5]", output.stdout.trim_end());
}

#[rstest_reuse::apply(format_template)]
fn prettify(#[case] (name, input): (&str, &str)) {
    assert_cli_snapshot!(name.to_string(), ["format"], Some(input.as_bytes()), true);
}

#[rstest_reuse::apply(format_template)]
fn uglify(#[case] (name, input): (&str, &str)) {
    let pretty = exec_cmd(cli().arg("format"), Some(input.into()));
    let uglified = exec_cmd(cli().args(["format", "--uglify"]), Some(input.into()));

    assert!(uglified.status.success(), "{}", uglified.snapshot_display());
    cli_snapshot_unless_same!(&format!("uglify_{name}"), &pretty, &uglified);

    // the library entry point for an already parsed document runs other code than the CLI
    let doc = Document::parse(input, SyntaxOptions::JSON)
        .into_result()
        .unwrap();
    assert_eq!(format!("{}\n", uglify_document(&doc)), uglified.stdout);
}

#[rstest::rstest]
#[case(34, "below_threshold")]
#[case(35, "above_threshold")]
fn preferred_width_threshold(#[case] preferred_width: usize, #[case] label: &str) {
    assert_cli_snapshot!(
        format!("preferred_width_{label}"),
        ["format", "--preferred-width", &preferred_width.to_string()],
        Some(ARRAY_WITH_LONG_STRING.as_bytes()),
        true
    );
}

// Snapshots normalize newlines to LF, so we assert directly to preserve each line ending.
#[rstest::rstest]
#[case(&["--end-of-line", "lf"], "[\n  null\n]\n")]
#[case(&["--end-of-line", "crlf"], "[\r\n  null\r\n]\n")]
#[case(&["--eol", "lf"], "[\n  null\n]\n")]
#[case(&["--eol", "crlf"], "[\r\n  null\r\n]\n")]
fn preferred_line_endings(#[case] args: &[&str], #[case] expected: &str) {
    let mut cmd = cli();
    cmd.args(["format", "--preferred-width", "0"]);
    cmd.args(args.iter().copied());

    let output = exec_cmd(&mut cmd, Some(b"[null]".to_vec()));
    assert!(output.status.success(), "{}", output.snapshot_display());
    assert_eq!(expected, output.stdout);
}

#[rstest::rstest]
#[case(&["--mode", "uglify"], "{\"a\":[1,2]}")]
#[case(&["--mode=uglify"], "{\"a\":[1,2]}")]
#[case(&["--mode", "pretty"], "{ \"a\": [1, 2] }\n")]
#[case(&["-u"], "{\"a\":[1,2]}")]
fn mode(#[case] args: &[&str], #[case] expected: &str) {
    let mut cmd = cli();
    cmd.args(std::iter::once("format").chain(args.iter().copied()));

    let output = exec_cmd(&mut cmd, Some(br#"{ "a": [1,  2] }"#.to_vec()));
    assert!(output.status.success(), "{}", output.snapshot_display());
    assert_eq!(expected.trim_end(), output.stdout.trim_end());
}

#[rstest::rstest]
#[case(&["--preferred-width=-1"], "preferred_width_invalid_negative")]
#[case(&["--preferred-width"], "preferred_width_invalid_missing")]
#[case(&["--preferred-width=abc"], "preferred_width_invalid_letters")]
#[case(&["--eol"], "eol_invalid_missing")]
#[case(&["--eol=what"], "eol_invalid_wrong")]
#[case(&["--eol=899889"], "eol_invalid_number")]
#[case(&["--uglify", "--preferred-width", "24"], "preferred_width_conflict")]
#[case(&["-u", "--mode", "pretty"], "mode_short_uglify_with_mode_pretty")]
#[case(&["--mode", "fancy"], "mode_invalid")]
fn invalid_args(#[case] args: &[&str], #[case] snapshot_name: &str) {
    assert_cli_snapshot!(snapshot_name, [&["format"], args].concat(), None, false);
}

const UGLIFY_WITH_WIDTH: &[&str] = &["--uglify", "--preferred-width", "24"];
const UGLIFY_TWICE: &[&str] = &["-u", "--mode", "pretty"];

#[rstest::rstest]
#[case(&["--preferred-width", "24", "--uglify"], UGLIFY_WITH_WIDTH, "preferred_width_conflict_width_then_uglify")]
#[case(&["--uglify", "--preferred-width", "80"], UGLIFY_WITH_WIDTH, "preferred_width_conflict_uglify_then_default_width")]
#[case(&["--mode", "uglify", "--preferred-width", "80"], UGLIFY_WITH_WIDTH, "mode_uglify_with_preferred_width")]
#[case(&["-u", "--preferred-width", "80"], UGLIFY_WITH_WIDTH, "mode_short_uglify_with_preferred_width")]
#[case(&["--uglify", "--mode", "uglify"], UGLIFY_TWICE, "mode_uglify_twice")]
fn invalid_args_reported_alike(
    #[case] args: &[&str],
    #[case] baseline: &[&str],
    #[case] snapshot_name: &str,
) {
    let baseline = exec_cmd(cli().arg("format").args(baseline), None);
    let output = exec_cmd(cli().arg("format").args(args), None);

    assert!(!output.status.success(), "{}", output.snapshot_display());
    cli_snapshot_unless_same!(snapshot_name, &baseline, &output);
}

#[test]
fn help_subcommand() {
    assert_cli_snapshot!("format_help", ["format", "--help"], None, true);
}

#[rstest::rstest]
#[case(&[], r#"{ "rust":"is a must"   } "#, "pretty")]
#[case(&["--uglify"], r#"{ "shoppingList": ["cheese", "slushy machine"]   } "#, "uglify")]
fn docs(#[case] args: &[&str], #[case] input: &str, #[case] postfix: &str) {
    insta::with_settings!({
        prepend_module_to_snapshot => false,
    }, {
        let mut cmd = cli();
        cmd.args(std::iter::once("format").chain(args.iter().copied()));

        let output = exec_cmd(&mut cmd, Some(input.as_bytes().to_vec()));

        cli_snapshot!(format!("format_{postfix}"), output.docs_display_stdin());
    });
}

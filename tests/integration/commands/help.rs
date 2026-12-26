use rstest::rstest;

use crate::common::{assert_cli_snapshot, cli, cli_snapshot_unless_same, exec_cmd};

#[rstest]
#[case(vec![], "no_args", false)]
#[case(vec!["--help"], "long_help", true)]
fn check_help_snapshot(#[case] args: Vec<&str>, #[case] name: &str, #[case] success: bool) {
    assert_cli_snapshot!(name, &args, None, success);
}

#[test]
fn short_help() {
    let long = exec_cmd(cli().arg("--help"), None);
    let short = exec_cmd(cli().arg("-h"), None);

    assert!(short.status.success(), "{}", short.snapshot_display());
    cli_snapshot_unless_same!("short_help", &long, &short);
}

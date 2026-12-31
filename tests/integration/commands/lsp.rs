use crate::common::assert_cli_snapshot;

#[test]
fn print_config_schema() {
    assert_cli_snapshot!(
        "lsp_print_config_schema",
        ["lsp", "--print-config-schema"],
        None,
        true
    );
}

use std::{collections::HashMap, ffi::OsStr, fs};

use insta::assert_snapshot;

use crate::common::{Output, cli, cli_snapshot_unless_same, exec_cmd};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JsonResult {
    Fail,
    Pass,
    Indeterminate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Case {
    text: Vec<u8>,
    file_name: String,
    expected: JsonResult,
}

const CONFORMANCE_PATH: &str = "./tests/conformance/JSONTestSuite/test_parsing";
const FILENAME_FILTER: [&str; 3] = [
    // should expect comma or closed
    "n_array_colon_instead_of_comma.json",
    "n_array_items_separated_by_semicolon.json",
    "n_structure_open_array_object",
];

fn get_tests() -> (Vec<Case>, usize, usize) {
    let entries = fs::read_dir(CONFORMANCE_PATH).unwrap();
    let mut total = 0;
    let mut cases = Vec::new();

    let json_files = entries.filter_map(|entry| {
        let entry = entry.unwrap();
        if !entry.file_type().unwrap().is_file() {
            return None;
        }

        let path = entry.path();
        if path.extension() != Some(OsStr::new("json")) {
            return None;
        }
        Some(path)
    });

    for path in json_files {
        total += 1;

        let file_name = path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_ascii_lowercase();
        if FILENAME_FILTER
            .iter()
            .any(|x| file_name.contains(&x.to_ascii_lowercase()))
        {
            continue;
        }

        let expected = match file_name.chars().next().unwrap() {
            'i' => JsonResult::Indeterminate,
            'y' => JsonResult::Pass,
            'n' => JsonResult::Fail,
            _ => continue,
        };
        cases.push(Case {
            text: std::fs::read(&path).expect("should be able to read file"),
            file_name,
            expected,
        });
    }

    let rest = cases.len();
    (cases, total, rest)
}

mod common {}

fn assert_expected(case: &Case, output: &Output) {
    assert!(
        case.expected != JsonResult::Fail || !output.status.success(),
        "expected failure: {}",
        case.file_name,
    );
    assert!(
        case.expected != JsonResult::Pass || output.status.success(),
        "expected success: {}",
        case.file_name,
    );
}

#[test]
fn feature() {
    let (mut cases, total, rest) = get_tests();
    assert_eq!(rest, 315);
    assert_eq!(total, 318);

    cases.sort_by(|a, b| a.file_name.cmp(&b.file_name));

    // some files of the suite hold the same bytes, so the first one is the baseline for the rest
    let mut seen = HashMap::<&[u8], Output>::new();

    for case in &cases {
        let pretty = exec_cmd(cli().args(["format"]), Some(case.text.clone()));
        let uglified = exec_cmd(cli().args(["format", "--uglify"]), Some(case.text.clone()));

        let name = format!("{}-format", case.file_name);
        match seen.get(case.text.as_slice()) {
            Some(first) => cli_snapshot_unless_same!(&name, first, &pretty),
            None => assert_snapshot!(name, pretty.snapshot_display()),
        }
        cli_snapshot_unless_same!(
            &format!("{}-format---uglify", case.file_name),
            &pretty,
            &uglified
        );

        assert_expected(case, &pretty);
        assert_expected(case, &uglified);

        seen.entry(&case.text).or_insert(pretty);
    }
}

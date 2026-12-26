use std::{collections::BTreeMap, fs};

/// A hand-written case and a JSONTestSuite file with the same input. The suites are independent,
/// so neither can be the other's baseline.
const ALLOWED: &[&[&str]] = &[
    &[
        "integration__commands__check__array_open",
        "integration__conformance__n_structure_lone-open-bracket.json-format",
    ],
    &[
        "integration__commands__check__double_quote",
        "integration__conformance__n_string_single_doublequote.json-format",
    ],
    &[
        "integration__commands__check__empty_input",
        "integration__conformance__n_structure_no_data.json-format",
    ],
    &[
        "integration__commands__check__object_open_curly",
        "integration__conformance__n_structure_open_object.json-format",
    ],
    &[
        "integration__commands__format__ARRAY_EMPTY",
        "integration__conformance__y_array_empty.json-format",
    ],
    &[
        "integration__commands__format__STANDALONE_FALSE",
        "integration__conformance__y_structure_lonely_false.json-format",
    ],
    &[
        "integration__commands__format__STANDALONE_NULL",
        "integration__conformance__y_structure_lonely_null.json-format",
    ],
    &[
        "integration__commands__format__STANDALONE_TRUE",
        "integration__conformance__y_structure_lonely_true.json-format",
    ],
];

#[test]
fn no_snapshot_is_stored_twice() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/integration/snapshots");
    let mut by_content = BTreeMap::<String, Vec<String>>::new();

    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|x| x != "snap") {
            continue;
        }
        let snapshot = fs::read_to_string(&path).unwrap();
        let (_metadata, body) = snapshot.split_once("\n---\n").unwrap();
        let content = body
            .lines()
            .filter(|line| !line.starts_with("args: "))
            .collect::<Vec<_>>()
            .join("\n");
        by_content
            .entry(content)
            .or_default()
            .push(path.file_stem().unwrap().to_string_lossy().into_owned());
    }

    let mut duplicates = by_content
        .into_values()
        .filter(|names| names.len() > 1)
        .collect::<Vec<_>>();
    for names in &mut duplicates {
        names.sort();
    }
    duplicates.sort();

    assert_eq!(
        duplicates, ALLOWED,
        "snapshots with the same content. Compare the run with its baseline in the test \
         (`cli_snapshot_unless_same!`) instead of storing it again, or allow it with a reason."
    );
}

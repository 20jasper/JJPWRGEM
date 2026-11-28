#![feature(new_range)]
#![allow(
    clippy::single_range_in_vec_init,
    reason = "each case lists the expected error ranges, and one error is one range"
)]

use core::range::Range;

use jjpwrgem_parse::{Error, Kind, Node, SyntaxOptions, ast::Document};
use rstest::rstest;

fn error_ranges(errors: &[Error]) -> Vec<Range<usize>> {
    errors.iter().map(|error| *error.range()).collect()
}

fn shape(node: Node<'_>) -> String {
    match node.kind() {
        Kind::Array(array) => {
            let items = array.iter().map(shape).collect::<Vec<_>>();
            format!("[{}]", items.join(","))
        }
        Kind::Object(object) => {
            let members = object
                .iter()
                .map(|(key, value)| format!("{}:{}", key.raw(), shape(value)))
                .collect::<Vec<_>>();
            format!("{{{}}}", members.join(","))
        }
        _ => node.text().to_string(),
    }
}

fn recovered(source: &str, options: SyntaxOptions) -> (String, Vec<Error>) {
    let (doc, errors) = Document::parse_tolerant(source, options);
    let doc = doc.expect("every error should be recovered");
    (shape(doc.root()), errors)
}

#[rstest]
#[case(r#"{"a":1 "b":2}"#, r"{a:1,b:2}", &[7..10])]
#[case(r#"{"a":1,,"b":2}"#, r"{a:1,b:2}", &[7..8])]
#[case(r#"{,"a":1}"#, r"{a:1}", &[1..2])]
#[case(r#"{"a":1,}"#, r"{a:1}", &[7..8])]
#[case("[1 2]", "[1,2]", &[3..4])]
#[case("[1,,2]", "[1,2]", &[3..4])]
#[case("[,1]", "[1]", &[1..2])]
#[case("[1,]", "[1]", &[3..4])]
#[case(r#"{"a":[1 2],"b":{"c":1 "d":2}}"#, r"{a:[1,2],b:{c:1,d:2}}", &[8..9, 22..25])]
#[case(r#"{"a":1,,}"#, r"{a:1}", &[7..8, 8..9])]
#[case(r"[1 2,,3,]", "[1,2,3]", &[3..4, 5..6, 8..9])]
#[case(r#"{"a":1 "b":2,,"c":[3,]}"#, r"{a:1,b:2,c:[3]}", &[7..10, 13..14, 21..22])]
fn json_commas_are_recovered(
    #[case] source: &str,
    #[case] expected: &str,
    #[case] ranges: &[Range<usize>],
) {
    let (tree, errors) = recovered(source, SyntaxOptions::JSON);
    assert_eq!(tree, expected);
    assert_eq!(error_ranges(&errors), ranges);
    assert_eq!(
        errors.first(),
        Document::parse(source, SyntaxOptions::JSON).err().as_ref()
    );
}

#[rstest]
#[case(r#"{,"a":1}"#, r"{a:1}", 1)]
#[case("[1 2]", "[1,2]", 1)]
fn jsonc_recovers_what_it_does_not_accept(
    #[case] source: &str,
    #[case] expected: &str,
    #[case] error_count: usize,
) {
    let (tree, errors) = recovered(source, SyntaxOptions::JSONC);
    assert_eq!(tree, expected);
    assert_eq!(errors.len(), error_count);
}

#[rstest]
#[case(r#"{"a":1,}"#, r"{a:1}")]
#[case("[1,]", "[1]")]
#[case(r#"{"a":[1,],}"#, r"{a:[1]}")]
fn jsonc_accepts_trailing_commas_without_errors(#[case] source: &str, #[case] expected: &str) {
    let (tree, errors) = recovered(source, SyntaxOptions::JSONC);
    assert_eq!(tree, expected);
    assert_eq!(errors, []);
}

#[rstest]
#[case(r#"{"a" 1}"#)]
#[case("[1 2] 3")]
fn unrecoverable_errors_stop_the_parse(#[case] source: &str) {
    let (doc, errors) = Document::parse_tolerant(source, SyntaxOptions::JSON);
    assert!(doc.is_none());
    let strict = Document::parse(source, SyntaxOptions::JSON).unwrap_err();
    assert_eq!(errors.first(), Some(&strict));
}

#[test]
fn an_unrecoverable_error_after_a_recovery_is_last() {
    let source = r#"{"a":1,, "b" 2}"#;
    let (doc, errors) = Document::parse_tolerant(source, SyntaxOptions::JSON);
    assert!(doc.is_none());
    assert_eq!(error_ranges(&errors), [7..8, 13..14]);
}

#[rstest]
#[case(r#"{"a":[1,2],"b":{"c":null}}"#)]
#[case("[1,2,3]")]
#[case(r#""text""#)]
fn valid_input_parses_the_same_with_no_errors(#[case] source: &str) {
    let (doc, errors) = Document::parse_tolerant(source, SyntaxOptions::JSON);
    assert_eq!(
        doc,
        Some(Document::parse(source, SyntaxOptions::JSON).unwrap())
    );
    assert_eq!(errors, []);
}

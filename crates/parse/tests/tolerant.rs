use jjpwrgem_parse::{Kind, Node, SyntaxOptions, ast::Document};
use rstest::rstest;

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

#[rstest]
#[case(r#"{"a":1 "b":2}"#, r"{a:1,b:2}")]
#[case(r#"{"a":1,,"b":2}"#, r"{a:1,b:2}")]
#[case(r#"{,"a":1}"#, r"{a:1}")]
#[case("[1,,2,]", "[1,2]")]
#[case("[,1 2]", "[1,2]")]
#[case(r#"{"a":[1 2],"b":{"c":1 "d":2}}"#, r"{a:[1,2],b:{c:1,d:2}}")]
fn recovered_commas_leave_the_intended_tree(#[case] source: &str, #[case] expected: &str) {
    let (doc, errors) = Document::parse_tolerant(source, SyntaxOptions::JSON);
    assert_ne!(errors, []);
    assert_eq!(
        shape(doc.expect("every error should be recovered").root()),
        expected
    );
}

#[rstest]
#[case(r#"{"a":[1,2],"b":{"c":null}}"#)]
#[case("[1,2,3]")]
#[case(r#""text""#)]
fn valid_input_parses_the_same_with_no_errors(#[case] source: &str) {
    let (doc, errors) = Document::parse_tolerant(source, SyntaxOptions::JSON);
    assert_eq!(doc.ok(), Document::parse(source, SyntaxOptions::JSON).ok());
    assert_eq!(errors, []);
}

#[rstest]
#[case::missing_commas_in_array("[1 2 3]", SyntaxOptions::JSON, 2, true)]
#[case::missing_commas_in_nested_values(
    r#"{"a":[1 2,{"b":1 "c":2}],"d":{"e":1 "f":2}}"#,
    SyntaxOptions::JSON,
    3,
    true
)]
#[case::recoverable_then_unrecoverable(r#"{"a":1 "b":2,, "c":}"#, SyntaxOptions::JSON, 3, false)]
#[case::jsonc_accepts_nested_trailing_commas(
    r#"{"a":[1,],"b":{"c":1,},}"#,
    SyntaxOptions::JSONC,
    0,
    true
)]
fn reports_every_error_in_one_pass(
    #[case] source: &str,
    #[case] options: SyntaxOptions,
    #[case] error_count: usize,
    #[case] recovered: bool,
) {
    let (doc, errors) = Document::parse_tolerant(source, options);
    assert_eq!(errors.len(), error_count);
    assert_eq!(doc.is_ok(), recovered);
}

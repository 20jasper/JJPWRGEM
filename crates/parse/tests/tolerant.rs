use jjpwrgem_parse::{
    Kind, Node, SyntaxOptions,
    ast::Document,
    diagnostics::{Applicability, Patch},
};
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
#[case(r#"{"a" 1}"#, r"{a:1}")]
#[case(r#"{"a" [1,2],"b" {"c" null}}"#, r"{a:[1,2],b:{c:null}}")]
#[case(r#"{"a" "b" "c" "d"}"#, r#"{a:"b",c:"d"}"#)]
#[case("[1,2", "[1,2]")]
#[case("[1,", "[1]")]
#[case(r#"{"a":1"#, r"{a:1}")]
#[case("{", "{}")]
#[case("[", "[]")]
#[case("[[1", "[[1]]")]
#[case(r#"{"a":[1"#, r"{a:[1]}")]
#[case(r#"{"a":[{"b":2"#, r"{a:[{b:2}]}")]
#[case("[1]]", "[1]")]
#[case("{}}]", "{}")]
#[case(r#"{"a":1}}}"#, r"{a:1}")]
#[case(r#"{"a" 1 "b":[1 2"#, r"{a:1,b:[1,2]}")]
#[case(r#"{"a" 1,, "b":[1,,2]}]"#, r"{a:1,b:[1,2]}")]
#[case("[1.]", "[1]")]
#[case("1.", "1")]
#[case(r#"{"a": -2., "b" 3.}"#, r"{a:-2,b:3}")]
#[case("[1. , 2. ]", "[1,2]")]
fn recovered_input_leaves_the_intended_tree(#[case] source: &str, #[case] expected: &str) {
    let (doc, errors) = Document::parse_tolerant(source, SyntaxOptions::JSON);
    assert_ne!(errors, []);
    assert_eq!(
        shape(doc.expect("every error should be recovered").root()),
        expected
    );
}

#[test]
fn a_dot_without_digits_is_one_error() {
    let (doc, errors) = Document::parse_tolerant("[1.]", SyntaxOptions::JSON);
    assert_eq!(errors.len(), 1);
    assert!(doc.is_ok());
}

#[rstest]
#[case::letter("[1.x]", false)]
#[case::string(r#"[1."a"]"#, true)]
fn a_dot_before_another_token_is_recovered_then_that_token_is_reported(
    #[case] source: &str,
    #[case] recovered: bool,
) {
    let (doc, errors) = Document::parse_tolerant(source, SyntaxOptions::JSON);
    assert_eq!(errors.len(), 2);
    assert!(errors[0].to_string().contains("digit"));
    assert_eq!(doc.is_ok(), recovered);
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
#[case::missing_colon(r#"{"a" 1}"#, SyntaxOptions::JSON, 1, true)]
#[case::unclosed_object(r#"{"a":1"#, SyntaxOptions::JSON, 1, true)]
#[case::unclosed_array("[1,2", SyntaxOptions::JSON, 1, true)]
#[case::nested_unclosed_arrays("[[1", SyntaxOptions::JSON, 2, true)]
#[case::nested_unclosed_containers(r#"{"a":[1"#, SyntaxOptions::JSON, 2, true)]
#[case::extra_closer("[1]]", SyntaxOptions::JSON, 1, true)]
#[case::several_extra_closers("{}}]", SyntaxOptions::JSON, 2, true)]
#[case::structure_with_comma_mistakes(r#"{"a" 1 "b":[1,,2"#, SyntaxOptions::JSON, 5, true)]
#[case::end_of_input_needs_a_value(r#"{"a":"#, SyntaxOptions::JSON, 1, false)]
#[case::end_of_input_needs_a_colon(r#"{"a""#, SyntaxOptions::JSON, 1, false)]
#[case::end_of_input_after_comma("[1,", SyntaxOptions::JSON, 1, true)]
#[case::jsonc_closes_after_trailing_comma("[1,", SyntaxOptions::JSONC, 1, true)]
#[case::other_token_after_end_stops("{}}1", SyntaxOptions::JSON, 2, false)]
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

fn span_of(node: Node<'_>) -> std::ops::Range<usize> {
    let span = node.span();
    span.start..span.end
}

#[rstest]
#[case::unclosed_array("[1,2", SyntaxOptions::JSON, 0..4)]
#[case::only_the_open_bracket("[", SyntaxOptions::JSON, 0..1)]
#[case::trailing_whitespace("[1   ", SyntaxOptions::JSON, 0..5)]
#[case::trailing_comment("[1 // c", SyntaxOptions::JSONC, 0..7)]
#[case::object_trailing_comment(r#"{"a":1 // c"#, SyntaxOptions::JSONC, 0..11)]
#[case::after_extra_comma("[1,,  ", SyntaxOptions::JSONC, 0..6)]
#[case::multibyte_value(r#"["é""#, SyntaxOptions::JSON, 0..5)]
#[case::multibyte_key(r#"{"é":"ü"  "#, SyntaxOptions::JSON, 0..12)]
#[case::closed_array("[1,2]", SyntaxOptions::JSON, 0..5)]
fn recovered_container_ends_at_end_of_input(
    #[case] source: &str,
    #[case] options: SyntaxOptions,
    #[case] span: std::ops::Range<usize>,
) {
    let (doc, _) = Document::parse_tolerant(source, options);
    assert_eq!(span_of(doc.expect("recovered").root()), span);
}

#[test]
fn nested_unclosed_containers_end_together() {
    let (doc, _) = Document::parse_tolerant(r#"{"a":[1"#, SyntaxOptions::JSON);
    let doc = doc.expect("recovered");
    assert_eq!(span_of(doc.root()), 0..7);
    let inner = doc.root().as_object().and_then(|object| object.get("a"));
    assert_eq!(inner.map(span_of), Some(5..7));
}

#[rstest]
#[case::separators_and_extra_closer(r#"[{"a" 1 "b":2,, "c":[1 2,]} 3,]]"#)]
#[case::missing_closes(r#"{"a" 1 "b":[1 2,{"c" null"#)]
#[case::leading_comma(r#"{,"a":[,1,2]}"#)]
fn applying_every_first_safe_patch_yields_valid_json(#[case] source: &str) {
    let errors = jjpwrgem_parse::validate_str_tolerant(source, SyntaxOptions::JSON);
    assert_ne!(errors, []);
    let mut patches: Vec<_> = errors
        .iter()
        .map(|error| {
            Vec::<Patch<'_>>::from(error)
                .into_iter()
                .find(|patch| patch.applicability == Applicability::Safe)
                .expect("every recovered error has a safe patch")
        })
        .collect();
    patches.sort_by_key(|patch| std::cmp::Reverse(patch.span.start));
    let mut fixed = source.to_string();
    for patch in &patches {
        fixed.replace_range(patch.span.start..patch.span.end, &patch.replacement);
    }
    assert_eq!(
        jjpwrgem_parse::validate_str_tolerant(&fixed, SyntaxOptions::JSON),
        []
    );
    assert!(
        Document::parse(&fixed, SyntaxOptions::JSON).is_ok(),
        "{fixed}"
    );
}

#[rstest]
#[case("[[1]", &[false, true, true])]
#[case("[[1", &[false, false, true])]
#[case(r#"{"a":[1],"b":{"c":2"#, &[false, true, true, false, true])]
#[case("[1,", &[false, true])]
#[case("[[1]]", &[true, true, true])]
#[case(r#"{"a":[1]}"#, &[true, true, true])]
fn is_closed(#[case] source: &str, #[case] expected: &[bool]) {
    let (document, _) = Document::parse_tolerant(source, SyntaxOptions::JSON);
    let document = document.unwrap();
    let closed: Vec<bool> = document
        .root()
        .traverse()
        .map(|node| document.is_closed(node))
        .collect();
    assert_eq!(closed, expected);
}

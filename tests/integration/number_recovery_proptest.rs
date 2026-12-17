use jjpwrgem_parse::{Kind, Node, SyntaxOptions, ast::Document, format::uglify_document_into};
use proptest::prelude::*;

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

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn parsing_arbitrary_input_never_panics(input in ".{0,120}") {
        drop(Document::parse(&input, SyntaxOptions::JSON));
        drop(jjpwrgem_parse::validate_str(&input, SyntaxOptions::JSON));
    }

    #[test]
    fn formatting_a_parsed_document_roundtrips(input in ".{0,120}") {
        let parsed = Document::parse(&input, SyntaxOptions::JSON);
        let Some(doc) = parsed.document() else {
            return Ok(());
        };

        let mut out = String::new();
        uglify_document_into(&mut out, doc);

        let reparsed = Document::parse(&out, SyntaxOptions::JSON);
        let Some(reparsed_doc) = reparsed.document() else {
            return Err(TestCaseError::fail(format!(
                "formatted output failed to parse: {input:?} -> {out:?}"
            )));
        };

        prop_assert_eq!(shape(doc.root()), shape(reparsed_doc.root()));
    }
}

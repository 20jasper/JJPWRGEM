use core::range::Range;
use std::{
    borrow::Cow,
    collections::{HashMap, hash_map::Entry},
};

use crate::{
    Error, ErrorKind, Kind, Node, Object, Result, SyntaxOptions,
    ast::{Document, visitor::AstVisitor},
    error::{ErrorSink, raw},
    settings::{choice, choice_enum, settings},
    tokens::{
        TokenStream,
        string::{decode_str, format_decoded_str},
    },
    traverse::{Close, Visitor, parse_tokens},
};

choice_enum! {
    #[cfg_attr(feature = "serde", derive(::serde::Deserialize), serde(rename_all = "lowercase"))]
    pub enum DuplicateKeys default Error {
        /// Report duplicate object keys as errors
        Error = "error",
        /// Allow duplicate object keys
        Allow = "allow",
    }
}

settings! {
    #[cfg_attr(feature = "serde", derive(::serde::Deserialize), serde(rename_all = "camelCase", default))]
    struct CheckSettings, table CHECK_SETTINGS, id CheckSetting {
        /// How to handle duplicate keys in objects
        DuplicateKeys duplicate_keys: DuplicateKeys = choice(),
    }
}

#[derive(Debug)]
pub struct NoopVisitor;

impl<'a> Visitor<'a> for NoopVisitor {
    type Output = ();

    #[inline]
    fn finish(self) {}
    #[inline]
    fn on_object_open(&mut self, _range: Range<usize>) {}
    #[inline]
    fn on_object_key(&mut self, _range: Range<usize>, _key: &'a str) {}
    #[inline]
    fn on_object_close(&mut self, _close: Close) {}
    #[inline]
    fn on_array_open(&mut self, _range: Range<usize>) {}
    #[inline]
    fn on_array_close(&mut self, _close: Close) {}
    #[inline]
    fn on_null(&mut self, _range: Range<usize>) {}
    #[inline]
    fn on_string(&mut self, _range: Range<usize>, _value: &'a str) {}
    #[inline]
    fn on_mantissa(&mut self, _range: Range<usize>, _mantissa: &'a str) {}
    #[inline]
    fn on_exponent(&mut self, _range: Range<usize>, _exponent: &'a str) {}
    #[inline]
    fn on_boolean(&mut self, _range: Range<usize>, _value: bool) {}
    #[inline]
    fn on_object_key_val_delim(&mut self) {}
    #[inline]
    fn on_item_delim(&mut self) {}
}

fn check_object_keys<'a>(
    object: Object<'a>,
    seen: &mut HashMap<Cow<'a, [u8]>, Range<usize>>,
    sink: &mut ErrorSink<'_>,
) -> bool {
    let mut members = object.iter();
    match members.len() {
        0 | 1 => false,
        2 => {
            let (Some((first_key, _)), Some((second_key, _))) = (members.next(), members.next())
            else {
                return false;
            };
            let first_decoded = decode_str(first_key.raw());
            let second_decoded = decode_str(second_key.raw());
            if first_decoded == second_decoded {
                sink.push(raw::Error::new(
                    ErrorKind::DuplicateKey {
                        key: format_decoded_str(&first_decoded),
                        first: first_key.span(),
                    },
                    second_key.span(),
                ));
                true
            } else {
                false
            }
        }
        _ => {
            seen.clear();
            let mut found = false;
            for (key, _) in members {
                let decoded = decode_str(key.raw());
                match seen.entry(decoded) {
                    Entry::Vacant(entry) => {
                        entry.insert(key.span());
                    }
                    Entry::Occupied(entry) => {
                        let first = *entry.get();
                        let display = format_decoded_str(entry.key());
                        sink.push(raw::Error::new(
                            ErrorKind::DuplicateKey {
                                key: display,
                                first,
                            },
                            key.span(),
                        ));
                        found = true;
                    }
                }
            }
            found
        }
    }
}

pub(crate) fn collect_duplicate_keys(root: Node<'_>, sink: &mut ErrorSink<'_>) -> bool {
    let mut seen = HashMap::new();
    let mut found = false;
    for node in root.traverse() {
        if let Kind::Object(object) = node.kind()
            && check_object_keys(object, &mut seen, sink)
        {
            found = true;
        }
    }
    found
}

/// Checks a parsed document for duplicate object keys, returning diagnostics in source order.
pub fn duplicate_keys<S: AsRef<str>>(doc: &Document<S>) -> Vec<Error> {
    let mut sink = ErrorSink::new(doc.source());
    if collect_duplicate_keys(doc.root(), &mut sink) {
        sink.sort_by_start();
    }
    sink.into()
}

/// Validates JSON syntax without allocating an AST or running semantic checks.
pub fn validate_str(json: &str, options: SyntaxOptions) -> Result<()> {
    let mut sink = ErrorSink::new(json);
    let mut tokens = TokenStream::new(json, options, &mut sink);
    let _ = parse_tokens(&mut tokens, options, json, NoopVisitor);
    sink.into()
}

/// Validates JSON syntax and runs configured lint checks such as duplicate key detection.
pub fn check_str(json: &str, options: SyntaxOptions, settings: &CheckSettings) -> Result<()> {
    if settings.duplicate_keys == DuplicateKeys::Allow {
        return validate_str(json, options);
    }
    let mut sink = ErrorSink::new(json);
    let parsed = {
        let mut tokens = TokenStream::new(json, options, &mut sink);
        parse_tokens(&mut tokens, options, json, AstVisitor::default())
    };
    if let Some((root, _)) = parsed
        && collect_duplicate_keys(Node::new(json, &root), &mut sink)
    {
        sink.sort_by_start();
    }
    sink.into()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::diagnostics::{Context, Patch};

    #[rstest]
    #[case::empty("{}")]
    #[case::single_key(r#"{"a": 1}"#)]
    #[case::distinct_keys(r#"{"a": 1, "b": 2, "c": 3}"#)]
    #[case::case_sensitive(r#"{"a": 1, "A": 2}"#)]
    #[case::same_key_in_nested_object(r#"{"a": {"a": 1}}"#)]
    #[case::same_key_in_sibling_objects(r#"[{"a": 1}, {"a": 2}]"#)]
    #[case::escaped_backslash_not_unicode(r#"{"\\u0061": 1, "a": 2}"#)]
    #[case::distinct_lone_surrogates(r#"{"\uD800": 1, "\uD801": 2}"#)]
    #[case::lone_surrogate_and_replacement(r#"{"\uD800": 1, "\uFFFD": 2}"#)]
    fn accepts_objects_without_duplicate_keys(#[case] json: &str) {
        assert_eq!(
            check_str(json, SyntaxOptions::JSON, &CheckSettings::default()),
            Ok(())
        );
    }

    #[rstest]
    #[case::plain(r#"{"a": 1, "a": 2}"#, r#""a""#, 1..4, 9..12)]
    #[case::unicode_second(r#"{"a": 1, "\u0061": 2}"#, r#""a""#, 1..4, 9..17)]
    #[case::unicode_first(r#"{"\u0061": 1, "a": 2}"#, r#""a""#, 1..9, 14..17)]
    #[case::unicode_both_cases(r#"{"\u00e9": 1, "\u00E9": 2}"#, r#""é""#, 1..9, 14..22)]
    #[case::solidus_escape(r#"{"a/b": 1, "a\/b": 2}"#, r#""a/b""#, 1..6, 11..17)]
    #[case::newline_escape(r#"{"a\nb": 1, "a\u000ab": 2}"#, r#""a\nb""#, 1..7, 12..22)]
    #[case::surrogate_pair(r#"{"😀": 1, "\uD83D\uDE00": 2}"#, r#""😀""#, 1..7, 12..26)]
    #[case::lone_surrogate(r#"{"\uD800": 1, "\ud800": 2}"#, r#""\uD800""#, 1..9, 14..22)]
    #[case::empty_key(r#"{"": 1, "": 2}"#, r#""""#, 1..3, 8..10)]
    #[case::three_keys_with_duplicate(r#"{"x": 0, "a": 1, "a": 2}"#, r#""a""#, 9..12, 17..20)]
    fn reports_duplicate_key_with_first_and_duplicate_spans(
        #[case] json: &str,
        #[case] expected_key: &str,
        #[case] expected_first: Range<usize>,
        #[case] expected_dup: Range<usize>,
    ) {
        let errors = check_str(json, SyntaxOptions::JSON, &CheckSettings::default()).unwrap_err();
        assert_eq!(errors.len(), 1);
        let err = &errors[0];
        assert_eq!(*err.range(), expected_dup);
        assert_eq!(err.message(), format!("duplicate key `{expected_key}`"));
        assert_eq!(Vec::<Patch<'_>>::from(err), Vec::new());

        let contexts = Vec::<Context<'_>>::from(err);
        assert_eq!(contexts.len(), 1);
        assert_eq!(contexts[0].message, "first key found here");
        assert_eq!(contexts[0].span, expected_first);
    }

    #[test]
    fn triple_key_reports_each_duplicate_pointing_to_first() {
        let json = r#"{"a": 1, "a": 2, "a": 3}"#;
        let errors = check_str(json, SyntaxOptions::JSON, &CheckSettings::default()).unwrap_err();
        assert_eq!(errors.len(), 2);
        assert_eq!(*errors[0].range(), 9..12);
        assert_eq!(*errors[1].range(), 17..20);
        for err in &errors {
            let contexts = Vec::<Context<'_>>::from(err);
            assert_eq!(contexts[0].span, 1..4);
        }
    }

    #[test]
    fn nested_and_outer_duplicates_are_in_source_order() {
        let json = r#"{"outer": {"inner": 1, "inner": 2}, "outer": 3}"#;
        let errors = check_str(json, SyntaxOptions::JSON, &CheckSettings::default()).unwrap_err();
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0].message(), r#"duplicate key `"inner"`"#);
        assert_eq!(errors[1].message(), r#"duplicate key `"outer"`"#);
        let starts: Vec<usize> = errors.iter().map(|e| e.range().start).collect();
        assert!(starts.is_sorted());
    }

    #[test]
    fn recovered_syntax_error_and_duplicate_key_are_both_reported_in_source_order() {
        let json = r#"{"a": 1 "a": 2}"#;
        let errors = check_str(json, SyntaxOptions::JSON, &CheckSettings::default()).unwrap_err();
        assert_eq!(errors.len(), 2);
        let starts: Vec<usize> = errors.iter().map(|e| e.range().start).collect();
        assert!(starts.is_sorted());
        assert!(
            errors
                .iter()
                .any(|e| e.message() == r#"duplicate key `"a"`"#)
        );
    }

    #[test]
    fn allow_setting_skips_duplicate_key_errors() {
        let settings = CheckSettings {
            duplicate_keys: DuplicateKeys::Allow,
        };
        assert_eq!(
            check_str(r#"{"a": 1, "a": 2}"#, SyntaxOptions::JSON, &settings),
            Ok(())
        );
        assert!(check_str(r#"{"a": }"#, SyntaxOptions::JSON, &settings).is_err());
    }

    #[test]
    fn duplicate_keys_works_with_jsonc_options() {
        let jsonc = "{\n  // comment\n  \"a\": 1,\n  \"a\": 2,\n}";
        let errors = check_str(jsonc, SyntaxOptions::JSONC, &CheckSettings::default()).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].message(), r#"duplicate key `"a"`"#);
    }

    #[test]
    fn document_duplicate_keys_helper_matches_check_str() {
        let json = r#"{"a": 1, "\u0061": 2}"#;
        let doc = Document::parse(json, SyntaxOptions::JSON)
            .into_result()
            .unwrap();
        let errors = duplicate_keys(&doc);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].message(), r#"duplicate key `"a"`"#);
    }
}

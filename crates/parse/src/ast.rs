use core::range::Range;

use visitor::AstVisitor;

use crate::{
    Error, Node, Result, SyntaxOptions, error::raw, tokens::TokenStream, traverse::parse_tokens,
};

pub(crate) const QUOTE_LEN: usize = 1;

pub(crate) fn quoted(range: Range<usize>) -> Range<usize> {
    range.start - QUOTE_LEN..range.end + QUOTE_LEN
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ObjectEntries(pub(crate) Vec<(Range<usize>, Value)>);

impl ObjectEntries {
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub(crate) enum Value {
    Null(Range<usize>),
    /// excludes surrounding quotes
    String(Range<usize>),
    Number {
        mantissa: Range<usize>,
        exponent: Option<Range<usize>>,
    },
    Object(Range<usize>, ObjectEntries),
    Array(Range<usize>, Vec<Value>),
    Boolean(Range<usize>, bool),
}

impl Value {
    pub(crate) fn range(&self) -> Range<usize> {
        match self {
            Value::Null(r)
            | Value::String(r)
            | Value::Boolean(r, _)
            | Value::Object(r, _)
            | Value::Array(r, _) => *r,
            Value::Number { mantissa, exponent } => {
                mantissa.start..exponent.map_or(mantissa.end, |e| e.end)
            }
        }
    }

    pub(crate) fn span(&self) -> Range<usize> {
        let range = self.range();
        match self {
            Value::String(_) => quoted(range),
            _ => range,
        }
    }

    pub(crate) fn member_span(&self, name: Option<Range<usize>>) -> Range<usize> {
        let span = self.span();
        match name {
            Some(name) => quoted(name).start..span.end,
            None => span,
        }
    }

    pub(crate) fn child_at(&self, offset: usize) -> Option<(Option<Range<usize>>, &Value)> {
        self.children().find(|(name, child)| {
            let member = child.member_span(*name);
            member.start <= offset && offset <= member.end
        })
    }

    pub(crate) fn path_at(
        &self,
        offset: usize,
    ) -> impl Iterator<Item = (Option<Range<usize>>, &Value)> {
        core::iter::successors(self.child_at(offset), move |(_, child)| {
            child.child_at(offset)
        })
    }

    /// outputs layer of direct children
    pub(crate) fn children(
        &self,
    ) -> impl DoubleEndedIterator<Item = (Option<Range<usize>>, &Value)> {
        let (entries, items) = match self {
            Value::Object(_, entries) => (Some(entries.0.iter()), None),
            Value::Array(_, items) => (None, Some(items.iter())),
            _ => (None, None),
        };
        entries
            .into_iter()
            .flatten()
            .map(|(name, value)| (Some(*name), value))
            .chain(items.into_iter().flatten().map(|value| (None, value)))
    }

    /// preorder walk over the value, outputting a flat stream of Values
    pub(crate) fn traverse(&self) -> impl Iterator<Item = &Value> {
        let mut stack = vec![self];
        core::iter::from_fn(move || {
            let value = stack.pop()?;
            stack.extend(value.children().rev().map(|(_, child)| child));
            Some(value)
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document<S> {
    pub(crate) source: S,
    pub(crate) root: Value,
    // when more facts get added, consider allowing custom visitors to avoid threading state
    unclosed: Vec<usize>,
}

/// the outcome of [`Document::parse`].
#[derive(Debug)]
pub enum Parsed<S> {
    /// the source parsed with no errors.
    Valid(Document<S>),
    /// a document was built after recovering from `errors`, which is never empty.
    Recovered {
        document: Document<S>,
        errors: Vec<Error>,
    },
    /// a fatal error stopped parsing, after the recovered `errors` and with the untouched `source`.
    Failed {
        source: S,
        errors: Vec<Error>,
        fatal: Error,
    },
}

impl<S: AsRef<str>> Parsed<S> {
    /// the source text, however the parse ended.
    pub fn into_source(self) -> S {
        match self {
            Self::Valid(document) | Self::Recovered { document, .. } => document.into_source(),
            Self::Failed { source, .. } => source,
        }
    }
}

impl<S> Parsed<S> {
    /// the document when there are no errors, otherwise the first error.
    pub fn into_result(self) -> Result<Document<S>> {
        match self {
            Self::Valid(document) => Ok(document),
            Self::Recovered { document, errors } => match errors.into_iter().next() {
                Some(first) => Err(first),
                None => Ok(document),
            },
            Self::Failed { errors, fatal, .. } => Err(errors.into_iter().next().unwrap_or(fatal)),
        }
    }

    /// the document, when one could be built.
    pub fn document(&self) -> Option<&Document<S>> {
        match self {
            Self::Valid(document) | Self::Recovered { document, .. } => Some(document),
            Self::Failed { .. } => None,
        }
    }

    /// every error in source order.
    pub fn errors(&self) -> impl Iterator<Item = &Error> {
        let (errors, fatal) = match self {
            Self::Valid(_) => (&[][..], None),
            Self::Recovered { errors, .. } => (errors.as_slice(), None),
            Self::Failed { errors, fatal, .. } => (errors.as_slice(), Some(fatal)),
        };
        errors.iter().chain(fatal)
    }
}

impl<S: AsRef<str>> Document<S> {
    /// parses `source`, recovering past errors to report all of them.
    pub fn parse(source: S, options: SyntaxOptions) -> Parsed<S> {
        let text = source.as_ref();
        let (result, errors) = parse_at_with(text, 0..text.len(), options);
        match result {
            Ok(Document { root, unclosed, .. }) => {
                let errors = raw::attach_shared_source(errors, text);
                let document = Self {
                    source,
                    root,
                    unclosed,
                };
                if errors.is_empty() {
                    Parsed::Valid(document)
                } else {
                    Parsed::Recovered { document, errors }
                }
            }
            Err(fatal) => {
                let (errors, fatal) = raw::attach_shared_source_with_fatal(errors, fatal, text);
                Parsed::Failed {
                    source,
                    errors,
                    fatal,
                }
            }
        }
    }

    pub fn is_closed(&self, node: Node<'_>) -> bool {
        self.unclosed.binary_search(&node.span().start).is_err()
    }

    #[inline]
    pub(crate) fn root_value(&self) -> &Value {
        &self.root
    }

    #[inline]
    pub fn into_source(self) -> S {
        self.source
    }

    #[inline]
    pub fn source(&self) -> &str {
        self.source.as_ref()
    }

    #[inline]
    pub fn slice(&self, range: Range<usize>) -> &str {
        &self.source.as_ref()[range]
    }
}

pub(crate) fn parse_at(
    full_source: &str,
    range: Range<usize>,
    options: SyntaxOptions,
) -> raw::Result<Document<&str>> {
    let (result, errors) = parse_at_with(full_source, range, options);
    match errors.into_iter().next() {
        Some(first) => Err(first),
        None => result,
    }
}

fn parse_at_with(
    full_source: &str,
    range: Range<usize>,
    options: SyntaxOptions,
) -> (raw::Result<Document<&str>>, Vec<raw::Error>) {
    let mut ast = AstVisitor::new();
    let mut tokens = TokenStream::new_at_range(full_source, range, options);
    let result = parse_tokens(&mut tokens, options, full_source, true, &mut ast).map(|_| {
        let (root, unclosed) = ast
            .finish()
            .expect("visitor should error if empty or unfinished");
        Document {
            source: full_source,
            root,
            unclosed,
        }
    });
    (result, tokens.take_errors())
}

mod visitor {
    use core::range::Range;

    use crate::{
        ast::{ObjectEntries, Value},
        traverse::{Close, Visitor},
    };

    #[derive(Debug, Default)]
    pub struct AstVisitor {
        stack: Vec<AstFrame>,
        items: Vec<Value>,
        entries: Vec<(Range<usize>, Value)>,
        result: Option<Value>,
        unclosed: Vec<usize>,
    }

    #[derive(Debug)]
    enum AstFrame {
        Object {
            open_start: usize,
            first_child: usize,
            current_key: Option<Range<usize>>,
        },
        Array {
            open_start: usize,
            first_child: usize,
        },
    }

    fn take_tail<T>(scratch: &mut Vec<T>, start: usize) -> Vec<T> {
        // split_off(0) would hand over the whole scratch buffer, capacity and all
        if start == 0 {
            let mut all = Vec::with_capacity(scratch.len());
            all.append(scratch);
            all
        } else {
            scratch.split_off(start)
        }
    }

    impl AstVisitor {
        pub fn new() -> Self {
            Self::default()
        }

        fn last_emitted_mut(&mut self) -> &mut Value {
            match self.stack.last() {
                None => self.result.as_mut().expect("must have emitted a value"),
                Some(AstFrame::Array { .. }) => self.items.last_mut().expect("must have item"),
                Some(AstFrame::Object { .. }) => {
                    &mut self.entries.last_mut().expect("must have entry").1
                }
            }
        }

        fn emit_value(&mut self, value: Value) {
            match self.stack.last_mut() {
                None => {
                    self.result = Some(value);
                }
                Some(AstFrame::Array { .. }) => self.items.push(value),
                Some(AstFrame::Object { current_key, .. }) => {
                    let k = current_key
                        .take()
                        .expect("the traverser should not emit a value before the key");
                    self.entries.push((k, value));
                }
            }
        }

        #[inline]
        fn close_span(&mut self, open_start: usize, close: Close) -> Range<usize> {
            match close {
                Close::Bracket(range) => open_start..range.end,
                Close::Missing { at } => {
                    self.unclosed.push(open_start);
                    open_start..at
                }
            }
        }

        pub fn finish(mut self) -> Option<(Value, Vec<usize>)> {
            self.unclosed.sort_unstable();
            Some((self.result?, self.unclosed))
        }
    }

    impl<'a> Visitor<'a> for AstVisitor {
        #[inline]
        fn on_object_open(&mut self, range: Range<usize>) {
            self.stack.push(AstFrame::Object {
                open_start: range.start,
                first_child: self.entries.len(),
                current_key: None,
            });
        }

        #[inline]
        fn on_object_key(&mut self, range: Range<usize>, _key: &'a str) {
            if let Some(AstFrame::Object { current_key, .. }) = self.stack.last_mut() {
                *current_key = Some(range);
            } else {
                unreachable!("must be in object for object key")
            }
        }

        #[inline]
        fn on_object_close(&mut self, close: Close) {
            let frame = self
                .stack
                .pop()
                .expect("traverser will not emit unbalanced brackets");
            if let AstFrame::Object {
                open_start,
                first_child,
                ..
            } = frame
            {
                let span = self.close_span(open_start, close);
                let entries = ObjectEntries(take_tail(&mut self.entries, first_child));
                self.emit_value(Value::Object(span, entries));
            } else {
                unreachable!("must be an object to close object")
            }
        }

        #[inline]
        fn on_array_open(&mut self, range: Range<usize>) {
            self.stack.push(AstFrame::Array {
                open_start: range.start,
                first_child: self.items.len(),
            });
        }

        #[inline]
        fn on_array_close(&mut self, close: Close) {
            let frame = self
                .stack
                .pop()
                .expect("traverser will not emit unbalanced brackets");
            if let AstFrame::Array {
                open_start,
                first_child,
            } = frame
            {
                let span = self.close_span(open_start, close);
                let items = take_tail(&mut self.items, first_child);
                self.emit_value(Value::Array(span, items));
            } else {
                unreachable!("must be an array to close array")
            }
        }

        #[inline]
        fn on_null(&mut self, range: Range<usize>) {
            self.emit_value(Value::Null(range));
        }

        #[inline]
        fn on_string(&mut self, range: Range<usize>, _s: &'a str) {
            self.emit_value(Value::String(range));
        }

        #[inline]
        fn on_mantissa(&mut self, range: Range<usize>, _mantissa: &'a str) {
            self.emit_value(Value::Number {
                mantissa: range,
                exponent: None,
            });
        }

        #[inline]
        fn on_exponent(&mut self, range: Range<usize>, _exponent: &'a str) {
            let Value::Number { exponent, .. } = self.last_emitted_mut() else {
                unreachable!("exponent must follow mantissa")
            };
            *exponent = Some(range);
        }

        #[inline]
        fn on_boolean(&mut self, range: Range<usize>, b: bool) {
            self.emit_value(Value::Boolean(range, b));
        }

        #[inline]
        fn on_object_key_val_delim(&mut self) {}
        #[inline]
        fn on_item_delim(&mut self) {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate_str;

    // jsonc[verify trailing-commas]
    #[rstest::rstest]
    #[case("[1,]", true)]
    #[case("[[1,],]", true)]
    #[case(r#"{"a": 1,}"#, true)]
    #[case("[,]", false)]
    #[case("[1,,]", false)]
    #[case("[1,,2]", false)]
    #[case("{,}", false)]
    #[case(r#"{"a": 1,,}"#, false)]
    #[case(r#"{"a",}"#, false)]
    fn trailing_commas_are_accepted_only_when_allowed(#[case] json: &str, #[case] allowed: bool) {
        let options = SyntaxOptions {
            trailing_commas: true,
            ..SyntaxOptions::JSON
        };
        assert_eq!(validate_str(json, options).is_empty(), allowed);
        assert_ne!(validate_str(json, SyntaxOptions::JSON), []);
    }

    fn range_of(source: &str, needle: &str) -> Range<usize> {
        let start = source.find(needle).expect("needle in source");
        start..start + needle.len()
    }

    fn make_obj(entries: Vec<(&str, Value)>, source: &str) -> Value {
        let entries = entries
            .into_iter()
            .map(|(k, v)| (range_of(source, k), v))
            .collect::<Vec<_>>();
        Value::Object(0..source.len(), ObjectEntries(entries))
    }

    #[test]
    fn empty_object() {
        let doc = Document::parse("{}", SyntaxOptions::JSON)
            .into_result()
            .unwrap();
        assert_eq!(
            doc.root_value(),
            &Value::Object(0..2, ObjectEntries::default())
        );
    }

    #[test]
    fn one_key_value_pair() {
        let json = r#"{"hi":"bye"}"#;
        let doc = Document::parse(json, SyntaxOptions::JSON)
            .into_result()
            .unwrap();
        assert_eq!(
            doc.root_value(),
            &make_obj(vec![("hi", Value::String(range_of(json, "bye")))], json)
        );
    }

    #[test]
    fn traverse_is_preorder() {
        let doc = Document::parse(r#"{"a": [1, {"b": 2}], "c": 3}"#, SyntaxOptions::JSON)
            .into_result()
            .unwrap();
        let slices = doc
            .root()
            .traverse()
            .map(|value| doc.slice(value.span()))
            .collect::<Vec<_>>();
        assert_eq!(
            slices,
            [
                r#"{"a": [1, {"b": 2}], "c": 3}"#,
                r#"[1, {"b": 2}]"#,
                "1",
                r#"{"b": 2}"#,
                "2",
                "3"
            ]
        );
    }

    #[test]
    fn path_at_follows_the_offset_down_to_the_innermost_value() {
        let source = r#"{"a": [10, {"bb": 2}]}"#;
        let doc = Document::parse(source, SyntaxOptions::JSON)
            .into_result()
            .unwrap();
        let path = |needle: &str, shift: usize| {
            doc.root_value()
                .path_at(source.find(needle).unwrap() + shift)
                .map(|(_, value)| doc.slice(value.span()))
                .collect::<Vec<_>>()
        };
        let array = r#"[10, {"bb": 2}]"#;
        let object = r#"{"bb": 2}"#;

        assert_eq!(path("2", 0), [array, object, "2"]);
        assert_eq!(path("bb", 1), [array, object, "2"]);
        assert_eq!(path("\"a", 1), [array]);
        assert_eq!(path(", {", 1), [array]);
    }

    #[rstest_reuse::template]
    #[rstest::rstest]
    #[case("null", |s: &str| Value::Null(range_of(s, "null")))]
    #[case("true", |s: &str| Value::Boolean(range_of(s, "true"), true))]
    #[case("false", |s: &str| Value::Boolean(range_of(s, "false"), false))]
    #[case("\"burger\"", |s: &str| Value::String(range_of(s, "burger")))]
    fn primitive_template(#[case] primitive: &str, #[case] expected: fn(&str) -> Value) {}

    #[rstest_reuse::apply(primitive_template)]
    fn primitive_object_value(#[case] primitive: &str, #[case] expected: fn(&str) -> Value) {
        let json = format!(
            r#"{{
                "rust": {primitive}
            }}"#
        );
        let doc = Document::parse(&json, SyntaxOptions::JSON)
            .into_result()
            .unwrap();
        let want = make_obj(vec![("rust", expected(&json))], &json);
        assert_eq!(doc.root_value(), &want);
    }

    #[rstest_reuse::apply(primitive_template)]
    fn primitives(#[case] json: &str, #[case] expected: fn(&str) -> Value) {
        let doc = Document::parse(json, SyntaxOptions::JSON)
            .into_result()
            .unwrap();
        assert_eq!(doc.root_value(), &expected(json));
    }
}

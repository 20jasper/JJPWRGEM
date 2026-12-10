use crate::{
    Node, Result, SyntaxOptions,
    ast::{Value, visitor::AstVisitor},
    check::{CheckSettings, DuplicateKeys, NoopVisitor, collect_duplicate_keys},
    error::ErrorSink,
    format::{LineEnding, uglify::UglifyEmitVisitor},
    tokens::TokenStream,
    traverse::parse_tokens,
};

#[derive(Debug)]
pub struct JsonlinesDocument<S> {
    source: S,
    values: Vec<Value>,
}

impl<S: AsRef<str>> JsonlinesDocument<S> {
    // jsonlines[impl utf8] — `S: AsRef<str>` is always valid UTF-8 in Rust.
    pub fn parse(source: S) -> Result<Self> {
        let values = visit_lines(source.as_ref(), |_, tokens, text| {
            parse_tokens(tokens, SyntaxOptions::JSON, text, AstVisitor::default())
                .map(|(root, _)| root)
        })?;
        Ok(Self { source, values })
    }

    pub fn source(&self) -> &S {
        &self.source
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

pub fn parse(source: &str) -> Result<JsonlinesDocument<&str>> {
    JsonlinesDocument::parse(source)
}

fn visit_lines<'a, T>(
    source: &'a str,
    mut visit_line: impl FnMut(usize, &mut TokenStream<'a, '_>, &'a str) -> Option<T>,
) -> Result<Vec<T>> {
    // jsonlines[impl end-of-file]
    let text = source.strip_suffix('\n').unwrap_or(source);
    let mut values = Vec::new();
    let mut sink = ErrorSink::new(text);
    let mut offset = 0usize;

    // jsonlines[impl newline-delimiter]
    for (i, line) in text.split('\n').enumerate() {
        let range = offset..offset + line.len();
        let mut tokens = TokenStream::new_at_range(text, range, SyntaxOptions::JSON, &mut sink);
        // jsonlines[impl each-line-is-a-valid-json-value]
        values.extend(visit_line(i, &mut tokens, text));
        offset = range.end + 1;
    }

    if sink.is_empty() {
        Ok(values)
    } else {
        Err(sink.into())
    }
}

pub fn format(source: &str, line_ending: LineEnding) -> Result<String> {
    let mut buf = String::with_capacity(source.len());
    visit_lines(source, |i, tokens, text| {
        if i > 0 {
            buf.push_str(line_ending.as_str());
        }
        let visitor = UglifyEmitVisitor { buf: &mut buf };
        parse_tokens(tokens, SyntaxOptions::JSON, text, visitor)
    })?;
    Ok(buf)
}

pub fn validate(source: &str) -> Result<()> {
    visit_lines(source, |_, tokens, text| {
        parse_tokens(tokens, SyntaxOptions::JSON, text, NoopVisitor)
    })?;
    Ok(())
}

pub fn check(source: &str, settings: &CheckSettings) -> Result<()> {
    if settings.duplicate_keys == DuplicateKeys::Allow {
        return validate(source);
    }
    let text = source.strip_suffix('\n').unwrap_or(source);
    let mut sink = ErrorSink::new(text);
    let mut offset = 0usize;
    let mut has_duplicates = false;

    for line in text.split('\n') {
        let range = offset..offset + line.len();
        let parsed = {
            let mut tokens = TokenStream::new_at_range(text, range, SyntaxOptions::JSON, &mut sink);
            parse_tokens(
                &mut tokens,
                SyntaxOptions::JSON,
                text,
                AstVisitor::default(),
            )
        };
        if let Some((root, _)) = parsed
            && collect_duplicate_keys(Node::new(text, &root), &mut sink)
        {
            has_duplicates = true;
        }
        offset = range.end + 1;
    }

    if has_duplicates {
        sink.sort_by_start();
    }
    sink.into()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    // jsonlines[verify newline-delimiter]
    #[rstest]
    #[case(r#"{"a":1}"#, 1)]
    #[case("{\"a\":1}\n{\"b\":2}", 2)]
    fn lines_split_on_newline(#[case] input: &str, #[case] count: usize) {
        assert_eq!(parse(input).unwrap().len(), count);
    }

    // jsonlines[verify end-of-file]
    #[rstest]
    #[case("{\"a\":1}\n", 1)]
    #[case("{\"a\":1}\n{\"b\":2}\n", 2)]
    fn trailing_newline_is_allowed(#[case] input: &str, #[case] count: usize) {
        assert_eq!(parse(input).unwrap().len(), count);
    }

    // jsonlines[verify each-line-is-a-valid-json-value]
    #[rstest]
    #[case("\n{\"a\":1}", 1)]
    #[case("{\"a\":1}\n\n{\"b\":2}", 2)]
    #[case("{\"a\":1}\n{bad}", 2)]
    fn invalid_lines_fail(#[case] input: &str, #[case] expected_line: usize) {
        let errors = parse(input).unwrap_err();
        let lines = error_lines(input, &errors);
        assert_eq!(lines.first(), Some(&expected_line));
        assert!(lines.is_sorted());
    }

    fn error_lines(input: &str, errors: &[crate::Error]) -> Vec<usize> {
        errors
            .iter()
            .map(|e| input[..e.range().start].matches('\n').count() + 1)
            .collect()
    }

    #[test]
    fn errors_across_lines_are_in_source_order() {
        let input = "[1 2]\n{bad}";
        let errors = parse(input).unwrap_err();
        let starts: Vec<usize> = errors.iter().map(|e| e.range().start).collect();
        assert!(starts.is_sorted());
        let lines = error_lines(input, &errors);
        assert_eq!((lines.first(), lines.last()), (Some(&1), Some(&2)));
    }

    #[test]
    fn format_reports_every_error_with_line_numbers() {
        let input = "{\"a\" 1}\n{\"b\":2}\n[1 2]\n";
        let errors = format(input, LineEnding::Lf).unwrap_err();
        assert_eq!(error_lines(input, &errors), [1, 3]);
    }

    #[test]
    fn check_reports_duplicate_keys_within_lines_but_not_across_lines() {
        assert_eq!(
            check("{\"a\":1}\n{\"a\":2}\n", &CheckSettings::default()),
            Ok(())
        );
        let input = "{\"a\":1,\"a\":2}\n{\"b\":1,\"\\u0062\":2}\n";
        let errors = check(input, &CheckSettings::default()).unwrap_err();
        assert_eq!(error_lines(input, &errors), [1, 2]);
        assert_eq!(errors[0].message(), r#"duplicate key `"a"`"#);
        assert_eq!(errors[1].message(), r#"duplicate key `"b"`"#);

        let allow = CheckSettings {
            duplicate_keys: DuplicateKeys::Allow,
        };
        assert_eq!(check(input, &allow), Ok(()));
    }
}

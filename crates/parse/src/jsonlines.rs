use crate::{
    Result, SyntaxOptions,
    ast::{Value, visitor::AstVisitor},
    check::NoopVisitor,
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
        let values = visit_lines(source.as_ref(), |_, tokens| {
            parse_tokens(tokens, SyntaxOptions::JSON, AstVisitor::default()).map(|(root, _)| root)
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
    mut visit_line: impl FnMut(usize, &mut TokenStream<'a, '_>) -> Option<T>,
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
        values.extend(visit_line(i, &mut tokens));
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
    visit_lines(source, |i, tokens| {
        if i > 0 {
            buf.push_str(line_ending.as_str());
        }
        let visitor = UglifyEmitVisitor { buf: &mut buf };
        parse_tokens(tokens, SyntaxOptions::JSON, visitor)
    })?;
    Ok(buf)
}

pub fn validate(source: &str) -> Result<()> {
    visit_lines(source, |_, tokens| {
        parse_tokens(tokens, SyntaxOptions::JSON, NoopVisitor)
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::diagnostics::Diagnostic;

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

    fn line_range(input: &str, line: usize) -> core::range::Range<usize> {
        let start: usize = input
            .split_inclusive('\n')
            .take(line - 1)
            .map(str::len)
            .sum();
        start..start + input[start..].find('\n').unwrap_or(input.len() - start)
    }

    #[rstest]
    #[case::trailing_content("1 2\n3\n4", 1)]
    #[case::unclosed_key("{\"a\"\n{\"b\":1}\n{\"c\":2}", 1)]
    #[case::missing_value("{\"a\":\n2", 1)]
    #[case::too_deep(format!("1\n{}{}\n2", "[".repeat(129), "]".repeat(129)), 2)]
    fn diagnostics_stay_on_their_line(#[case] input: impl AsRef<str>, #[case] line: usize) {
        let input = input.as_ref();
        let bounds = line_range(input, line);
        let inside = |span: core::range::Range<usize>| {
            assert!(
                bounds.start <= span.start && span.end <= bounds.end,
                "{span:?} is outside {bounds:?}"
            );
        };

        let errors = parse(input).unwrap_err();

        for error in &errors {
            let diagnostic = Diagnostic::from(error);
            inside(*error.range());
            diagnostic.context.iter().for_each(|c| inside(c.span));
            diagnostic.patches.iter().for_each(|p| inside(p.span));
        }
    }

    #[rstest]
    #[case::trailing_content("1 2\n3\n4", "1 \n3\n4")]
    #[case::unclosed_key(
        "{\"a\"\n{\"b\":1}\n{\"c\":2}",
        "{\"a\": \"garlic bread\" }\n{\"b\":1}\n{\"c\":2}"
    )]
    #[case::missing_value("{\"a\":\n2", "{\"a\": \"rust is a must\"\n2")]
    fn patches_only_edit_their_line(#[case] input: &str, #[case] expected: &str) {
        let errors = parse(input).unwrap_err();

        let patched: Vec<String> = errors
            .iter()
            .flat_map(|error| Diagnostic::from(error).patches)
            .map(|patch| {
                let mut patched = input.to_owned();
                patched.replace_range(patch.span.start..patch.span.end, &patch.replacement);
                patched
            })
            .collect();

        assert_eq!(patched, [expected]);
    }
}

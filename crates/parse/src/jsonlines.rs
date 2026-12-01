use crate::{
    Result, SyntaxOptions,
    ast::{Value, parse_at_with},
    check::NoopVisitor,
    error::raw,
    format::{LineEnding, uglify::UglifyEmitVisitor},
    tokens::TokenStream,
    traverse::{Outcome, Visitor, parse_tokens},
};

#[derive(Debug)]
pub struct JsonlinesDocument<S> {
    source: S,
    values: Vec<Value>,
}

impl<S: AsRef<str>> JsonlinesDocument<S> {
    // jsonlines[impl utf8] — `S: AsRef<str>` is always valid UTF-8 in Rust.
    pub fn parse(source: S) -> Result<Self> {
        let text = source.as_ref();
        // jsonlines[impl end-of-file]
        let text = text.strip_suffix('\n').unwrap_or(text);

        let mut values = Vec::new();
        let mut errors = Vec::new();
        let mut offset = 0usize;

        // jsonlines[impl newline-delimiter]
        for line in text.split('\n') {
            let r = offset..offset + line.len();

            // jsonlines[impl each-line-is-a-valid-json-value]
            match parse_at_with(text, r, SyntaxOptions::JSON) {
                Outcome::Complete {
                    value,
                    errors: line_errors,
                } => {
                    errors.extend(line_errors);
                    values.push(value.root);
                }
                Outcome::Stopped {
                    errors: line_errors,
                    fatal,
                } => {
                    errors.extend(line_errors);
                    errors.push(fatal);
                }
            }

            offset = r.end + 1;
        }

        if errors.is_empty() {
            Ok(Self { source, values })
        } else {
            Err(raw::attach_shared_source(errors, text))
        }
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

fn visit_lines<'a, V: Visitor<'a>>(
    source: &'a str,
    visitor: &mut V,
    mut between_lines: impl FnMut(&mut V),
) -> Result<()> {
    let text = source.strip_suffix('\n').unwrap_or(source);
    let mut errors = Vec::new();
    let mut offset = 0usize;

    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            between_lines(visitor);
        }
        let range = offset..offset + line.len();
        let mut tokens = TokenStream::new_at_range(text, range, SyntaxOptions::JSON);
        match parse_tokens(&mut tokens, SyntaxOptions::JSON, text, visitor) {
            Outcome::Complete {
                errors: line_errors,
                ..
            } => errors.extend(line_errors),
            Outcome::Stopped {
                errors: line_errors,
                fatal,
            } => {
                errors.extend(line_errors);
                errors.push(fatal);
            }
        }
        offset = range.end + 1;
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(raw::attach_shared_source(errors, text))
    }
}

pub fn format(source: &str, line_ending: LineEnding) -> Result<String> {
    let mut visitor = UglifyEmitVisitor {
        buf: String::with_capacity(source.len()),
    };
    visit_lines(source, &mut visitor, |visitor| {
        visitor.buf.push_str(line_ending.as_str());
    })?;
    Ok(visitor.buf)
}

pub fn validate(source: &str) -> Result<()> {
    visit_lines(source, &mut NoopVisitor, |_| {})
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
}

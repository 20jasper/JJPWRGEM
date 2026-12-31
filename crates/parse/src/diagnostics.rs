use core::range::Range;
use std::{borrow::Cow, path::Path};

use const_format::concatcp;

use crate::{
    Error, ErrorKind,
    error::raw::{self, CommaKind, Removal, Repair},
    tokens::{
        ErrorToken, JsonByte, Token, TokenOption,
        lexical::{JsonChar, trim_end_whitespace},
    },
};

const REMOVE: &str = "remove the ";
const INSERT_MISSING: &str = "insert the missing ";

pub(crate) const EXPECTED_COMMA_OR_CLOSED_CURLY_MESSAGE: &str = "the preceding key/value pair";
pub(crate) const REMOVE_TRAILING_CONTENT_HELP: &str = concatcp!(REMOVE, "trailing content");
pub(crate) const REMOVE_EXPONENT_HELP: &str = concatcp!(REMOVE, "exponent");
pub(crate) const INSERT_EXPONENT_PLACEHOLDER_DIGIT_HELP: &str = "insert a placeholder digit";
pub(crate) const EXPONENT_PLACEHOLDER_DIGIT: &str = "5";

fn needs_separator(source: &str, start: usize, end: usize) -> bool {
    matches!(
        (
            source[..start].bytes().next_back(),
            source[end..].bytes().next(),
        ),
        (Some(before), Some(after))
            if !JsonByte(before).is_whitespace() && !JsonByte(after).is_whitespace()
    )
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Context<'a> {
    pub message: Cow<'a, str>,
    pub span: Range<usize>,
    pub source: Source<'a>,
}

impl<'a> Context<'a> {
    fn new(message: impl Into<Cow<'a, str>>, span: Range<usize>, source: Source<'a>) -> Self {
        Self {
            message: message.into(),
            span,
            source,
        }
    }
}
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
pub enum Applicability {
    Safe,
    MaybeIncorrect,
    HasPlaceholders,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Patch<'a> {
    pub message: Cow<'a, str>,
    pub span: Range<usize>,
    pub source: Source<'a>,
    pub replacement: Cow<'a, str>,
    pub applicability: Applicability,
}

impl<'a> Patch<'a> {
    pub fn new(
        message: impl Into<Cow<'a, str>>,
        span: Range<usize>,
        source: Source<'a>,
        replacement: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            message: message.into(),
            span,
            source,
            replacement: replacement.into(),
            applicability: Applicability::MaybeIncorrect,
        }
    }

    fn remove(message: impl Into<Cow<'a, str>>, span: Range<usize>, source: Source<'a>) -> Self {
        Self::new(message, span, source, "")
    }

    fn safe(self) -> Self {
        Self {
            applicability: Applicability::Safe,
            ..self
        }
    }

    #[must_use]
    pub fn placeholder(self) -> Self {
        Self {
            applicability: Applicability::HasPlaceholders,
            ..self
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Source<'a> {
    Stdin(&'a str),
    File { source: &'a str, path: &'a Path },
}
#[derive(Debug)]
pub struct Diagnostic<'a> {
    pub message: String,
    pub range: Option<Range<usize>>,
    pub context: Vec<Context<'a>>,
    pub patches: Vec<Patch<'a>>,
    pub source: Source<'a>,
}

fn error_source(error: &Error) -> Source<'_> {
    if &*error.source_name == raw::STDIN {
        Source::Stdin(&error.source_text)
    } else {
        Source::File {
            source: &error.source_text,
            path: Path::new(&*error.source_name),
        }
    }
}

fn exponent_patch_suggestions(exponent_range: Range<usize>, source: Source<'_>) -> Vec<Patch<'_>> {
    vec![
        Patch::new(REMOVE_EXPONENT_HELP, exponent_range, source, ""),
        Patch::new(
            INSERT_EXPONENT_PLACEHOLDER_DIGIT_HELP,
            exponent_range.end..exponent_range.end,
            source,
            EXPONENT_PLACEHOLDER_DIGIT,
        )
        .placeholder(),
    ]
}

fn repair_patch<'a>(repair: Repair, source_text: &str, source: Source<'a>) -> Patch<'a> {
    match repair {
        Repair::InsertArrayComma { at } => {
            Patch::new(concatcp!(INSERT_MISSING, "comma"), at..at, source, ",")
        }
        Repair::InsertObjectComma { at, key } => Patch::new(
            format!("is {} a key? consider adding a comma", &source_text[key]),
            at..at,
            source,
            ",",
        ),
        Repair::Remove { span, what } => Patch::remove(
            match what {
                Removal::Comma(CommaKind::Extra) => concatcp!(REMOVE, "extra comma"),
                Removal::Comma(CommaKind::Leading) => concatcp!(REMOVE, "leading comma"),
                Removal::Comma(CommaKind::Trailing) => concatcp!(REMOVE, "trailing comma"),
                Removal::StrayCloser => REMOVE_TRAILING_CONTENT_HELP,
            },
            span,
            source,
        ),
        Repair::InsertColon { at } => {
            Patch::new(concatcp!(INSERT_MISSING, "colon"), at..at, source, ": ")
        }
        Repair::InsertClose { at, closer } => Patch::new(
            format!("{INSERT_MISSING}closed delimiter `{closer}`"),
            at..at,
            source,
            closer.to_string(),
        ),
        Repair::CloseTrailingComma { span, closer } => Patch::new(
            format!("replace the trailing comma with `{closer}`"),
            span,
            source,
            closer.to_string(),
        ),
    }
    .safe()
}

impl<'a> From<&'a Error> for Vec<Patch<'a>> {
    fn from(error: &'a Error) -> Self {
        let source = error_source(error);
        let mut patches = match &error.kind {
            ErrorKind::ExpectedColon(ctx, TokenOption(None)) => {
                let r = ctx.range;
                vec![
                    Patch::new(
                        "insert colon, placeholder value, and closing curly brace",
                        r.end..r.end,
                        source,
                        r#": "garlic bread" }"#,
                    )
                    .placeholder(),
                ]
            }
            ErrorKind::ExpectedColon(
                ctx,
                TokenOption(Some(ErrorToken {
                    tag: Token::Comma | Token::ClosedCurlyBrace,
                    ..
                })),
            ) => {
                let r = ctx.range;
                vec![
                    Patch::new(
                        "insert colon and placeholder value",
                        r.end..r.end,
                        source,
                        r#": "🐟🛹""#,
                    )
                    .placeholder(),
                ]
            }
            ErrorKind::ExpectedColon(_, _) => Vec::new(),
            ErrorKind::ExpectedEntryOrClosedDelimiter { .. } => Vec::new(),
            ErrorKind::ExpectedCommaOrClosedCurlyBrace { .. } => Vec::new(),
            ErrorKind::ExpectedValue(_, TokenOption(None)) => vec![
                Patch::new(
                    "insert a placeholder value",
                    error.range.end..error.range.end,
                    source,
                    " \"rust is a must\"",
                )
                .placeholder(),
            ],
            ErrorKind::ExpectedValue(
                _,
                TokenOption(Some(ErrorToken {
                    tag: Token::ClosedCurlyBrace,
                    ..
                })),
            ) => vec![Patch::new(
                "consider adding the missing open curly brace",
                error.range.end - 1..error.range.end,
                source,
                "{}",
            )],
            ErrorKind::ExpectedValue(_, _) => Vec::new(),
            ErrorKind::UnexpectedControlCharacterInString(escaped) => vec![
                Patch::new(
                    "replace the control character with its escaped form",
                    error.range,
                    source,
                    escaped.to_string(),
                )
                .safe(),
            ],
            ErrorKind::UnexpectedComment => {
                let start = trim_end_whitespace(&error.source_text[..error.range.start]).len();
                vec![Patch::new(
                    "remove the comment",
                    start..error.range.end,
                    source,
                    if needs_separator(&error.source_text, start, error.range.end) {
                        " "
                    } else {
                        ""
                    },
                )]
            }
            ErrorKind::UnterminatedComment => vec![
                Patch::new(
                    "close the comment",
                    error.range.end..error.range.end,
                    source,
                    "*/",
                )
                .safe(),
            ],
            ErrorKind::TokenAfterEnd(
                ErrorToken {
                    tag: Token::ClosedCurlyBrace | Token::ClosedSquareBracket,
                    ..
                },
                _,
            ) => Vec::new(),
            ErrorKind::TokenAfterEnd(_, end) => vec![Patch::remove(
                REMOVE_TRAILING_CONTENT_HELP,
                error.range.start..*end,
                source,
            )],
            ErrorKind::ExpectedDigitFollowingMinus(range, found) => {
                let (message, replacement) = match found.0 {
                    Some(JsonChar('.')) => (
                        "did you mean to add a fraction? consider adding a 0 before the period",
                        "0",
                    ),
                    _ if found.ends_number() => {
                        ("insert placeholder digits after the minus sign", "194")
                    }
                    _ => return vec![],
                };
                vec![Patch::new(message, range.end..range.end, source, replacement).placeholder()]
            }
            ErrorKind::UnexpectedLeadingZero { extra, .. } => {
                vec![Patch::new("remove the leading zeros", *extra, source, "").safe()]
            }
            ErrorKind::ExpectedDigitAfterDot {
                maybe_c,
                number_range,
                ..
            } if maybe_c.ends_number() => vec![
                Patch::new(
                    "insert placeholder digit after the decimal point",
                    number_range.end..number_range.end,
                    source,
                    "0",
                )
                .placeholder(),
            ],
            ErrorKind::ExpectedPlusOrMinusOrDigitAfterE {
                e_range, maybe_c, ..
            } => {
                if maybe_c.ends_number() {
                    exponent_patch_suggestions(*e_range, source)
                } else {
                    Vec::new()
                }
            }
            ErrorKind::ExpectedDigitAfterE {
                exponent_range,
                maybe_c,
                ..
            } => {
                if maybe_c.ends_number() {
                    exponent_patch_suggestions(*exponent_range, source)
                } else {
                    Vec::new()
                }
            }
            ErrorKind::ExpectedQuote { string_range, .. } => vec![Patch::new(
                "insert the missing closing quote",
                string_range.end..string_range.end,
                source,
                "\"",
            )],
            ErrorKind::ExpectedEscape {
                maybe_c,
                slash_range,
                ..
            } => match maybe_c.0.as_ref() {
                Some(c) if c.is_control() => {
                    vec![
                        Patch::new(
                            "escape the control character",
                            slash_range.start..error.range.end,
                            source,
                            c.escape(),
                        )
                        .safe(),
                    ]
                }
                _ => {
                    vec![Patch::new(
                        "remove unnecessary escape slash",
                        *slash_range,
                        source,
                        "",
                    )]
                }
            },

            ErrorKind::ExpectedDigitAfterDot { .. } => Vec::new(),
            ErrorKind::UnexpectedCharacter(_) => Vec::new(),
            ErrorKind::ExpectedHexDigit { .. } => Vec::new(),
            ErrorKind::InvalidEncoding(_) => Vec::new(),
            ErrorKind::ExpectedOpenBrace { .. } => Vec::new(),
            ErrorKind::ExpectedMinusOrDigit(_) => Vec::new(),
            ErrorKind::ExpectedKey(
                _,
                TokenOption(Some(ErrorToken {
                    tag: Token::Number | Token::True | Token::False | Token::Null,
                    ..
                })),
            ) => {
                let value = &error.source_text[error.range];
                vec![Patch::new(
                    format!("is `{value}` a key? consider wrapping it in quotes"),
                    error.range,
                    source,
                    format!("\"{value}\""),
                )]
            }
            ErrorKind::ExpectedKey(_, _) => Vec::new(),
            ErrorKind::TrailingComma { .. } => Vec::new(),
            ErrorKind::NestingTooDeep(_) => Vec::new(),
        };
        patches.splice(
            0..0,
            error
                .repair
                .map(|repair| repair_patch(repair, &error.source_text, source)),
        );
        patches
    }
}

impl<'a> From<&'a Error> for Vec<Context<'a>> {
    fn from(error: &'a Error) -> Self {
        let source = error_source(error);
        match &error.kind {
            ErrorKind::ExpectedKey(ctx, _)
            | ErrorKind::ExpectedColon(ctx, _)
            | ErrorKind::ExpectedEntryOrClosedDelimiter { open_ctx: ctx, .. }
            | ErrorKind::ExpectedValue(Some(ctx), _)
            | ErrorKind::ExpectedOpenBrace {
                context: Some(ctx), ..
            } => vec![Context::new(
                format!(
                    "expected due to `{}`",
                    &error.source_text[ctx.range.start..ctx.range.end]
                ),
                ctx.range,
                source,
            )],
            ErrorKind::ExpectedCommaOrClosedCurlyBrace {
                range, open_ctx, ..
            } => vec![
                Context::new(
                    format!("expected due to {EXPECTED_COMMA_OR_CLOSED_CURLY_MESSAGE}"),
                    *range,
                    source,
                ),
                Context::new(
                    format!(
                        "object opened here by `{}`",
                        &error.source_text[open_ctx.range.start..open_ctx.range.end]
                    ),
                    open_ctx.range,
                    source,
                ),
            ],
            ErrorKind::TrailingComma { closer } => vec![Context::new(
                format!(
                    "{} closed here",
                    if closer.token == Token::ClosedCurlyBrace {
                        "object"
                    } else {
                        "array"
                    }
                ),
                closer.range,
                source,
            )],
            ErrorKind::ExpectedDigitFollowingMinus(range, _) => {
                vec![Context::new("minus sign found here", *range, source)]
            }
            ErrorKind::UnexpectedLeadingZero { initial, .. } => {
                vec![Context::new("first zero found here", *initial, source)]
            }
            ErrorKind::ExpectedDigitAfterDot {
                dot_range,
                number_range,
                ..
            } => vec![
                Context::new("decimal point found here", *dot_range, source),
                Context::new("number found here", *number_range, source),
            ],
            ErrorKind::ExpectedDigitAfterE { exponent_range, .. } => {
                vec![Context::new("exponent found here", *exponent_range, source)]
            }
            ErrorKind::ExpectedPlusOrMinusOrDigitAfterE { e_range, .. } => {
                vec![Context::new("exponent found here", *e_range, source)]
            }
            ErrorKind::ExpectedQuote { open_range, .. } => vec![Context::new(
                "opening quote found here",
                *open_range,
                source,
            )],
            ErrorKind::ExpectedEscape {
                slash_range,
                quote_range,
                ..
            } => vec![
                Context::new("escape slash found here", *slash_range, source),
                Context::new("opening quote found here", *quote_range, source),
            ],

            ErrorKind::ExpectedHexDigit {
                quote_range,
                slash_range,
                u_range,
                ..
            } => vec![
                Context::new("opening quote found here", *quote_range, source),
                Context::new(
                    "\\u escape started here",
                    slash_range.start..u_range.end,
                    source,
                ),
            ],
            ErrorKind::ExpectedValue(None, _) => Vec::new(),
            ErrorKind::UnexpectedCharacter(_) => Vec::new(),
            ErrorKind::UnexpectedControlCharacterInString(_) => Vec::new(),
            ErrorKind::TokenAfterEnd(..) => Vec::new(),
            ErrorKind::UnexpectedComment => Vec::new(),
            ErrorKind::UnterminatedComment => Vec::new(),
            ErrorKind::InvalidEncoding(_) => Vec::new(),
            ErrorKind::ExpectedMinusOrDigit(_) => Vec::new(),
            ErrorKind::ExpectedOpenBrace { context: None, .. } => Vec::new(),
            ErrorKind::NestingTooDeep(_) => Vec::new(),
        }
    }
}

impl<'a> From<&'a Error> for Diagnostic<'a> {
    fn from(error: &'a Error) -> Self {
        Diagnostic {
            message: error.message(),
            range: Some(error.range),
            context: error.into(),
            patches: error.into(),
            source: error_source(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::{SyntaxOptions, validate_str};

    #[rstest]
    fn unfinished_number_patches_ignore_what_follows(
        #[values(("1e", 2), ("1E", 2), ("1e+", 2), ("1e-", 2), ("1.", 1), ("-", 1))]
        (number, count): (&str, usize),
        #[values(
            ("", ""),
            ("", " "),
            ("", "\n"),
            ("", "// c"),
            ("", "/* c */"),
            ("[", "]"),
            ("[", ",2]")
        )]
        (before, after): (&str, &str),
    ) {
        let suggestions = |before: &str, after: &str| {
            let input = format!("{before}{number}{after}");
            let errors = validate_str(&input, SyntaxOptions::JSONC).unwrap_err();
            Vec::<Patch<'_>>::from(&errors[0])
                .into_iter()
                .map(|patch| {
                    let mut fixed = input.clone();
                    fixed.replace_range(patch.span, &patch.replacement);
                    assert_eq!(
                        validate_str(&fixed, SyntaxOptions::JSONC),
                        Ok(()),
                        "{fixed:?}"
                    );
                    let at = patch.span.start - before.len()..patch.span.end - before.len();
                    (
                        patch.message.into_owned(),
                        at,
                        patch.replacement.into_owned(),
                    )
                })
                .collect::<Vec<_>>()
        };

        let alone = suggestions("", "");

        assert_eq!(alone.len(), count);
        assert_eq!(suggestions(before, after), alone);
    }

    #[rstest]
    fn no_patches_when_the_number_continues(#[values("1.x", "1ex", "1e+x", "-x")] input: &str) {
        let errors = validate_str(input, SyntaxOptions::JSON).unwrap_err();

        assert_eq!(Vec::<Patch<'_>>::from(&errors[0]), []);
    }
}

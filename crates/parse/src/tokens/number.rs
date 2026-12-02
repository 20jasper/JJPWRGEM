use core::{iter::Peekable, range::Range};

use crate::{
    ErrorKind,
    error::{
        ErrorSink,
        raw::{self, Removal, Repair},
    },
    tokens::{
        ByteWithContext, CharWithContext, Token, TokenWithContext, byte_range, current_byte_pos,
        lexical::{JsonByte, ends_token},
    },
};

fn char_at(input: &str, pos: usize) -> Option<CharWithContext> {
    input[pos..].chars().next().map(|c| (pos, c).into())
}

fn current_char_with_context(
    input: &str,
    bytes: &mut Peekable<impl Iterator<Item = ByteWithContext>>,
) -> Option<CharWithContext> {
    char_at(input, current_byte_pos(bytes, input))
}

/// Where [`parse_mantissa`] is in the number grammar, without data so it stays one byte
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
enum MantissaState {
    MinusOrInteger,
    Minus,
    Zero,
    Integer,
    Dot,
    Fraction,
    End,
}

impl MantissaState {
    fn process(self, next: Option<u8>) -> Option<Self> {
        let state = match self {
            MantissaState::MinusOrInteger => match next? {
                b'-' => MantissaState::Minus,
                b'0' => MantissaState::Zero,
                b'1'..=b'9' => MantissaState::Integer,
                _ => return None,
            },
            MantissaState::Minus => match next? {
                b'0' => MantissaState::Zero,
                b'1'..=b'9' => MantissaState::Integer,
                _ => return None,
            },
            MantissaState::Zero => match next {
                // a digit after a leading zero
                Some(b'0'..=b'9') => return None,
                Some(b'.') => MantissaState::Dot,
                _ => MantissaState::End,
            },
            MantissaState::Integer => match next {
                Some(b'0'..=b'9') => MantissaState::Integer,
                Some(b'.') => MantissaState::Dot,
                _ => MantissaState::End,
            },
            MantissaState::Dot => match next? {
                b'0'..=b'9' => MantissaState::Fraction,
                _ => return None,
            },
            MantissaState::Fraction => match next {
                Some(b'0'..=b'9') => MantissaState::Fraction,
                _ => MantissaState::End,
            },
            MantissaState::End => self,
        };
        Some(state)
    }
}

#[cold]
#[inline(never)]
fn mantissa_error(state: MantissaState, input: &str, start: usize, at: usize) -> raw::Error {
    match state {
        MantissaState::MinusOrInteger => raw::Error::from_maybe_json_char_with_context(
            ErrorKind::ExpectedMinusOrDigit,
            char_at(input, at),
            input,
        ),
        MantissaState::Minus => {
            let minus = byte_range(start);
            raw::Error::new(
                ErrorKind::ExpectedDigitFollowingMinus(
                    minus,
                    char_at(input, at).map(|CharWithContext(_, c)| c).into(),
                ),
                minus,
            )
        }
        MantissaState::Zero => leading_zero_error(input, start, at),
        MantissaState::Dot => dot_without_digits_error(input, start, at),
        MantissaState::Integer | MantissaState::Fraction | MantissaState::End => {
            unreachable!("{state:?} accepts any byte")
        }
    }
}

/// `at` is the byte after the dot at `at - 1`.
fn dot_without_digits_error(input: &str, start: usize, at: usize) -> raw::Error {
    raw::Error::from_maybe_json_char_with_context(
        |c| ErrorKind::ExpectedDigitAfterDot {
            number_range: start..at,
            dot_range: byte_range(at - 1),
            maybe_c: c,
        },
        char_at(input, at),
        input,
    )
    .with_repair(Repair::Remove {
        span: byte_range(at - 1),
        what: Removal::Dot,
    })
}

/// `at` is the digit that follows the leading zero at `at - 1`.
fn leading_zero_error(input: &str, start: usize, at: usize) -> raw::Error {
    let bytes = input.as_bytes();
    let initial = byte_range(at - 1);
    let mut end = at;
    while bytes.get(end) == Some(&b'0') {
        end += 1;
    }

    // the last zero, which is the first one when no more follow
    let last_zero = byte_range(end - 1);
    let extra_end = match bytes.get(end) {
        Some(b'1'..=b'9') => last_zero.end,
        _ => last_zero.start,
    };

    raw::Error::new(
        ErrorKind::UnexpectedLeadingZero {
            initial,
            extra: initial.start..extra_end,
        },
        start..last_zero.end,
    )
    .with_repair(Repair::Remove {
        span: initial.start..extra_end,
        what: Removal::LeadingZeros,
    })
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum ExponentState {
    MinusOrPlusOrDigit {
        exponent_range: Range<usize>,
    },
    AfterSign {
        exponent_range: Range<usize>,
        sign_end: usize,
        exp_start: Option<usize>,
    },
    Digits {
        exp_start: usize,
        has_nonzero: bool,
        exp_end: usize,
    },
    Zero,
    End(Range<usize>),
}

impl ExponentState {
    fn process(
        self,
        bytes: &mut Peekable<impl Iterator<Item = ByteWithContext>>,
        input: &str,
    ) -> raw::Result<Self> {
        let res = match self {
            ExponentState::MinusOrPlusOrDigit { exponent_range } => match bytes.peek().copied() {
                Some(byte @ ByteWithContext(_, JsonByte(b'+'))) => {
                    bytes.next();
                    ExponentState::AfterSign {
                        exponent_range,
                        sign_end: byte.range().end,
                        exp_start: None,
                    }
                }
                Some(byte @ ByteWithContext(_, JsonByte(b'-'))) => {
                    bytes.next();
                    ExponentState::AfterSign {
                        exponent_range,
                        sign_end: byte.range().end,
                        exp_start: Some(byte.range().start),
                    }
                }
                Some(byte @ ByteWithContext(_, JsonByte(d @ b'0'..=b'9'))) => {
                    bytes.next();
                    ExponentState::Digits {
                        exp_start: byte.range().start,
                        has_nonzero: d != b'0',
                        exp_end: byte.range().end,
                    }
                }
                _ => {
                    return Err(raw::Error::from_maybe_json_char_with_context(
                        |c| ErrorKind::ExpectedPlusOrMinusOrDigitAfterE {
                            e_range: exponent_range,
                            maybe_c: c,
                        },
                        current_char_with_context(input, bytes),
                        input,
                    ));
                }
            },
            ExponentState::AfterSign {
                exponent_range,
                sign_end,
                exp_start,
            } => match bytes.peek().copied() {
                Some(byte @ ByteWithContext(_, JsonByte(d @ b'0'..=b'9'))) => {
                    bytes.next();
                    ExponentState::Digits {
                        exp_start: exp_start.unwrap_or(byte.range().start),
                        has_nonzero: d != b'0',
                        exp_end: byte.range().end,
                    }
                }
                _ => {
                    return Err(raw::Error::from_maybe_json_char_with_context(
                        |c| ErrorKind::ExpectedDigitAfterE {
                            exponent_range: exponent_range.start..sign_end,
                            maybe_c: c,
                        },
                        current_char_with_context(input, bytes),
                        input,
                    ));
                }
            },
            ExponentState::Digits {
                exp_start,
                has_nonzero,
                exp_end,
            } => match bytes.peek().copied() {
                Some(byte @ ByteWithContext(_, JsonByte(d @ b'0'..=b'9'))) => {
                    bytes.next();
                    ExponentState::Digits {
                        exp_start,
                        has_nonzero: has_nonzero || d != b'0',
                        exp_end: byte.range().end,
                    }
                }
                _ => {
                    if has_nonzero {
                        ExponentState::End(exp_start..exp_end)
                    } else {
                        ExponentState::Zero
                    }
                }
            },
            ExponentState::Zero | ExponentState::End(_) => self,
        };

        Ok(res)
    }
}

/// ```abnf
/// number        = [ minus ] int [ frac ] [ exp ]
/// decimal-point = %x2E              ; .
/// digit1-9      = %x31-39           ; 1-9
/// e             = %x65 / %x45       ; e E
/// exp           = e [ minus / plus ] 1*DIGIT
/// frac          = decimal-point 1*DIGIT
/// int           = zero / ( digit1-9 *DIGIT )
/// minus         = %x2D              ; -
/// plus          = %x2B              ; +
/// zero          = %x30              ; 0
/// ```
/// See [RFC 8259 Section 6](https://datatracker.ietf.org/doc/html/rfc8259#section-6)
pub fn parse_mantissa(input: &str, start: usize) -> raw::Result<TokenWithContext> {
    let bytes = input.as_bytes();
    let mut at = start;
    let mut state = MantissaState::MinusOrInteger;

    loop {
        match state.process(bytes.get(at).copied()) {
            Some(MantissaState::End) => {
                break Ok(TokenWithContext::new(Token::Mantissa, start..at));
            }
            Some(next) => state = next,
            None => break Err(mantissa_error(state, input, start, at)),
        }
        at += 1;
    }
}

/// ```abnf
/// number        = [ minus ] int [ frac ] [ exp ]
/// decimal-point = %x2E              ; .
/// digit1-9      = %x31-39           ; 1-9
/// e             = %x65 / %x45       ; e E
/// exp           = e [ minus / plus ] 1*DIGIT
/// frac          = decimal-point 1*DIGIT
/// int           = zero / ( digit1-9 *DIGIT )
/// minus         = %x2D              ; -
/// plus          = %x2B              ; +
/// zero          = %x30              ; 0
/// ```
/// See [RFC 8259 Section 6](https://datatracker.ietf.org/doc/html/rfc8259#section-6)
pub fn parse_exponent(
    input: &str,
    exponent_range: Range<usize>,
    bytes: &mut Peekable<impl Iterator<Item = ByteWithContext>>,
) -> raw::Result<Option<TokenWithContext>> {
    let mut state = ExponentState::MinusOrPlusOrDigit { exponent_range };

    loop {
        state = state.process(bytes, input)?;
        match state {
            ExponentState::End(range) => {
                break Ok(Some(TokenWithContext::new(Token::Exponent, range)));
            }
            ExponentState::Zero => break Ok(None),
            _ => {}
        }
    }
}

/// Where the number that continues at `at` ends, counting an exponent after `at`.
fn lexeme_end(bytes: &[u8], at: usize) -> usize {
    let Some(b'e' | b'E') = bytes.get(at) else {
        return at;
    };
    let mut end = at + 1;
    if let Some(b'+' | b'-') = bytes.get(end) {
        end += 1;
    }
    while let Some(b'0'..=b'9') = bytes.get(end) {
        end += 1;
    }
    end
}

/// A repair keeps the number from growing into its neighbours only when the number ends at a
/// token boundary. Otherwise the errors recorded since `mark` are dropped and the first one is
/// fatal, without a repair.
fn require_token_end(
    input: &str,
    end: usize,
    mark: usize,
    sink: &mut ErrorSink<'_>,
) -> raw::Result<()> {
    if ends_token(input.as_bytes().get(end).copied()) {
        return Ok(());
    }
    sink.rollback(mark)
        .map_or(Ok(()), |first| Err(first.without_repair()))
}

/// Re-scans a number that [`parse_mantissa`] rejected, repairing what it can.
///
/// Returns the token, which covers every byte the number consumed, and the position to resume
/// lexing from.
#[cold]
#[inline(never)]
pub(crate) fn recover_mantissa(
    input: &str,
    start: usize,
    sink: &mut ErrorSink<'_>,
) -> raw::Result<(TokenWithContext, usize)> {
    let mark = sink.mark();
    rescan_mantissa(input, start, start, mark, sink)
}

fn rescan_mantissa(
    input: &str,
    token_start: usize,
    start: usize,
    mark: usize,
    sink: &mut ErrorSink<'_>,
) -> raw::Result<(TokenWithContext, usize)> {
    let bytes = input.as_bytes();
    let mut at = start;
    let mut state = MantissaState::MinusOrInteger;

    loop {
        match state.process(bytes.get(at).copied()) {
            Some(MantissaState::End) => {
                require_token_end(input, lexeme_end(bytes, at), mark, sink)?;
                return Ok((TokenWithContext::new(Token::Mantissa, token_start..at), at));
            }
            Some(next) => {
                state = next;
                at += 1;
            }
            None => {
                let error = mantissa_error(state, input, start, at);
                match error.repair() {
                    Some(Repair::Remove {
                        span,
                        what: Removal::Dot,
                    }) => {
                        sink.push(error);
                        require_token_end(input, lexeme_end(bytes, span.end), mark, sink)?;
                        return Ok((
                            TokenWithContext::new(Token::Mantissa, token_start..span.end),
                            span.end,
                        ));
                    }
                    Some(Repair::Remove {
                        span,
                        what: Removal::LeadingZeros,
                    }) => {
                        sink.push(error);
                        at = span.end;
                        state = MantissaState::Integer;
                    }
                    _ => return Err(error),
                }
            }
        }
    }
}

/// Re-scans a number at `start` that begins with a `+` or `.`, which `error` rejected.
///
/// Returns the token and the position to resume lexing from.
#[cold]
#[inline(never)]
pub(crate) fn recover_number_prefix(
    input: &str,
    start: usize,
    error: raw::Error,
    sink: &mut ErrorSink<'_>,
) -> raw::Result<(TokenWithContext, usize)> {
    let bytes = input.as_bytes();
    let glued = start
        .checked_sub(1)
        .is_some_and(|prev| matches!(bytes[prev], b'0'..=b'9' | b'.' | b'+' | b'-' | b'e' | b'E'));
    if glued || !matches!(bytes.get(start + 1), Some(b'0'..=b'9')) {
        return Err(error);
    }
    let mark = sink.mark();
    if bytes[start] == b'+' {
        sink.push(error.with_repair(Repair::Remove {
            span: byte_range(start),
            what: Removal::Plus,
        }));
        return rescan_mantissa(input, start, start + 1, mark, sink);
    }
    sink.push(error.with_repair(Repair::InsertLeadingZero { at: start }));
    let mut end = start + 1;
    while let Some(b'0'..=b'9') = bytes.get(end) {
        end += 1;
    }
    require_token_end(input, lexeme_end(bytes, end), mark, sink)?;
    Ok((TokenWithContext::new(Token::Mantissa, start..end), end))
}

/// Re-scans an exponent at `e_start` that [`parse_exponent`] rejected.
///
/// Returns an empty exponent at the end of the dropped text, so the number ends after it.
#[cold]
#[inline(never)]
pub(crate) fn recover_exponent(
    input: &str,
    e_start: usize,
    sink: &mut ErrorSink<'_>,
) -> raw::Result<TokenWithContext> {
    let e_range = byte_range(e_start);
    let after_e = e_range.end;
    let (span, error) = if let Some(b'+' | b'-') = input.as_bytes().get(after_e) {
        let span = e_range.start..after_e + 1;
        let error = raw::Error::from_maybe_json_char_with_context(
            |c| ErrorKind::ExpectedDigitAfterE {
                exponent_range: span,
                maybe_c: c,
            },
            char_at(input, span.end),
            input,
        );
        (span, error)
    } else {
        let error = raw::Error::from_maybe_json_char_with_context(
            |c| ErrorKind::ExpectedPlusOrMinusOrDigitAfterE {
                e_range,
                maybe_c: c,
            },
            char_at(input, after_e),
            input,
        );
        (e_range.start..e_range.end, error)
    };
    let after_number = matches!(
        input.as_bytes()[..span.start].last(),
        Some(b'0'..=b'9' | b'.')
    );
    if !after_number || !ends_token(input.as_bytes().get(span.end).copied()) {
        return Err(error);
    }
    let end = span.end;
    sink.push(error.with_repair(Repair::Remove {
        span,
        what: Removal::Exponent,
    }));
    Ok(TokenWithContext::new(Token::Exponent, end..end))
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::{SyntaxOptions, error::ErrorSink, tokens::stream};

    fn str_to_tokens(s: &str) -> raw::Result<Vec<TokenWithContext>> {
        stream::TokenStream::new(s, SyntaxOptions::JSON, &mut ErrorSink::new(s)).collect()
    }

    #[rstest]
    #[case("12", "12", None)]
    #[case("12e12", "12", Some("12"))]
    #[case("12e+12", "12", Some("12"))]
    #[case("12e-12", "12", Some("-12"))]
    #[case("1e-0000", "1", None)]
    #[case("1e+0000", "1", None)]
    #[case("1e0000", "1", None)]
    #[case("1e00000000", "1", None)]
    #[case("1e+0015", "1", Some("0015"))]
    #[case("1e00015", "1", Some("00015"))]
    #[case("1e-000015", "1", Some("-000015"))]
    #[case("1e-15", "1", Some("-15"))]
    fn number_tokens(#[case] input: &str, #[case] mantissa: &str, #[case] exponent: Option<&str>) {
        let tokens = str_to_tokens(input).unwrap();
        let result = match tokens.as_slice() {
            [m] => {
                let mr = m.range;
                (&input[mr.start..mr.end], None)
            }
            [m, e] => (
                &input[m.range.start..m.range.end],
                Some(&input[e.range.start..e.range.end]),
            ),
            _ => panic!("unexpected token count: {}", tokens.len()),
        };
        assert_eq!(result, (mantissa, exponent));
    }

    fn recovered_ranges(input: &str) -> Vec<(Token, Range<usize>)> {
        let mut sink = ErrorSink::new(input);
        stream::TokenStream::new(input, SyntaxOptions::JSON, &mut sink)
            .map(|token| {
                let token = token.unwrap();
                (token.token, token.range.start..token.range.end)
            })
            .collect()
    }

    #[rstest]
    #[case("1.", &[(Token::Mantissa, 0..2)])]
    #[case("1. ", &[(Token::Mantissa, 0..2)])]
    #[case("1.e5", &[(Token::Mantissa, 0..2), (Token::Exponent, 3..4)])]
    #[case("01", &[(Token::Mantissa, 0..2)])]
    #[case("-0012.5", &[(Token::Mantissa, 0..7)])]
    #[case("+1", &[(Token::Mantissa, 0..2)])]
    #[case("+01.", &[(Token::Mantissa, 0..4)])]
    #[case(".5", &[(Token::Mantissa, 0..2)])]
    #[case("1e", &[(Token::Mantissa, 0..1), (Token::Exponent, 2..2)])]
    #[case("1e+", &[(Token::Mantissa, 0..1), (Token::Exponent, 3..3)])]
    #[case("1.e-", &[(Token::Mantissa, 0..2), (Token::Exponent, 4..4)])]
    fn recovered_numbers_cover_everything_they_consumed(
        #[case] input: &str,
        #[case] expected: &[(Token, Range<usize>)],
    ) {
        assert_eq!(recovered_ranges(input), expected);
    }

    #[rstest]
    #[case("1.-2")]
    #[case("1.\"a\"")]
    #[case("1.x")]
    #[case("1..2")]
    #[case("1.0.")]
    #[case("01-1")]
    #[case("00e1x")]
    #[case("+1.x")]
    #[case("+01.-")]
    #[case("0e+-1")]
    #[case("1e+x")]
    #[case("1e-+1")]
    #[case("1ee2")]
    #[case("1.e+x")]
    #[case("+1x")]
    #[case(".5x")]
    #[case(".5.")]
    fn repairs_that_would_glue_the_number_to_what_follows_stay_fatal(#[case] input: &str) {
        let mut sink = ErrorSink::new(input);
        let result: raw::Result<Vec<_>> =
            stream::TokenStream::new(input, SyntaxOptions::JSON, &mut sink).collect();

        let error = result.unwrap_err();
        assert_eq!(error.repair(), None);
        assert!(sink.is_empty(), "{sink:?}");
    }

    #[test]
    fn mantissa_stops_at_the_first_byte_that_is_not_part_of_it() {
        let token = parse_mantissa("-12.34x", 0).unwrap();

        assert_eq!(token.range, 0..6);
    }

    #[test]
    fn mantissa_keeps_utf8_boundary() {
        let token = parse_mantissa("1é", 0).unwrap();

        assert_eq!(token.range, 0..1);
    }

    #[test]
    fn mantissa_error_on_a_multibyte_char_does_not_split_it() {
        assert!(parse_mantissa("-é", 0).is_err());
    }
}

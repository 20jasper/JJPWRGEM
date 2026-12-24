use core::range::Range;

use crate::{
    ErrorKind,
    error::raw,
    tokens::{CharWithContext, byte_range},
};

/// Where a lexed number and its parts are
#[derive(Debug, Clone, Copy)]
pub(crate) struct LexedNumber {
    /// Starts where the number does
    pub(crate) mantissa: Range<usize>,
    /// Excludes the `e` and any `+`, and is `None` when it is all zeros
    pub(crate) exponent: Option<Range<usize>>,
    /// Lies after the exponent, even a dropped one
    pub(crate) end: usize,
}

/// A number as ranges into `source`
pub struct NumberParts<'a> {
    pub(crate) source: &'a str,
    pub(crate) mantissa: Range<usize>,
    pub(crate) exponent: Option<Range<usize>>,
}

impl<'a> NumberParts<'a> {
    #[inline]
    pub(crate) fn mantissa_text(&self) -> &'a str {
        &self.source[self.mantissa]
    }

    #[inline]
    pub(crate) fn exponent_text(&self) -> Option<&'a str> {
        self.exponent.map(|e| &self.source[e])
    }
}

fn char_at(input: &str, pos: usize) -> Option<CharWithContext> {
    input[pos..].chars().next().map(|c| (pos, c).into())
}

/// Where [`mantissa_end`] is in the number grammar, without data so it stays one byte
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
        MantissaState::Dot => raw::Error::from_maybe_json_char_with_context(
            |c| ErrorKind::ExpectedDigitAfterDot {
                number_range: start..at,
                dot_range: byte_range(at - 1),
                maybe_c: c,
            },
            char_at(input, at),
            input,
        ),
        MantissaState::Integer | MantissaState::Fraction | MantissaState::End => {
            unreachable!("{state:?} accepts any byte")
        }
    }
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
}

/// Lexes a whole number in one pass, exponent included
///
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
pub(crate) fn parse_number(input: &str, start: usize) -> raw::Result<LexedNumber> {
    let mantissa_end = mantissa_end(input, start)?;
    let (exponent, end) = match input.as_bytes().get(mantissa_end) {
        Some(b'e' | b'E') => parse_exponent(input, mantissa_end)?,
        _ => (None, mantissa_end),
    };
    Ok(LexedNumber {
        mantissa: start..mantissa_end,
        exponent,
        end,
    })
}

#[inline]
fn mantissa_end(input: &str, start: usize) -> raw::Result<usize> {
    let bytes = input.as_bytes();
    let mut at = start;
    let mut state = MantissaState::MinusOrInteger;

    loop {
        match state.process(bytes.get(at).copied()) {
            Some(MantissaState::End) => break Ok(at),
            Some(next) => state = next,
            None => break Err(mantissa_error(state, input, start, at)),
        }
        at += 1;
    }
}

/// `e_at` is the `e` or `E` that starts the exponent.
/// Returns the exponent, see [`LexedNumber::exponent`], and where it ends
fn parse_exponent(input: &str, e_at: usize) -> raw::Result<(Option<Range<usize>>, usize)> {
    let bytes = input.as_bytes();
    let mut at = e_at + 1;
    let sign = match bytes.get(at) {
        Some(&sign @ (b'+' | b'-')) => Some(sign),
        _ => None,
    };
    if sign.is_some() {
        at += 1;
    }

    let digits = at;
    let mut nonzero = false;
    while let Some(&digit @ b'0'..=b'9') = bytes.get(at) {
        nonzero |= digit != b'0';
        at += 1;
    }
    if at == digits {
        return Err(exponent_error(input, e_at, sign.is_some(), at));
    }

    let start = if sign == Some(b'-') {
        digits - 1
    } else {
        digits
    };
    Ok((nonzero.then_some(start..at), at))
}

/// `at` is where the first digit of the exponent should be
#[cold]
#[inline(never)]
fn exponent_error(input: &str, e_at: usize, signed: bool, at: usize) -> raw::Error {
    raw::Error::from_maybe_json_char_with_context(
        |maybe_c| {
            if signed {
                ErrorKind::ExpectedDigitAfterE {
                    exponent_range: e_at..at,
                    maybe_c,
                }
            } else {
                ErrorKind::ExpectedPlusOrMinusOrDigitAfterE {
                    e_range: byte_range(e_at),
                    maybe_c,
                }
            }
        },
        char_at(input, at),
        input,
    )
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::{
        SyntaxOptions,
        error::ErrorSink,
        tokens::{Token, TokenWithContext, stream},
    };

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
        let mut sink = ErrorSink::new(input);
        let mut tokens = stream::TokenStream::new(input, SyntaxOptions::JSON, &mut sink);
        assert_eq!(
            tokens.peek_token(),
            Ok(Some(&TokenWithContext::new(Token::Number, 0..input.len())))
        );
        let number = tokens.next_number().unwrap().unwrap();

        assert_eq!(
            (number.mantissa_text(), number.exponent_text()),
            (mantissa, exponent)
        );
        assert_eq!(tokens.next_token(), Ok(None));
    }

    #[test]
    fn number_stops_at_the_first_byte_that_is_not_part_of_it() {
        let number = parse_number("-12.34x", 0).unwrap();

        assert_eq!(number.end, 6);
    }

    #[test]
    fn number_keeps_utf8_boundary() {
        let number = parse_number("1é", 0).unwrap();

        assert_eq!(number.end, 1);
    }

    #[test]
    fn number_error_on_a_multibyte_char_does_not_split_it() {
        assert!(parse_number("-é", 0).is_err());
    }
}

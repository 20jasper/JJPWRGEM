use core::{fmt::Write as _, range::Range};
use std::{borrow::Cow, iter::Peekable};

use crate::{
    ErrorKind,
    error::raw,
    tokens::{
        CharWithContext, JsonByte, JsonChar, Token, TokenWithContext,
        lexical::UNICODE_ESCAPE_DIGITS,
    },
};

enum StringState {
    Open,
    CharOrEscapeOrEnd {
        string_range: Range<usize>,
        quote_range: Range<usize>,
    },
    Escape {
        string_range: Range<usize>,
        quote_range: Range<usize>,
        slash_range: Range<usize>,
    },
    UEscape {
        string_range: Range<usize>,
        quote_range: Range<usize>,
        u_range: Range<usize>,
        slash_range: Range<usize>,
        digits_seen: usize,
    },
    End,
}

impl StringState {
    fn process(
        self,
        chars: &mut Peekable<impl Iterator<Item = CharWithContext>>,
        input: &str,
    ) -> raw::Result<Self> {
        let res = match self {
            StringState::Open => {
                let Some(CharWithContext(starting_quote, JsonChar('"'))) = chars.next() else {
                    unreachable!("must start with a quote");
                };

                StringState::CharOrEscapeOrEnd {
                    string_range: starting_quote,
                    quote_range: starting_quote,
                }
            }
            StringState::CharOrEscapeOrEnd {
                string_range,
                quote_range,
            } => match chars.next() {
                Some(CharWithContext(r, JsonChar('\\'))) => StringState::Escape {
                    string_range: string_range.start..r.end,
                    quote_range,
                    slash_range: r,
                },
                Some(CharWithContext(_, JsonChar('"'))) => StringState::End,
                Some(CharWithContext(r, c)) if c.is_control() => {
                    return Err(raw::Error::new(
                        ErrorKind::UnexpectedControlCharacterInString(c),
                        r,
                    ));
                }
                Some(CharWithContext(r, _)) => StringState::CharOrEscapeOrEnd {
                    string_range: string_range.start..r.end,
                    quote_range,
                },
                None => {
                    return Err(raw::Error::from_unterminated(
                        ErrorKind::ExpectedQuote {
                            open_range: quote_range,
                            string_range,
                        },
                        input,
                    ));
                }
            },
            StringState::Escape {
                string_range,
                quote_range,
                slash_range,
            } => match chars.next() {
                Some(CharWithContext(r, c)) if c.can_be_escaped_directly() => {
                    StringState::CharOrEscapeOrEnd {
                        string_range: string_range.start..r.end,
                        quote_range,
                    }
                }
                Some(CharWithContext(r, JsonChar('u'))) => StringState::UEscape {
                    string_range,
                    quote_range,
                    u_range: r,
                    slash_range,
                    digits_seen: 0,
                },
                maybe_c => {
                    return Err(raw::Error::from_maybe_json_char_with_context(
                        |c| ErrorKind::ExpectedEscape {
                            maybe_c: c,
                            slash_range,
                            string_range,
                            quote_range,
                        },
                        maybe_c,
                        input,
                    ));
                }
            },
            StringState::UEscape {
                string_range,
                quote_range,
                u_range,
                slash_range,
                digits_seen,
            } => match chars.next() {
                Some(CharWithContext(r, c)) if c.is_hexdigit() => {
                    let string_range = string_range.start..r.end;
                    let next_digits = digits_seen + 1;
                    if next_digits == UNICODE_ESCAPE_DIGITS {
                        StringState::CharOrEscapeOrEnd {
                            string_range,
                            quote_range,
                        }
                    } else {
                        StringState::UEscape {
                            string_range,
                            quote_range,
                            u_range,
                            slash_range,
                            digits_seen: next_digits,
                        }
                    }
                }
                maybe_c => {
                    return Err(raw::Error::from_maybe_json_char_with_context(
                        |c| ErrorKind::ExpectedHexDigit {
                            quote_range,
                            slash_range,
                            u_range,
                            maybe_c: c,
                            digit_idx: digits_seen + 1,
                        },
                        maybe_c,
                        input,
                    ));
                }
            },
            StringState::End => self,
        };

        Ok(res)
    }
}

type Chunk = std::simd::u8x32;

const IS_SPECIAL: [bool; 256] = {
    let mut table = [false; 256];
    let mut byte = 0;
    while byte <= JsonChar::CONTROL_RANGE.last as usize {
        table[byte] = true;
        byte += 1;
    }
    table[b'"' as usize] = true;
    table[b'\\' as usize] = true;
    table
};

/// Index of the first `"`, `\` or control byte at or after `from`.
pub(crate) fn find_special(bytes: &[u8], from: usize) -> Option<usize> {
    use std::simd::cmp::{SimdPartialEq as _, SimdPartialOrd as _};

    let quote = Chunk::splat(b'"');
    let backslash = Chunk::splat(b'\\');
    let last_control = Chunk::splat(JsonChar::CONTROL_RANGE.last as u8);

    let mut i = from;
    while let Some(window) = bytes.get(i..i + Chunk::LEN) {
        let chunk = Chunk::from_slice(window);
        let special = chunk.simd_eq(quote) | chunk.simd_eq(backslash) | chunk.simd_le(last_control);
        let mask = special.to_bitmask();
        if mask != 0 {
            return Some(i + mask.trailing_zeros() as usize);
        }
        i += Chunk::LEN;
    }

    bytes[i..]
        .iter()
        .position(|&b| IS_SPECIAL[usize::from(b)])
        .map(|offset| i + offset)
}

fn find_string_end(input: &str, pos: usize) -> Option<usize> {
    let bytes = input.as_bytes();
    let mut i = pos + 1;
    loop {
        i = find_special(bytes, i)?;
        match bytes[i] {
            b'"' => return Some(i + 1),
            b'\\' => {
                let escaped = JsonByte(*bytes.get(i + 1)?);
                // the backslash and the byte it escapes
                i += 2;
                if escaped.0 == b'u' {
                    let digits = bytes.get(i..i + UNICODE_ESCAPE_DIGITS)?;
                    if !digits.iter().all(u8::is_ascii_hexdigit) {
                        return None;
                    }
                    i += UNICODE_ESCAPE_DIGITS;
                } else if !escaped.can_be_escaped_directly() {
                    return None;
                }
            }
            _ => return None,
        }
    }
}

#[inline]
pub fn parse_string(input: &str, pos: usize) -> raw::Result<TokenWithContext> {
    match find_string_end(input, pos) {
        Some(end) => Ok(TokenWithContext::new(Token::String, pos..end)),
        None => Err(invalid_string_error(input, pos)),
    }
}

/// Slower variant of [`find_string_end`] providing more precise error diagnostics
#[cold]
#[inline(never)]
fn invalid_string_error(input: &str, pos: usize) -> raw::Error {
    let mut chars = input[pos..]
        .char_indices()
        .map(|(i, c)| (i + pos, c).into())
        .peekable();
    let mut state = StringState::Open;

    loop {
        match state.process(&mut chars, input) {
            Ok(StringState::End) => unreachable!("only called on strings that are invalid"),
            Ok(next) => state = next,
            Err(err) => break err,
        }
    }
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn parse_hex4(bytes: &[u8]) -> Option<u16> {
    let [b0, b1, b2, b3] = *bytes else {
        return None;
    };
    let d0 = hex_digit(b0)?;
    let d1 = hex_digit(b1)?;
    let d2 = hex_digit(b2)?;
    let d3 = hex_digit(b3)?;
    Some((u16::from(d0) << 12) | (u16::from(d1) << 8) | (u16::from(d2) << 4) | u16::from(d3))
}

/// Encodes a lone UTF-16 surrogate (`0xD800..=0xDFFF`) in canonical 3-byte WTF-8.
/// These byte sequences can never occur in valid UTF-8, so distinct lone surrogates
/// compare equal to themselves and never collide with valid Unicode scalar values.
fn push_wtf8_surrogate(out: &mut Vec<u8>, unit: u16) {
    out.push(0xE0 | ((unit >> 12) & 0x0F) as u8);
    out.push(0x80 | ((unit >> 6) & 0x3F) as u8);
    out.push(0x80 | (unit & 0x3F) as u8);
}

fn push_char_utf8(out: &mut Vec<u8>, ch: char) {
    let mut buf = [0u8; 4];
    out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
}

/// Decodes a JSON string body (without surrounding quotes) into canonical WTF-8 bytes.
///
/// Unescaped strings borrow directly without allocating. Valid escape sequences,
/// `\uXXXX` BMP escapes, and UTF-16 surrogate pairs decode to their UTF-8 bytes;
/// lone surrogates decode to canonical WTF-8 so distinct unpaired surrogates do not
/// falsely collide.
pub(crate) fn decode_str(raw: &str) -> Cow<'_, [u8]> {
    let bytes = raw.as_bytes();
    let Some(first_slash) = memchr::memchr(b'\\', bytes) else {
        return Cow::Borrowed(bytes);
    };

    let mut out = Vec::with_capacity(bytes.len());
    let mut pos = 0;
    let mut slash = first_slash;

    loop {
        if let Some(chunk) = bytes.get(pos..slash) {
            out.extend_from_slice(chunk);
        }
        let Some(&escaped) = bytes.get(slash + 1) else {
            out.push(b'\\');
            break;
        };
        pos = slash + 2;
        match escaped {
            b'"' => out.push(b'"'),
            b'\\' => out.push(b'\\'),
            b'/' => out.push(b'/'),
            b'b' => out.push(0x08),
            b'f' => out.push(0x0C),
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'u' => {
                if let Some(unit) = bytes
                    .get(pos..pos + UNICODE_ESCAPE_DIGITS)
                    .and_then(parse_hex4)
                {
                    pos += UNICODE_ESCAPE_DIGITS;
                    if (0xD800..=0xDBFF).contains(&unit) {
                        if bytes.get(pos..pos + 2) == Some(b"\\u")
                            && let Some(low) = bytes
                                .get(pos + 2..pos + 2 + UNICODE_ESCAPE_DIGITS)
                                .and_then(parse_hex4)
                            && (0xDC00..=0xDFFF).contains(&low)
                        {
                            pos += 2 + UNICODE_ESCAPE_DIGITS;
                            let codepoint = 0x10000
                                + ((u32::from(unit) - 0xD800) << 10)
                                + (u32::from(low) - 0xDC00);
                            if let Some(ch) = char::from_u32(codepoint) {
                                push_char_utf8(&mut out, ch);
                            }
                        } else {
                            push_wtf8_surrogate(&mut out, unit);
                        }
                    } else if (0xDC00..=0xDFFF).contains(&unit) {
                        push_wtf8_surrogate(&mut out, unit);
                    } else if let Some(ch) = char::from_u32(u32::from(unit)) {
                        push_char_utf8(&mut out, ch);
                    }
                } else {
                    out.extend_from_slice(b"\\u");
                }
            }
            other => {
                out.push(b'\\');
                out.push(other);
            }
        }

        let Some(rel) = bytes
            .get(pos..)
            .and_then(|rest| memchr::memchr(b'\\', rest))
        else {
            if let Some(tail) = bytes.get(pos..) {
                out.extend_from_slice(tail);
            }
            break;
        };
        slash = pos + rel;
    }

    Cow::Owned(out)
}

fn push_display_escaped(out: &mut String, text: &str) {
    for ch in text.chars() {
        let jc = JsonChar(ch);
        match ch {
            '"' => out.push_str(r#"\""#),
            '\\' => out.push_str(r"\\"),
            _ if jc.is_control() => out.push_str(&jc.escape()),
            _ => out.push(ch),
        }
    }
}

/// Formats a decoded WTF-8 key as a single-line JSON string literal for diagnostics.
#[cold]
#[inline(never)]
pub(crate) fn format_decoded_str(wtf8: &[u8]) -> Box<str> {
    let mut out = String::with_capacity(wtf8.len() + 2);
    out.push('"');
    let mut rest = wtf8;
    while !rest.is_empty() {
        match std::str::from_utf8(rest) {
            Ok(valid) => {
                push_display_escaped(&mut out, valid);
                break;
            }
            Err(err) => {
                let valid_up_to = err.valid_up_to();
                if let Some(prefix) = rest.get(..valid_up_to)
                    && let Ok(valid) = std::str::from_utf8(prefix)
                {
                    push_display_escaped(&mut out, valid);
                }
                let bad = rest.get(valid_up_to..).unwrap_or_default();
                if let Some(&[b0 @ 0xED, b1 @ 0xA0..=0xBF, b2 @ 0x80..=0xBF]) = bad.get(..3) {
                    let unit = (u32::from(b0 & 0x0F) << 12)
                        | (u32::from(b1 & 0x3F) << 6)
                        | u32::from(b2 & 0x3F);
                    let _ = write!(out, "\\u{unit:04X}");
                    rest = bad.get(3..).unwrap_or_default();
                } else {
                    let len = err.error_len().unwrap_or(bad.len());
                    out.push(char::REPLACEMENT_CHARACTER);
                    rest = bad.get(len..).unwrap_or_default();
                }
            }
        }
    }
    out.push('"');
    out.into_boxed_str()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    const LANES: usize = Chunk::LEN;

    /// `len` puts the byte that ends the scan on either side of the simd chunk edges
    #[rstest]
    #[case::closed("\"", true)]
    #[case::escape("\\n\"", true)]
    #[case::unicode_escape("\\u00e9\"", true)]
    #[case::multibyte("é\"", true)]
    #[case::bad_unicode_escape("\\u00g\"", false)]
    #[case::bad_escape("\\x\"", false)]
    #[case::control("\n\"", false)]
    #[case::unterminated_escape("\\", false)]
    #[case::unterminated("", false)]
    fn scan_agrees_with_state_machine(
        #[case] tail: &str,
        #[case] valid: bool,
        #[values(0, LANES - 2, LANES - 1, LANES, 2 * LANES - 1)] len: usize,
    ) {
        let text = format!("\"{}{tail}", "a".repeat(len));
        assert_eq!(find_string_end(&text, 0), valid.then_some(text.len()));
        // the state machine panics if it finds the string valid after all
        assert_eq!(parse_string(&text, 0).is_ok(), valid);
    }

    #[test]
    fn decode_str_borrows_unescaped_strings() {
        let decoded = decode_str("plain_key_é😀");
        assert!(matches!(decoded, Cow::Borrowed(_)));
        assert_eq!(&*decoded, "plain_key_é😀".as_bytes());
    }

    #[rstest]
    #[case::unicode_ascii("a", r"\u0061", r#""a""#)]
    #[case::unicode_case(r"\u00e9", r"\u00E9", r#""é""#)]
    #[case::unicode_literal("é", r"\u00e9", r#""é""#)]
    #[case::solidus("a/b", r"a\/b", r#""a/b""#)]
    #[case::newline(r"a\nb", r"a\u000ab", r#""a\nb""#)]
    #[case::tab(r"a\tb", r"a\u0009b", r#""a\tb""#)]
    #[case::backspace(r"\b", r"\u0008", r#""\b""#)]
    #[case::formfeed(r"\f", r"\u000c", r#""\f""#)]
    #[case::carriage_return(r"\r", r"\u000D", r#""\r""#)]
    #[case::quote(r#"\""#, r"\u0022", r#""\"""#)]
    #[case::backslash(r"\\", r"\u005c", r#""\\""#)]
    #[case::surrogate_pair("😀", r"\uD83D\uDE00", r#""😀""#)]
    #[case::surrogate_pair_lowercase("😀", r"\ud83d\ude00", r#""😀""#)]
    #[case::lone_high_surrogate(r"\uD800", r"\ud800", r#""\uD800""#)]
    #[case::lone_low_surrogate(r"\uDC00", r"\udc00", r#""\uDC00""#)]
    #[case::lone_then_pair(r"\uD800😀", r"\uD800\uD83D\uDE00", r#""\uD800😀""#)]
    fn equivalent_escaped_strings_decode_equally(
        #[case] lhs: &str,
        #[case] rhs: &str,
        #[case] display: &str,
    ) {
        let a = decode_str(lhs);
        let b = decode_str(rhs);
        assert_eq!(a, b);
        assert_eq!(&*format_decoded_str(&a), display);
    }

    #[rstest]
    #[case::distinct_lone_surrogates(r"\uD800", r"\uD801")]
    #[case::lone_surrogate_vs_replacement(r"\uD800", r"\uFFFD")]
    #[case::escaped_backslash_before_u(r"\\u0061", "a")]
    #[case::different_case_keys("a", "A")]
    fn distinct_escaped_strings_do_not_collide(#[case] lhs: &str, #[case] rhs: &str) {
        assert_ne!(decode_str(lhs), decode_str(rhs));
    }
}

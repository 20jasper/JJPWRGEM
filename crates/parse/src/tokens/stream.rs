use core::{iter::Peekable, range::Range};

use crate::{
    ErrorKind, SyntaxOptions,
    error::{ErrorSink, raw},
    tokens::{
        ByteWithContext, BytesWithContext, FALSE, NULL, TRUE, Token, TokenWithContext,
        current_byte_pos,
        lexical::JsonChar,
        number::{
            parse_exponent, parse_mantissa, recover_exponent, recover_mantissa,
            recover_number_prefix,
        },
        string::parse_string,
    },
};

fn skip_whitespace(bytes: &[u8]) -> usize {
    use std::simd::{cmp::SimdPartialEq as _, u8x32};

    let space = u8x32::splat(b' ');
    let horizontal_tab = u8x32::splat(b'\t');
    let line_feed = u8x32::splat(b'\n');
    let carriage_return = u8x32::splat(b'\r');

    let mut i = 0;
    while i + 32 <= bytes.len() {
        let chunk = u8x32::from_slice(&bytes[i..i + 32]);
        let is_whitespace = chunk.simd_eq(space)
            | chunk.simd_eq(horizontal_tab)
            | chunk.simd_eq(line_feed)
            | chunk.simd_eq(carriage_return);
        let whitespace_count = is_whitespace.to_bitmask().trailing_ones() as usize;
        i += whitespace_count;
        if whitespace_count < 32 {
            return i;
        }
    }

    i + bytes[i..]
        .iter()
        .position(|&b| !matches!(b, b' ' | b'\t' | b'\n' | b'\r'))
        .unwrap_or(bytes.len().saturating_sub(i))
}

const LINE_COMMENT_OPEN: &[u8] = b"//";
const BLOCK_COMMENT_OPEN: &[u8] = b"/*";
const BLOCK_COMMENT_CLOSE: &[u8] = b"*/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Comments {
    Reject,
    Skip,
}

fn line_comment_len(rest: &[u8]) -> usize {
    // jsonc[impl line-ending]
    memchr::memchr2(b'\n', b'\r', rest).unwrap_or(rest.len())
}

fn block_comment_len(rest: &[u8]) -> Option<usize> {
    memchr::memmem::find(rest, BLOCK_COMMENT_CLOSE).map(|offset| offset + BLOCK_COMMENT_CLOSE.len())
}

#[derive(Debug)]
struct TokenStreamInner<'source, 'errors> {
    input: &'source str,
    pos: usize,
    comments: Comments,
    sink: &'errors mut ErrorSink<'source>,
}

impl<'source, 'errors> TokenStreamInner<'source, 'errors> {
    fn new_at_range(
        full_source: &'source str,
        range: Range<usize>,
        comments: Comments,
        sink: &'errors mut ErrorSink<'source>,
    ) -> Self {
        Self {
            input: &full_source[..range.end],
            pos: range.start,
            comments,
            sink,
        }
    }

    #[cold]
    #[inline(never)]
    fn recover_lexed(&mut self, error: raw::Error) -> raw::Result<TokenWithContext> {
        let start = self.pos;
        match self.input.as_bytes().get(start) {
            Some(b'0'..=b'9' | b'-') => {
                recover_mantissa(self.input, start, self.sink).map(|(token, pos)| {
                    self.pos = pos;
                    token
                })
            }
            Some(b'+' | b'.') => {
                recover_number_prefix(self.input, start, error, self.sink).map(|(token, pos)| {
                    self.pos = pos;
                    token
                })
            }
            Some(b'e' | b'E') => recover_exponent(self.input, start, self.sink).inspect(|token| {
                self.pos = token.range.end;
            }),
            _ => Err(error),
        }
    }

    #[inline]
    fn peek_byte_with_context(&self) -> Option<ByteWithContext> {
        self.input
            .as_bytes()
            .get(self.pos)
            .copied()
            .map(|byte| (self.pos, byte).into())
    }

    fn bytes_from_pos(&self) -> Peekable<BytesWithContext<'source>> {
        BytesWithContext::new(self.input, self.pos).peekable()
    }

    fn parse_with_bytes<T>(
        &mut self,
        f: impl FnOnce(&'source str, &mut Peekable<BytesWithContext<'source>>) -> raw::Result<T>,
    ) -> raw::Result<T> {
        let mut bytes = self.bytes_from_pos();
        let result = f(self.input, &mut bytes);
        if result.is_ok() {
            self.update_pos_from_bytes(&mut bytes);
        }
        result
    }

    fn update_pos_from_bytes(&mut self, bytes: &mut Peekable<BytesWithContext<'source>>) {
        self.pos = current_byte_pos(bytes, self.input);
    }

    #[inline]
    fn lex_with(
        &mut self,
        lex: impl FnOnce(&str, usize) -> raw::Result<TokenWithContext>,
    ) -> raw::Result<TokenWithContext> {
        let token = lex(self.input, self.pos)?;
        self.pos = token.range.end;
        Ok(token)
    }

    fn unexpected_character<T>(&self) -> raw::Result<T> {
        let unexpected = self.input[self.pos..]
            .chars()
            .next()
            .expect("pos must be in bounds");
        Err(raw::Error::new(
            ErrorKind::UnexpectedCharacter(JsonChar(unexpected)),
            self.pos..self.pos + unexpected.len_utf8(),
        ))
    }

    #[cold]
    #[inline(never)]
    fn consume_comment(&mut self) -> raw::Result<()> {
        match self.input.as_bytes().get(self.pos + 1) {
            Some(b'/') => {
                // jsonc[impl single-line-comment]
                let body = self.pos + LINE_COMMENT_OPEN.len();
                let end = body + line_comment_len(&self.input.as_bytes()[body..]);
                match self.comments {
                    Comments::Skip => {
                        self.pos = end;
                        Ok(())
                    }
                    Comments::Reject => {
                        Err(raw::Error::new(ErrorKind::UnexpectedComment, self.pos..end))
                    }
                }
            }
            Some(b'*') => {
                // jsonc[impl multi-line-comment]
                // jsonc[impl no-nested-comments]
                let body = self.pos + BLOCK_COMMENT_OPEN.len();
                let closed =
                    block_comment_len(&self.input.as_bytes()[body..]).map(|len| body + len);
                match (self.comments, closed) {
                    (Comments::Skip, Some(end)) => {
                        // jsonc[impl comments-ignored]
                        self.pos = end;
                        Ok(())
                    }
                    (Comments::Reject, Some(end)) => {
                        Err(raw::Error::new(ErrorKind::UnexpectedComment, self.pos..end))
                    }
                    (_, None) => Err(raw::Error::new(
                        ErrorKind::UnterminatedComment,
                        self.pos..self.input.len(),
                    )),
                }
            }
            _ => self.unexpected_character(),
        }
    }

    fn consume_whitespace(&mut self) {
        let Some(ByteWithContext(_, byte)) = self.peek_byte_with_context() else {
            return;
        };
        if !byte.is_whitespace() {
            return;
        }

        self.pos += skip_whitespace(&self.input.as_bytes()[self.pos..]);
    }
}

impl Iterator for TokenStreamInner<'_, '_> {
    type Item = raw::Result<TokenWithContext>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            self.consume_whitespace();
            let ctx = self.peek_byte_with_context()?;

            if let Some(tok) = ctx.as_token_with_context() {
                self.pos = ctx.range().end;
                return Some(Ok(tok));
            }

            let token = match ctx.as_byte() {
                b'"' => self.lex_with(parse_string),
                b'0'..=b'9' | b'-' => match self.lex_with(parse_mantissa) {
                    Ok(token) => Ok(token),
                    Err(err) => self.recover_lexed(err),
                },
                b'e' | b'E' => {
                    match self.parse_with_bytes(|input, bytes| {
                        bytes.next();
                        parse_exponent(input, ctx.range(), bytes)
                    }) {
                        Ok(Some(tok)) => Ok(tok),
                        Ok(None) => continue,
                        Err(err) => self.recover_lexed(err),
                    }
                }
                b'n' | b't' | b'f' => {
                    let (expected, token) = match ctx.as_byte() {
                        b'n' => (NULL, Token::Null),
                        b't' => (TRUE, Token::True),
                        b'f' => (FALSE, Token::False),
                        _ => unreachable!("matched above"),
                    };
                    let end = self.pos + expected.len();
                    if self.input.as_bytes().get(self.pos..end) == Some(expected.as_bytes()) {
                        self.pos = end;
                        Ok(TokenWithContext::new(token, ctx.0..end))
                    } else {
                        self.unexpected_character()
                    }
                }
                b'/' => match self.consume_comment() {
                    Ok(()) => continue,
                    Err(err) => Err(err),
                },
                b'+' | b'.' => {
                    let err = self
                        .unexpected_character::<()>()
                        .expect_err("always an error");
                    self.recover_lexed(err)
                }
                _ => self.unexpected_character(),
            };

            return Some(token);
        }
    }
}

#[derive(Debug)]
pub struct TokenStream<'source, 'errors> {
    inner: TokenStreamInner<'source, 'errors>,
    cached: Option<TokenWithContext>,
}

impl<'source, 'errors> TokenStream<'source, 'errors> {
    pub(crate) fn new_at_range(
        full_source: &'source str,
        range: Range<usize>,
        options: SyntaxOptions,
        sink: &'errors mut ErrorSink<'source>,
    ) -> Self {
        let comments = if options.comments {
            Comments::Skip
        } else {
            Comments::Reject
        };
        Self {
            inner: TokenStreamInner::new_at_range(full_source, range, comments, sink),
            cached: None,
        }
    }

    #[inline]
    pub(crate) fn push_error(&mut self, error: raw::Error) {
        self.inner.sink.push(error);
    }

    #[inline]
    pub(crate) fn unread(&mut self, token: TokenWithContext) {
        debug_assert!(self.cached.is_none(), "only the last token can be put back");
        self.cached = Some(token);
    }

    pub fn new(
        s: &'source str,
        options: SyntaxOptions,
        sink: &'errors mut ErrorSink<'source>,
    ) -> Self {
        Self::new_at_range(s, 0..s.len(), options, sink)
    }

    #[inline]
    pub(crate) fn pos(&self) -> usize {
        self.inner.pos
    }

    #[inline]
    pub fn peek_token(&mut self) -> raw::Result<Option<&TokenWithContext>> {
        if self.cached.is_none() {
            match self.inner.next() {
                Some(Ok(token)) => self.cached = Some(token),
                Some(Err(err)) => return Err(err),
                None => return Ok(None),
            }
        }

        Ok(self.cached.as_ref())
    }

    #[inline]
    pub fn next_token(&mut self) -> raw::Result<Option<TokenWithContext>> {
        if let Some(token) = self.cached.take() {
            Ok(Some(token))
        } else {
            self.next().transpose()
        }
    }
}

impl Iterator for TokenStream<'_, '_> {
    type Item = raw::Result<TokenWithContext>;

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next()
    }
}

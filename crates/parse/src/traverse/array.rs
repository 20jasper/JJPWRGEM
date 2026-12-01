use core::range::Range;

use crate::{
    SyntaxOptions,
    error::{
        ErrorKind,
        raw::{self, CommaKind, Repair},
    },
    tokens::{Token, TokenStream, TokenWithContext, byte_range},
    traverse::{Close, Visitor, parse_tokens_at_depth, punctuation_at},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArrayRecovery {
    MissingComma {
        found: TokenWithContext,
        at: usize,
    },
    ExtraComma {
        comma: Range<usize>,
        kind: CommaKind,
    },
    TrailingComma {
        comma: usize,
    },
    MissingClose {
        at: usize,
    },
    ClosedByTrailingComma {
        comma: usize,
    },
}

impl ArrayRecovery {
    fn repair(&self) -> Repair {
        match *self {
            ArrayRecovery::MissingComma { at, .. } => Repair::InsertArrayComma { at },
            ArrayRecovery::ExtraComma { comma, kind } => Repair::RemoveComma { span: comma, kind },
            ArrayRecovery::TrailingComma { comma } => Repair::RemoveComma {
                span: byte_range(comma),
                kind: CommaKind::Trailing,
            },
            ArrayRecovery::MissingClose { at } => Repair::InsertClose { at, closer: ']' },
            ArrayRecovery::ClosedByTrailingComma { comma } => Repair::CloseTrailingComma {
                span: byte_range(comma),
                closer: ']',
            },
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
enum ArrayState {
    ValueOrEnd,
    Value,
    CommaOrEnd,
    End,
}

impl ArrayState {
    fn process(
        self,
        found: Option<TokenWithContext>,
        options: SyntaxOptions,
    ) -> Option<(Self, TokenWithContext)> {
        let ctx = found?;
        let next = ctx.token;
        let state = match self {
            ArrayState::ValueOrEnd if next == Token::ClosedSquareBracket => ArrayState::End,
            ArrayState::ValueOrEnd | ArrayState::Value if next.is_start_of_value() => {
                ArrayState::CommaOrEnd
            }
            // jsonc[impl trailing-commas]
            ArrayState::Value if next == Token::ClosedSquareBracket && options.trailing_commas => {
                ArrayState::End
            }
            ArrayState::CommaOrEnd => match next {
                Token::ClosedSquareBracket => ArrayState::End,
                Token::Comma => ArrayState::Value,
                _ => return None,
            },
            _ => return None,
        };
        Some((state, ctx))
    }

    fn recover(
        self,
        found: Option<TokenWithContext>,
        options: SyntaxOptions,
        delim: usize,
        insert_at: usize,
    ) -> Option<ArrayRecovery> {
        let recovery = match (self, found) {
            (ArrayState::CommaOrEnd, Some(ctx)) if ctx.token.is_start_of_value() => {
                ArrayRecovery::MissingComma {
                    found: ctx,
                    at: insert_at,
                }
            }
            (ArrayState::Value, Some(ctx)) if ctx.token == Token::Comma => {
                ArrayRecovery::ExtraComma {
                    comma: ctx.range,
                    kind: CommaKind::Extra,
                }
            }
            (ArrayState::ValueOrEnd, Some(ctx)) if ctx.token == Token::Comma => {
                ArrayRecovery::ExtraComma {
                    comma: ctx.range,
                    kind: CommaKind::Leading,
                }
            }
            (ArrayState::Value, Some(ctx))
                if ctx.token == Token::ClosedSquareBracket && !options.trailing_commas =>
            {
                ArrayRecovery::TrailingComma { comma: delim }
            }
            (ArrayState::ValueOrEnd | ArrayState::CommaOrEnd, None) => {
                ArrayRecovery::MissingClose { at: insert_at }
            }
            (ArrayState::Value, None) => ArrayRecovery::ClosedByTrailingComma { comma: delim },
            _ => return None,
        };
        Some(recovery)
    }
}

fn open_ctx(open_start: usize) -> TokenWithContext {
    TokenWithContext::new(Token::OpenSquareBracket, byte_range(open_start))
}

fn array_error(
    state: ArrayState,
    text: &str,
    open_start: usize,
    delim: usize,
    prev_item_end: Option<usize>,
    found: Option<TokenWithContext>,
) -> raw::Error {
    raw::Error::from_maybe_token_with_context(
        |tok| match state {
            ArrayState::Value => ErrorKind::ExpectedValue(Some(punctuation_at(text, delim)), tok),
            _ => ErrorKind::expected_entry_or_closed_delimiter(
                open_ctx(open_start),
                tok,
                prev_item_end,
            )
            .expect("array should open with a square bracket"),
        },
        found,
        text,
    )
}

#[cold]
#[inline(never)]
fn array_recovery(
    state: ArrayState,
    found: Option<TokenWithContext>,
    options: SyntaxOptions,
    text: &str,
    open_start: usize,
    delim: usize,
    prev_item_end: Option<usize>,
) -> raw::Result<(raw::Error, ArrayRecovery)> {
    let error = array_error(state, text, open_start, delim, prev_item_end, found);
    let insert_at = prev_item_end.unwrap_or(open_start + 1);
    let Some(recovery) = state.recover(found, options, delim, insert_at) else {
        return Err(error);
    };
    Ok((error.with_repair(recovery.repair()), recovery))
}

#[derive(Debug, Clone, Copy)]
struct ArrayCursor {
    state: ArrayState,
    delim: usize,
    prev_item_end: Option<usize>,
}

/// Parses items until the array closes. Without `TOLERANT`, stops at the
/// first unexpected token and returns where it stopped, so the happy-path
/// loop has no recovery edges.
#[inline(always)]
#[expect(
    clippy::inline_always,
    reason = "both loops must be specialized in place so the fast one has no recovery paths"
)]
fn array_items<'a, const TOLERANT: bool>(
    tokens: &mut TokenStream<'a>,
    options: SyntaxOptions,
    text: &'a str,
    depth: usize,
    visitor: &mut impl Visitor<'a>,
    open_start: usize,
    cursor: ArrayCursor,
) -> raw::Result<Result<Close, ArrayCursor>> {
    let ArrayCursor {
        mut state,
        mut delim,
        mut prev_item_end,
    } = cursor;
    loop {
        let peeked = tokens.peek_token()?.copied();
        let Some((next, ctx)) = state.process(peeked, options) else {
            if !TOLERANT {
                return Ok(Err(ArrayCursor {
                    state,
                    delim,
                    prev_item_end,
                }));
            }
            let (error, recovery) = array_recovery(
                state,
                peeked,
                options,
                text,
                open_start,
                delim,
                prev_item_end,
            )?;
            tokens.recover(error);
            match recovery {
                ArrayRecovery::MissingComma { found, .. } => {
                    delim = found.range.start;
                    state = ArrayState::Value;
                }
                ArrayRecovery::ExtraComma { .. } => {
                    tokens.next_token()?;
                }
                ArrayRecovery::TrailingComma { .. } => state = ArrayState::CommaOrEnd,
                ArrayRecovery::MissingClose { .. }
                | ArrayRecovery::ClosedByTrailingComma { .. } => {
                    return Ok(Ok(Close::Missing { at: tokens.pos() }));
                }
            }
            continue;
        };
        match next {
            ArrayState::End => {
                tokens.next_token()?;
                return Ok(Ok(Close::Bracket(ctx.range)));
            }
            ArrayState::Value | ArrayState::ValueOrEnd => {
                tokens.next_token()?;
                delim = ctx.range.start;
            }
            ArrayState::CommaOrEnd => {
                if delim != open_start {
                    visitor.on_item_delim();
                }
                let item = parse_tokens_at_depth(tokens, options, text, false, visitor, depth + 1)?;
                prev_item_end = Some(item.end);
            }
        }
        state = next;
    }
}

#[cold]
#[inline(never)]
fn array_items_tolerant<'a>(
    tokens: &mut TokenStream<'a>,
    options: SyntaxOptions,
    text: &'a str,
    depth: usize,
    visitor: &mut impl Visitor<'a>,
    open_start: usize,
    cursor: ArrayCursor,
) -> raw::Result<Close> {
    match array_items::<true>(tokens, options, text, depth, visitor, open_start, cursor)? {
        Ok(close) => Ok(close),
        Err(_) => unreachable!("the tolerant loop recovers instead of stopping"),
    }
}

pub fn parse_array<'a>(
    tokens: &mut TokenStream<'a>,
    options: SyntaxOptions,
    text: &'a str,
    depth: usize,
    visitor: &mut impl Visitor<'a>,
) -> raw::Result<Range<usize>> {
    // unreachable, but using an unreachable macro is ~10% slower due to worse codegen. Why? That's a great question
    let maybe_token = tokens.next_token()?;
    let Some(TokenWithContext {
        token: Token::OpenSquareBracket,
        range: open_range,
    }) = maybe_token
    else {
        return Err(raw::Error::from_maybe_token_with_context(
            |tok| ErrorKind::ExpectedOpenBrace {
                expected: '['.into(),
                context: None,
                found: tok,
            },
            maybe_token,
            text,
        ));
    };
    visitor.on_array_open(open_range);
    let open_start = open_range.start;

    let cursor = ArrayCursor {
        state: ArrayState::ValueOrEnd,
        delim: open_start,
        prev_item_end: None,
    };
    let close =
        match array_items::<false>(tokens, options, text, depth, visitor, open_start, cursor)? {
            Ok(close) => close,
            Err(cursor) => {
                array_items_tolerant(tokens, options, text, depth, visitor, open_start, cursor)?
            }
        };
    visitor.on_array_close(close);

    Ok(open_start..tokens.pos())
}

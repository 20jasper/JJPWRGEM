use core::{ops::ControlFlow, range::Range};

use crate::{
    SyntaxOptions,
    error::{
        ErrorKind,
        raw::{self, CommaKind, Removal, Repair},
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
        found: TokenWithContext,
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
            ArrayRecovery::ExtraComma { comma, kind } => Repair::Remove {
                span: comma,
                what: Removal::Comma(kind),
            },
            ArrayRecovery::TrailingComma { comma, .. } => Repair::Remove {
                span: byte_range(comma),
                what: Removal::Comma(CommaKind::Trailing),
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
                ArrayRecovery::TrailingComma {
                    found: ctx,
                    comma: delim,
                }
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
    let insert_at = prev_item_end.unwrap_or(open_start + 1);
    let Some(recovery) = state.recover(found, options, delim, insert_at) else {
        return Err(array_error(
            state,
            text,
            open_start,
            delim,
            prev_item_end,
            found,
        ));
    };
    let error = match recovery {
        ArrayRecovery::TrailingComma { found, comma } => raw::Error::trailing_comma(comma, found),
        _ => array_error(state, text, open_start, delim, prev_item_end, found),
    };
    Ok((error.with_repair(recovery.repair()), recovery))
}

#[derive(Debug, Clone, Copy)]
struct ArrayCursor {
    state: ArrayState,
    delim: usize,
    prev_item_end: Option<usize>,
}

#[cold]
#[inline(never)]
fn recover_array(
    tokens: &mut TokenStream<'_, '_>,
    options: SyntaxOptions,
    text: &str,
    open_start: usize,
    cursor: ArrayCursor,
) -> raw::Result<ControlFlow<Close, ArrayCursor>> {
    let ArrayCursor {
        state,
        delim,
        prev_item_end,
    } = cursor;
    let peeked = tokens.peek_token()?.copied();
    let (error, recovery) = array_recovery(
        state,
        peeked,
        options,
        text,
        open_start,
        delim,
        prev_item_end,
    )?;
    tokens.push_error(error);
    let state = match recovery {
        ArrayRecovery::MissingComma { found, .. } => {
            return Ok(ControlFlow::Continue(ArrayCursor {
                state: ArrayState::Value,
                delim: found.range.start,
                prev_item_end,
            }));
        }
        ArrayRecovery::ExtraComma { .. } => {
            tokens.next_token()?;
            state
        }
        ArrayRecovery::TrailingComma { .. } => ArrayState::CommaOrEnd,
        ArrayRecovery::MissingClose { .. } | ArrayRecovery::ClosedByTrailingComma { .. } => {
            return Ok(ControlFlow::Break(Close::Missing { at: tokens.pos() }));
        }
    };
    Ok(ControlFlow::Continue(ArrayCursor {
        state,
        delim,
        prev_item_end,
    }))
}

#[inline]
fn items<'a>(
    tokens: &mut TokenStream<'a, '_>,
    options: SyntaxOptions,
    text: &'a str,
    depth: usize,
    visitor: &mut impl Visitor<'a>,
    open_start: usize,
    cursor: ArrayCursor,
) -> raw::Result<ControlFlow<Close, ArrayCursor>> {
    let ArrayCursor {
        mut state,
        mut delim,
        mut prev_item_end,
    } = cursor;
    loop {
        let peeked = tokens.peek_token()?.copied();
        let Some((next, ctx)) = state.process(peeked, options) else {
            return Ok(ControlFlow::Continue(ArrayCursor {
                state,
                delim,
                prev_item_end,
            }));
        };
        match next {
            ArrayState::End => {
                tokens.next_token()?;
                return Ok(ControlFlow::Break(Close::Bracket(ctx.range)));
            }
            ArrayState::Value | ArrayState::ValueOrEnd => {
                tokens.next_token()?;
                delim = ctx.range.start;
            }
            ArrayState::CommaOrEnd => {
                if delim != open_start {
                    visitor.on_item_delim();
                }
                let item = parse_tokens_at_depth(tokens, options, text, visitor, depth + 1)?;
                prev_item_end = Some(item.end);
            }
        }
        state = next;
    }
}

pub fn parse_array<'a>(
    tokens: &mut TokenStream<'a, '_>,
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

    let mut cursor = ArrayCursor {
        state: ArrayState::ValueOrEnd,
        delim: open_start,
        prev_item_end: None,
    };
    let close = loop {
        let stopped = match items(tokens, options, text, depth, visitor, open_start, cursor)? {
            ControlFlow::Break(close) => break close,
            ControlFlow::Continue(stopped) => stopped,
        };
        cursor = match recover_array(tokens, options, text, open_start, stopped)? {
            ControlFlow::Break(close) => break close,
            ControlFlow::Continue(next) => next,
        };
    };
    visitor.on_array_close(close);

    Ok(open_start..tokens.pos())
}

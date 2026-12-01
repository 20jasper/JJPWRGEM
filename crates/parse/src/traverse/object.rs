use core::range::Range;

use crate::{
    ErrorKind, SyntaxOptions,
    error::raw::{self, CommaKind, Repair},
    tokens::{Token, TokenStream, TokenWithContext, byte_range},
    traverse::{Close, Visitor, parse_tokens_at_depth, punctuation_at},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ObjectRecovery {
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
    MissingColon {
        found: TokenWithContext,
        at: usize,
    },
    MissingClose {
        at: usize,
    },
    ClosedByTrailingComma {
        comma: usize,
    },
}

impl ObjectRecovery {
    fn repair(&self) -> Repair {
        match *self {
            ObjectRecovery::MissingComma { found, at } => Repair::InsertObjectComma {
                at,
                key: found.range,
            },
            ObjectRecovery::ExtraComma { comma, kind } => Repair::RemoveComma { span: comma, kind },
            ObjectRecovery::TrailingComma { comma, .. } => Repair::RemoveComma {
                span: byte_range(comma),
                kind: CommaKind::Trailing,
            },
            ObjectRecovery::MissingColon { at, .. } => Repair::InsertColon { at },
            ObjectRecovery::MissingClose { at } => Repair::InsertClose { at, closer: '}' },
            ObjectRecovery::ClosedByTrailingComma { comma } => Repair::CloseTrailingComma {
                span: byte_range(comma),
                closer: '}',
            },
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
enum ObjectState {
    KeyOrEnd,
    CommaOrEnd,
    Key,
    Colon,
    Value,
    End,
}

struct ObjectOffsets {
    open_start: usize,
    delim: usize,
    key: Range<usize>,
    last_pair: Range<usize>,
}

fn open_ctx(open_start: usize) -> TokenWithContext {
    TokenWithContext::new(Token::OpenCurlyBrace, byte_range(open_start))
}

impl ObjectState {
    fn process(
        self,
        found: Option<TokenWithContext>,
        options: SyntaxOptions,
    ) -> Option<(Self, TokenWithContext)> {
        let ctx = found?;
        let next = ctx.token;
        let state = match self {
            ObjectState::KeyOrEnd | ObjectState::CommaOrEnd if next == Token::ClosedCurlyBrace => {
                ObjectState::End
            }
            ObjectState::KeyOrEnd | ObjectState::Key if next == Token::String => ObjectState::Colon,
            // jsonc[impl trailing-commas]
            ObjectState::Key if next == Token::ClosedCurlyBrace && options.trailing_commas => {
                ObjectState::End
            }
            ObjectState::CommaOrEnd if next == Token::Comma => ObjectState::Key,
            ObjectState::Colon if next == Token::Colon => ObjectState::Value,
            ObjectState::Value if next.is_start_of_value() => ObjectState::CommaOrEnd,
            _ => return None,
        };
        Some((state, ctx))
    }

    fn recover(
        self,
        found: Option<TokenWithContext>,
        options: SyntaxOptions,
        offsets: &ObjectOffsets,
    ) -> Option<ObjectRecovery> {
        let recovery = match (self, found) {
            (ObjectState::CommaOrEnd, Some(ctx)) if ctx.token == Token::String => {
                ObjectRecovery::MissingComma {
                    found: ctx,
                    at: offsets.last_pair.end,
                }
            }
            (ObjectState::Key, Some(ctx)) if ctx.token == Token::Comma => {
                ObjectRecovery::ExtraComma {
                    comma: ctx.range,
                    kind: CommaKind::Extra,
                }
            }
            (ObjectState::KeyOrEnd, Some(ctx)) if ctx.token == Token::Comma => {
                ObjectRecovery::ExtraComma {
                    comma: ctx.range,
                    kind: CommaKind::Leading,
                }
            }
            (ObjectState::Key, Some(ctx))
                if ctx.token == Token::ClosedCurlyBrace && !options.trailing_commas =>
            {
                ObjectRecovery::TrailingComma {
                    found: ctx,
                    comma: offsets.delim,
                }
            }
            (ObjectState::Colon, Some(ctx)) if ctx.token.is_start_of_value() => {
                ObjectRecovery::MissingColon {
                    found: ctx,
                    at: offsets.key.end,
                }
            }
            (ObjectState::KeyOrEnd | ObjectState::CommaOrEnd, None) => {
                ObjectRecovery::MissingClose {
                    at: offsets.last_pair.end,
                }
            }
            (ObjectState::Key, None) => ObjectRecovery::ClosedByTrailingComma {
                comma: offsets.delim,
            },
            _ => return None,
        };
        Some(recovery)
    }
}

fn object_error(
    state: ObjectState,
    text: &str,
    offsets: &ObjectOffsets,
    found: Option<TokenWithContext>,
) -> raw::Error {
    let open = open_ctx(offsets.open_start);
    raw::Error::from_maybe_token_with_context(
        |tok| match state {
            ObjectState::KeyOrEnd => ErrorKind::expected_entry_or_closed_delimiter(open, tok, None)
                .expect("object should open with a curly brace"),
            ObjectState::CommaOrEnd => ErrorKind::ExpectedCommaOrClosedCurlyBrace {
                range: offsets.last_pair,
                open_ctx: open,
                found: tok,
            },
            ObjectState::Key => ErrorKind::ExpectedKey(punctuation_at(text, offsets.delim), tok),
            ObjectState::Colon => {
                ErrorKind::ExpectedColon(TokenWithContext::new(Token::String, offsets.key), tok)
            }
            ObjectState::Value => {
                ErrorKind::ExpectedValue(Some(punctuation_at(text, offsets.last_pair.start)), tok)
            }
            ObjectState::End => unreachable!("an object is done once it ends"),
        },
        found,
        text,
    )
}

#[cold]
#[inline(never)]
fn object_recovery(
    state: ObjectState,
    found_token: Option<Token>,
    found_range: Range<usize>,
    options: SyntaxOptions,
    text: &str,
    offsets: &ObjectOffsets,
) -> raw::Result<(raw::Error, ObjectRecovery)> {
    let found = found_token.map(|token| TokenWithContext::new(token, found_range));
    let error = object_error(state, text, offsets, found);
    let Some(recovery) = state.recover(found, options, offsets) else {
        return Err(error);
    };
    Ok((error.with_repair(recovery.repair()), recovery))
}

struct ObjectCursor {
    state: ObjectState,
    offsets: ObjectOffsets,
    pending: Option<TokenWithContext>,
}

/// Parses entries until the object closes. Without `TOLERANT`, stops at the
/// first unexpected token and returns where it stopped, so the happy-path
/// loop has no recovery edges.
#[inline(always)]
#[expect(
    clippy::inline_always,
    reason = "both loops must be specialized in place so the fast one has no recovery paths"
)]
fn object_entries<'a, const TOLERANT: bool>(
    tokens: &mut TokenStream<'a>,
    options: SyntaxOptions,
    text: &'a str,
    depth: usize,
    visitor: &mut impl Visitor<'a>,
    cursor: ObjectCursor,
) -> raw::Result<Result<Close, ObjectCursor>> {
    let ObjectCursor {
        mut state,
        mut offsets,
        mut pending,
    } = cursor;
    loop {
        let peeks = matches!(state, ObjectState::Colon | ObjectState::Value);
        let found = match pending.take() {
            Some(ctx) => Some(ctx),
            None if peeks => tokens.peek_token()?.copied(),
            None => tokens.next_token()?,
        };
        let Some((next, ctx)) = state.process(found, options) else {
            if !TOLERANT {
                // A peeked token is still in the stream; a consumed one must
                // be handed over.
                return Ok(Err(ObjectCursor {
                    state,
                    offsets,
                    pending: if peeks { None } else { found },
                }));
            }
            let (found_token, found_range) =
                found.map_or((None, 0..0), |f| (Some(f.token), f.range));
            let (error, recovery) =
                object_recovery(state, found_token, found_range, options, text, &offsets)?;
            tokens.recover(error);
            match recovery {
                ObjectRecovery::MissingComma { found, .. } => {
                    offsets.delim = found.range.start;
                    state = ObjectState::Key;
                    pending = Some(found);
                }
                ObjectRecovery::ExtraComma { .. } => {}
                ObjectRecovery::TrailingComma { found, .. } => {
                    state = ObjectState::CommaOrEnd;
                    pending = Some(found);
                }
                ObjectRecovery::MissingColon { found, .. } => {
                    visitor.on_object_key_val_delim();
                    offsets.last_pair = found.range;
                    state = ObjectState::Value;
                }
                ObjectRecovery::MissingClose { .. }
                | ObjectRecovery::ClosedByTrailingComma { .. } => {
                    return Ok(Ok(Close::Missing { at: tokens.pos() }));
                }
            }
            continue;
        };
        match next {
            ObjectState::End => return Ok(Ok(Close::Bracket(ctx.range))),
            ObjectState::Key | ObjectState::KeyOrEnd => {
                offsets.delim = ctx.range.start;
            }
            ObjectState::Colon => {
                if offsets.delim != offsets.open_start {
                    visitor.on_item_delim();
                }
                let body = ctx.content_range();
                visitor.on_object_key(body, &text[body]);
                offsets.key = ctx.range;
            }
            ObjectState::Value => {
                tokens.next_token()?;
                visitor.on_object_key_val_delim();
                offsets.last_pair = ctx.range;
            }
            ObjectState::CommaOrEnd => {
                let value_range =
                    parse_tokens_at_depth(tokens, options, text, false, visitor, depth + 1)?;
                offsets.last_pair = offsets.last_pair.start..value_range.end;
            }
        }
        state = next;
    }
}

#[cold]
#[inline(never)]
fn object_entries_tolerant<'a>(
    tokens: &mut TokenStream<'a>,
    options: SyntaxOptions,
    text: &'a str,
    depth: usize,
    visitor: &mut impl Visitor<'a>,
    cursor: ObjectCursor,
) -> raw::Result<Close> {
    match object_entries::<true>(tokens, options, text, depth, visitor, cursor)? {
        Ok(close) => Ok(close),
        Err(_) => unreachable!("the tolerant loop recovers instead of stopping"),
    }
}

pub fn parse_object<'a>(
    tokens: &mut TokenStream<'a>,
    options: SyntaxOptions,
    text: &'a str,
    depth: usize,
    visitor: &mut impl Visitor<'a>,
) -> raw::Result<Range<usize>> {
    let Some(TokenWithContext {
        token: Token::OpenCurlyBrace,
        range: open_range,
    }) = tokens.next_token()?
    else {
        unreachable!("callers only parse an object after seeing its `{{`");
    };
    visitor.on_object_open(open_range);
    let open_start = open_range.start;

    let cursor = ObjectCursor {
        state: ObjectState::KeyOrEnd,
        offsets: ObjectOffsets {
            open_start,
            delim: open_start,
            key: open_start..open_start,
            last_pair: open_range,
        },
        pending: None,
    };
    let close = match object_entries::<false>(tokens, options, text, depth, visitor, cursor)? {
        Ok(close) => close,
        Err(cursor) => object_entries_tolerant(tokens, options, text, depth, visitor, cursor)?,
    };
    visitor.on_object_close(close);

    Ok(open_start..tokens.pos())
}

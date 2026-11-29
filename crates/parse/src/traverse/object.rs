use core::range::Range;

use crate::{
    ErrorKind, SyntaxOptions,
    error::raw::{self, CommaKind, Repair},
    tokens::{Token, TokenStream, TokenWithContext, byte_range},
    traverse::{Close, Recover, Visitor, parse_tokens_at_depth, punctuation_at},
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
        after_pair: bool,
    },
    ClosedByTrailingComma {
        comma: usize,
    },
}

impl ObjectRecovery {
    fn repair(&self) -> Repair {
        match *self {
            ObjectRecovery::MissingComma { at, .. } => Repair::InsertObjectComma { at },
            ObjectRecovery::ExtraComma { comma, kind } => Repair::RemoveComma { span: comma, kind },
            ObjectRecovery::TrailingComma { comma, .. } => Repair::RemoveComma {
                span: byte_range(comma),
                kind: CommaKind::Trailing,
            },
            ObjectRecovery::MissingColon { at, .. } => Repair::InsertColon { at },
            ObjectRecovery::MissingClose { at, after_pair } => Repair::InsertClose {
                at,
                closer: '}',
                after_pair,
            },
            ObjectRecovery::ClosedByTrailingComma { comma } => Repair::CloseTrailingComma {
                span: byte_range(comma),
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
        last_end: usize,
    ) -> Option<ObjectRecovery> {
        let recovery = match (self, found) {
            (ObjectState::CommaOrEnd, Some(ctx)) if ctx.token == Token::String => {
                ObjectRecovery::MissingComma {
                    found: ctx,
                    at: last_end,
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
            (ObjectState::KeyOrEnd, None) => ObjectRecovery::MissingClose {
                at: last_end,
                after_pair: false,
            },
            (ObjectState::CommaOrEnd, None) => ObjectRecovery::MissingClose {
                at: last_end,
                after_pair: true,
            },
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

pub fn parse_object<'a>(
    tokens: &mut TokenStream<'a>,
    options: SyntaxOptions,
    text: &'a str,
    depth: usize,
    visitor: &mut impl Visitor<'a>,
    sink: &mut impl Recover,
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

    let mut offsets = ObjectOffsets {
        open_start,
        delim: open_start,
        key: open_start..open_start,
        last_pair: open_start..open_start,
    };
    let mut last_end = open_range.end;
    let mut state = ObjectState::KeyOrEnd;
    let mut pending = None;
    while state != ObjectState::End {
        let found = match pending.take() {
            Some(ctx) => Some(ctx),
            None if matches!(state, ObjectState::Colon | ObjectState::Value) => {
                tokens.peek_token()?.copied()
            }
            None => tokens.next_token()?,
        };
        let Some((next, ctx)) = state.process(found, options) else {
            let error = object_error(state, text, &offsets, found);
            let Some(recovery) = state.recover(found, options, &offsets, last_end) else {
                return Err(error);
            };
            sink.recover(error.with_repair(recovery.repair()))?;
            match recovery {
                ObjectRecovery::MissingComma { found, .. } => {
                    offsets.delim = found.range.start;
                    state = ObjectState::Key;
                    pending = Some(found);
                }
                ObjectRecovery::ExtraComma { comma, .. } => last_end = comma.end,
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
                    let at = tokens.pos();
                    visitor.on_object_close(Close::Missing { at });
                    return Ok(open_start..at);
                }
            }
            continue;
        };
        match next {
            ObjectState::End => visitor.on_object_close(Close::Bracket(ctx.range)),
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
                    parse_tokens_at_depth(tokens, options, text, false, visitor, sink, depth + 1)?;
                offsets.last_pair = offsets.last_pair.start..value_range.end;
                last_end = value_range.end;
            }
        }
        state = next;
    }

    Ok(open_start..tokens.pos())
}

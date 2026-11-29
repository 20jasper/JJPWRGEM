use core::range::Range;

use crate::{
    SyntaxOptions,
    error::{ErrorKind, raw},
    tokens::{Token, TokenStream, TokenWithContext, byte_range},
    traverse::{Recover, Visitor, parse_tokens_at_depth, punctuation_at},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArrayRecovery {
    Missing(TokenWithContext),
    Extra,
    Trailing,
    MissingClose,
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
    ) -> Option<ArrayRecovery> {
        let recovery = match (self, found) {
            (ArrayState::CommaOrEnd, Some(ctx)) if ctx.token.is_start_of_value() => {
                ArrayRecovery::Missing(ctx)
            }
            (ArrayState::Value | ArrayState::ValueOrEnd, Some(ctx))
                if ctx.token == Token::Comma =>
            {
                ArrayRecovery::Extra
            }
            (ArrayState::Value, Some(ctx))
                if ctx.token == Token::ClosedSquareBracket && !options.trailing_commas =>
            {
                ArrayRecovery::Trailing
            }
            (ArrayState::ValueOrEnd | ArrayState::CommaOrEnd, None) => ArrayRecovery::MissingClose,
            (ArrayState::Value, None) if options.trailing_commas => ArrayRecovery::MissingClose,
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

pub fn parse_array<'a>(
    tokens: &mut TokenStream<'a>,
    options: SyntaxOptions,
    text: &'a str,
    depth: usize,
    visitor: &mut impl Visitor<'a>,
    sink: &mut impl Recover,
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

    let mut delim = open_start;
    let mut prev_item_end = None;
    let mut state = ArrayState::ValueOrEnd;
    while state != ArrayState::End {
        let peeked = tokens.peek_token()?.copied();
        let Some((next, ctx)) = state.process(peeked, options) else {
            let error = array_error(state, text, open_start, delim, prev_item_end, peeked);
            let Some(recovery) = state.recover(peeked, options) else {
                return Err(error);
            };
            sink.recover(error)?;
            match recovery {
                ArrayRecovery::Missing(ctx) => {
                    delim = ctx.range.start;
                    state = ArrayState::Value;
                }
                ArrayRecovery::Extra => {
                    tokens.next_token()?;
                }
                ArrayRecovery::Trailing => state = ArrayState::CommaOrEnd,
                ArrayRecovery::MissingClose => {
                    let end = tokens.pos();
                    visitor.on_array_close(end..end);
                    state = ArrayState::End;
                }
            }
            continue;
        };
        match next {
            ArrayState::End => {
                tokens.next_token()?;
                visitor.on_array_close(ctx.range);
            }
            ArrayState::Value | ArrayState::ValueOrEnd => {
                tokens.next_token()?;
                delim = ctx.range.start;
            }
            ArrayState::CommaOrEnd => {
                if delim != open_start {
                    visitor.on_item_delim();
                }
                let item =
                    parse_tokens_at_depth(tokens, options, text, false, visitor, sink, depth + 1)?;
                prev_item_end = Some(item.end);
            }
        }
        state = next;
    }

    // the cursor sits right after the closing `]`
    Ok(open_start..tokens.pos())
}

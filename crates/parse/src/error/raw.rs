use core::range::Range;
use std::sync::Arc;

use super::{Error, ErrorInner, ErrorKind};
use crate::tokens::{
    CharWithContext, ErrorToken, JsonCharOption, TokenOption, TokenWithContext,
    lexical::trim_end_whitespace,
};

pub(crate) const STDIN: &str = "stdin";

pub(crate) type RawResult<T> = std::result::Result<T, RawError>;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct RawError(Box<RawErrorInner>);

#[derive(Debug, PartialEq, Eq, Clone)]
struct RawErrorInner {
    kind: ErrorKind,
    range: Range<usize>,
}

impl RawError {
    pub(crate) fn new(kind: ErrorKind, range: Range<usize>) -> Self {
        Self(Box::new(RawErrorInner { kind, range }))
    }

    pub(crate) fn from_unterminated(kind: ErrorKind, text: &str) -> Self {
        let trimmed = trim_end_whitespace(text);
        let last_char_start = trimmed.char_indices().next_back().map_or(0, |(i, _)| i);
        Self::new(kind, last_char_start..trimmed.len())
    }

    pub(crate) fn from_maybe_token_with_context<F>(
        f: F,
        maybe_token: Option<TokenWithContext>,
        text: &str,
    ) -> Self
    where
        F: Fn(TokenOption) -> ErrorKind,
    {
        if let Some(twc) = maybe_token {
            Self::new(
                f(TokenOption(Some(ErrorToken::new(
                    twc.token, twc.range, text,
                )))),
                twc.range,
            )
        } else {
            Self::from_unterminated(f(None.into()), text)
        }
    }

    pub(crate) fn from_maybe_json_char_with_context<F>(
        f: F,
        maybe_c: Option<CharWithContext>,
        text: &str,
    ) -> Self
    where
        F: Fn(JsonCharOption) -> ErrorKind,
    {
        if let Some(CharWithContext(r, c)) = maybe_c {
            Self::new(f(Some(c).into()), r)
        } else {
            Self::from_unterminated(f(None.into()), text)
        }
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn with_source(self, text: &str) -> Error {
        self.with_shared_source(Arc::from(text), Arc::from(STDIN))
    }

    #[cold]
    #[inline(never)]
    fn with_shared_source(self, text: Arc<str>, name: Arc<str>) -> Error {
        let RawErrorInner { kind, range } = *self.0;
        ErrorInner {
            kind,
            range,
            source_text: text,
            source_name: name,
        }
        .into()
    }
}

pub(crate) fn attach_shared_source(errors: Vec<RawError>, text: &str) -> Vec<Error> {
    if errors.is_empty() {
        return Vec::new();
    }
    let text: Arc<str> = Arc::from(text);
    let name: Arc<str> = Arc::from(STDIN);
    errors
        .into_iter()
        .map(|raw| raw.with_shared_source(Arc::clone(&text), Arc::clone(&name)))
        .collect()
}

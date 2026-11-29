use core::range::Range;
use std::{borrow::Cow, sync::Arc};

use super::{ErrorInner, ErrorKind};
use crate::tokens::{
    CharWithContext, ErrorToken, JsonCharOption, TokenOption, TokenWithContext,
    lexical::trim_end_whitespace,
};

pub(crate) const STDIN: &str = "stdin";

pub(crate) type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, PartialEq, Eq, Clone)]
pub(crate) struct Repair {
    pub(crate) span: Range<usize>,
    pub(crate) text: &'static str,
    pub(crate) message: Cow<'static, str>,
}

impl Repair {
    pub(crate) fn insert(
        at: usize,
        text: &'static str,
        message: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            span: at..at,
            text,
            message: message.into(),
        }
    }

    pub(crate) fn remove(span: Range<usize>, message: impl Into<Cow<'static, str>>) -> Self {
        Self {
            span,
            text: "",
            message: message.into(),
        }
    }

    pub(crate) fn replace(
        span: Range<usize>,
        text: &'static str,
        message: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            span,
            text,
            message: message.into(),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Error(Box<Inner>);

#[derive(Debug, PartialEq, Eq, Clone)]
struct Inner {
    kind: ErrorKind,
    range: Range<usize>,
    repair: Option<Repair>,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, range: Range<usize>) -> Self {
        Self(Box::new(Inner {
            kind,
            range,
            repair: None,
        }))
    }

    pub(crate) fn with_repair(mut self, repair: Repair) -> Self {
        self.0.repair = Some(repair);
        self
    }

    pub(crate) fn range(&self) -> Range<usize> {
        self.0.range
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
    pub(crate) fn with_source(self, text: &str) -> super::Error {
        self.with_shared_source(Arc::from(text), Arc::from(STDIN))
    }

    #[cold]
    #[inline(never)]
    fn with_shared_source(self, text: Arc<str>, name: Arc<str>) -> super::Error {
        let Inner {
            kind,
            range,
            repair,
        } = *self.0;
        ErrorInner {
            kind,
            range,
            repair,
            source_text: text,
            source_name: name,
        }
        .into()
    }
}

pub(crate) fn attach_shared_source(errors: Vec<Error>, text: &str) -> Vec<super::Error> {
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

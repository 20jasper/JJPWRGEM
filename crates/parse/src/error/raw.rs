use core::range::Range;
use std::sync::Arc;

use super::{ErrorInner, ErrorKind};
use crate::tokens::{
    CharWithContext, ErrorToken, JsonCharOption, TokenOption, TokenWithContext,
    lexical::trim_end_whitespace,
};

pub(crate) const STDIN: &str = "stdin";

pub(crate) type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum CommaKind {
    Extra,
    Leading,
    Trailing,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum Repair {
    InsertArrayComma { at: usize },
    InsertObjectComma { at: usize, key: Range<usize> },
    RemoveComma { span: Range<usize>, kind: CommaKind },
    InsertColon { at: usize },
    InsertClose { at: usize, closer: char },
    CloseTrailingComma { span: Range<usize>, closer: char },
    RemoveStrayCloser { span: Range<usize> },
    RemoveDot { at: usize },
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) struct Resume {
    pub(crate) pos: usize,
    pub(crate) token: TokenWithContext,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Error(Box<Inner>);

#[derive(Debug, PartialEq, Eq, Clone)]
struct Inner {
    kind: ErrorKind,
    range: Range<usize>,
    repair: Option<Repair>,
    resume: Option<Resume>,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, range: Range<usize>) -> Self {
        Self(Box::new(Inner {
            kind,
            range,
            repair: None,
            resume: None,
        }))
    }

    pub(crate) fn with_repair(mut self, repair: Repair) -> Self {
        self.0.repair = Some(repair);
        self
    }

    pub(crate) fn with_resume(mut self, resume: Resume) -> Self {
        self.0.resume = Some(resume);
        self
    }

    pub(crate) fn resume(&self) -> Option<Resume> {
        self.0.resume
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
            ..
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

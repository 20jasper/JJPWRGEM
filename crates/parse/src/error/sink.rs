use super::{Error, Result, raw};

#[derive(Debug)]
pub(crate) struct ErrorSink<'text> {
    errors: Vec<raw::Error>,
    text: &'text str,
}

impl<'text> ErrorSink<'text> {
    pub(crate) fn new(text: &'text str) -> Self {
        Self {
            errors: Vec::new(),
            text,
        }
    }

    #[inline]
    pub(crate) fn push(&mut self, error: raw::Error) {
        self.errors.push(error);
    }

    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.errors.is_empty()
    }

    #[inline]
    pub(crate) fn mark(&self) -> usize {
        self.errors.len()
    }

    pub(crate) fn rollback(&mut self, mark: usize) -> Option<raw::Error> {
        self.errors.drain(mark..).next()
    }
}

impl<'text> From<ErrorSink<'text>> for Vec<Error> {
    fn from(sink: ErrorSink<'text>) -> Self {
        raw::attach_shared_source(sink.errors, sink.text)
    }
}

impl<'text> From<ErrorSink<'text>> for Result<()> {
    fn from(sink: ErrorSink<'text>) -> Self {
        if sink.is_empty() {
            Ok(())
        } else {
            Err(sink.into())
        }
    }
}

use jjpwrgem_parse::diagnostics::{Diagnostic, Source};

use crate::error::Error;

/// An error together with the texts it can point into
#[derive(Debug)]
pub struct Report<'a> {
    pub error: &'a Error,
    pub input: Source<'a>,
    pub schema: Source<'a>,
}

impl<'a> Report<'a> {
    /// The schema when the schema is at fault, otherwise the input
    fn source(&self) -> Source<'a> {
        match self.error {
            Error::MismatchedTypes { .. }
            | Error::FalseRoot { .. }
            | Error::MissingProperties { .. } => self.input,
            Error::InvalidSchemaRoot { .. }
            | Error::InvalidType { .. }
            | Error::InvalidProperties { .. }
            | Error::InvalidItems { .. }
            | Error::InvalidRequired { .. } => self.schema,
        }
    }
}

impl<'a> From<&Report<'a>> for Diagnostic<'a> {
    fn from(report: &Report<'a>) -> Self {
        Diagnostic {
            message: report.error.to_string(),
            range: Some(*report.error.range()),
            context: Vec::new(),
            patches: Vec::new(),
            source: report.source(),
        }
    }
}

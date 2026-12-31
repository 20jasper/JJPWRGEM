use jjpwrgem_parse::diagnostics::{Diagnostic, Patch, Source};

use crate::error::{Error, Missing};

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

impl<'a> From<&Report<'a>> for Vec<Patch<'a>> {
    fn from(report: &Report<'a>) -> Self {
        match report.error {
            Error::MissingProperties { names, .. } => names
                .0
                .iter()
                .filter_map(|Missing { name, rename }| {
                    rename.map(|span| {
                        Patch::new(
                            format!("did you mean `{name}`?"),
                            span,
                            report.input,
                            format!("\"{name}\""),
                        )
                    })
                })
                .collect(),
            Error::MismatchedTypes { .. }
            | Error::FalseRoot { .. }
            | Error::InvalidSchemaRoot { .. }
            | Error::InvalidType { .. }
            | Error::InvalidProperties { .. }
            | Error::InvalidItems { .. }
            | Error::InvalidRequired { .. } => Vec::new(),
        }
    }
}

impl<'a> From<&Report<'a>> for Diagnostic<'a> {
    fn from(report: &Report<'a>) -> Self {
        Diagnostic {
            message: report.error.to_string(),
            range: Some(*report.error.range()),
            context: Vec::new(),
            patches: report.into(),
            source: report.source(),
        }
    }
}

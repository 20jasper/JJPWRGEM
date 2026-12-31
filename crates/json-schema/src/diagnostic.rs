use core::range::Range;

use jjpwrgem_parse::diagnostics::{Diagnostic, Patch, Source};

use crate::{
    PrimitiveType,
    error::{Error, Fix, Missing},
};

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
            Error::MissingProperties {
                names,
                insert_at,
                has_members,
                ..
            } => {
                let renames = names
                    .0
                    .iter()
                    .filter_map(|Missing { name, fix }| match fix {
                        Fix::Rename(span) => Some(Patch::new(
                            format!("did you mean `{name}`?"),
                            *span,
                            report.input,
                            format!("\"{name}\""),
                        )),
                        Fix::Insert(_) => None,
                    });
                let insert = insert_patch(&names.0, *insert_at, *has_members, report.input);
                renames.chain(insert).collect()
            }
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

/// One patch adding every property that has no key to rename
fn insert_patch<'a>(
    missing: &[Missing],
    insert_at: usize,
    has_members: bool,
    source: Source<'a>,
) -> Option<Patch<'a>> {
    let entries: Vec<_> = missing
        .iter()
        .filter_map(|Missing { name, fix }| match fix {
            Fix::Insert(declared) => {
                let value = placeholder(*declared);
                Some(format!("\"{name}\": {value}"))
            }
            Fix::Rename(_) => None,
        })
        .collect();
    let separator = if has_members { ", " } else { "" };
    (!entries.is_empty()).then(|| {
        Patch::new(
            "insert the missing properties",
            Range {
                start: insert_at,
                end: insert_at,
            },
            source,
            format!("{separator}{}", entries.join(", ")),
        )
        .placeholder()
    })
}

fn placeholder(declared: Option<PrimitiveType>) -> &'static str {
    match declared {
        Some(PrimitiveType::String) => "\"\"",
        Some(PrimitiveType::Integer | PrimitiveType::Number) => "0",
        Some(PrimitiveType::Boolean) => "false",
        Some(PrimitiveType::Array) => "[]",
        Some(PrimitiveType::Object) => "{}",
        Some(PrimitiveType::Null) | None => "null",
    }
}

use core::{fmt, range::Range};

use displaydoc::Display;
use jjpwrgem_parse::{Node, Object};

use crate::{
    ObjectSchema, Types,
    error::Error::FalseRoot,
    primitive::{PrimitiveType, value_as_primitive},
    similar::take_closest,
};

#[derive(Debug, Display, PartialEq, Eq, Clone)]
pub enum Error {
    /// mismatched types. expected {expected} but found {actual}
    MismatchedTypes {
        range: Range<usize>,
        expected: Types,
        actual: PrimitiveType,
    },
    /// schema root must be a boolean or object. found {found}
    InvalidSchemaRoot {
        range: Range<usize>,
        found: PrimitiveType,
    },
    /// a literal `false` always fails to validate
    FalseRoot { range: Range<usize> },
    /// invalid type {found}
    InvalidType { range: Range<usize>, found: String },
    /// `properties` must be an object. found {found}
    InvalidProperties {
        range: Range<usize>,
        found: PrimitiveType,
    },
    /// `items` must be a schema or an array of schemas. found {found}
    InvalidItems {
        range: Range<usize>,
        found: PrimitiveType,
    },
    /// missing required properties: {names}
    MissingProperties {
        range: Range<usize>,
        names: Names,
        /// where the last member's value ends, or just inside the `{`
        insert_at: usize,
        has_members: bool,
    },
    /// `required` must be an array of strings. found {found}
    InvalidRequired {
        range: Range<usize>,
        found: PrimitiveType,
    },
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Names(pub Vec<Missing>);

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Missing {
    pub name: String,
    pub fix: Fix,
}

#[derive(Debug, PartialEq, Eq, Clone)]
#[expect(
    variant_size_differences,
    reason = "built once per missing property and not perf sensitive"
)]
pub enum Fix {
    /// misspelled key to replace
    Rename(Range<usize>),
    /// type the schema declares, if any
    Insert(Option<PrimitiveType>),
}

impl fmt::Display for Names {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<_> = self
            .0
            .iter()
            .map(|missing| format!("`{}`", missing.name))
            .collect();
        f.write_str(&names.join(", "))
    }
}

impl Error {
    pub(crate) fn mismatched_types(node: Node<'_>, expected: &Types) -> Self {
        Self::MismatchedTypes {
            range: node.span(),
            expected: expected.clone(),
            actual: value_as_primitive(node),
        }
    }

    pub(crate) fn missing_properties(
        object: Object<'_>,
        key_span: Option<Range<usize>>,
        missing: &[&str],
        schema: &ObjectSchema,
    ) -> Self {
        let start = object.span().start;
        let last = object.iter().next_back();
        Self::MissingProperties {
            range: key_span.unwrap_or(Range {
                start,
                end: start + 1,
            }),
            names: with_fixes(object, missing, schema),
            insert_at: last.map_or(start + 1, |(_, value)| value.span().end),
            has_members: last.is_some(),
        }
    }

    pub fn range(&self) -> &Range<usize> {
        match self {
            Error::MismatchedTypes { range, .. }
            | Error::InvalidSchemaRoot { range, .. }
            | Error::InvalidType { range, .. }
            | Error::InvalidProperties { range, .. }
            | Error::InvalidItems { range, .. }
            | Error::MissingProperties { range, .. }
            | Error::InvalidRequired { range, .. }
            | FalseRoot { range } => range,
        }
    }
}

impl std::error::Error for Error {}

/// Renames a similar key the schema does not know, otherwise inserts the property
fn with_fixes(object: Object<'_>, missing: &[&str], schema: &ObjectSchema) -> Names {
    let mut spare: Vec<_> = object
        .iter()
        .map(|(key, _)| (key.raw(), key.span()))
        .filter(|(key, _)| !schema.names(key))
        .collect();
    let fixes = missing.iter().map(|&name| Missing {
        name: name.to_owned(),
        fix: take_closest(name, &mut spare)
            .map_or_else(|| Fix::Insert(schema.declared_type(name)), Fix::Rename),
    });
    Names(fixes.collect())
}

pub type Result<T> = std::result::Result<T, Error>;

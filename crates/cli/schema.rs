use std::path::Path;

use jjpwrgem_parse::{
    SyntaxOptions,
    ast::Document,
    diagnostics::{Diagnostic, Source},
    format::LineEnding,
};
use jjpwrgem_schema::{Report, Schema, validate};
use jjpwrgem_ui::Style;

use crate::output::Output;

pub fn check(json: &str, style: Style, syntax: SyntaxOptions, schema: &str) -> Output {
    let path = Path::new("schema");
    let schema_doc = match Document::parse(schema, SyntaxOptions::JSON).into_result() {
        Ok(doc) => doc,
        Err(errors) => {
            let errors: Vec<_> = errors.into_iter().map(|e| e.in_file(path)).collect();
            return Output::failure_diagnostics(&errors, style);
        }
    };
    let input = match Document::parse(json, syntax).into_result() {
        Ok(doc) => doc,
        Err(errors) => return Output::failure_diagnostics(&errors, style),
    };
    match Schema::parse(&schema_doc).and_then(|schema| validate(&input, &schema)) {
        Ok(()) => Output::success("", LineEnding::Lf),
        Err(error) => Output::failure(style.render_diagnostic(Diagnostic::from(&Report {
            error: &error,
            input: Source::Stdin(json),
            schema: Source::File {
                source: schema,
                path,
            },
        }))),
    }
}

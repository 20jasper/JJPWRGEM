use std::{fs, path::Path};

use jjpwrgem_parse::{
    SyntaxOptions,
    ast::Document,
    diagnostics::{Diagnostic, Source},
    format::LineEnding,
};
use jjpwrgem_schema::{Report, Schema, validate};
use jjpwrgem_ui::Style;

use crate::{Error, output::Output};

pub fn check(json: &str, style: Style, syntax: SyntaxOptions, path: &Path) -> Output {
    match find_error(json, style, syntax, path) {
        Ok(()) => Output::success("", LineEnding::Lf),
        Err(failure) => failure,
    }
}

fn find_error(json: &str, style: Style, syntax: SyntaxOptions, path: &Path) -> Result<(), Output> {
    let schema_text = fs::read_to_string(path).map_err(|error| {
        let error = Error::SchemaRead {
            path: path.display().to_string(),
            error: error.to_string(),
        };
        Output::failure(style.render_message(error.into()))
    })?;
    let schema = Document::parse(schema_text.as_str(), SyntaxOptions::JSON)
        .into_result()
        .map_err(|errors| {
            let errors: Vec<_> = errors.into_iter().map(|e| e.in_file(path)).collect();
            Output::failure_diagnostics(&errors, style)
        })?;
    let input = Document::parse(json, syntax)
        .into_result()
        .map_err(|errors| Output::failure_diagnostics(&errors, style))?;

    Schema::parse(&schema)
        .and_then(|schema| validate(&input, &schema))
        .map_err(|error| {
            let diagnostic = Diagnostic::from(&Report {
                error: &error,
                input: Source::Stdin(json),
                schema: Source::File {
                    source: &schema_text,
                    path,
                },
            });
            Output::failure(style.render_diagnostic(diagnostic))
        })
}

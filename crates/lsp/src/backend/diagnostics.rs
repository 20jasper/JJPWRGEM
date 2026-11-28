use std::collections::HashMap;

use gen_lsp_types::*;
use jjpwrgem_parse::{
    Error,
    diagnostics::{Context, Patch},
};

use crate::{
    backend::{Backend, SOURCE},
    range::{PositionEncoding, span_to_range},
    transport::Sink,
};

fn diagnostics_from_error(
    uri: &Uri,
    text: &str,
    error: &jjpwrgem_parse::Error,
    encoding: PositionEncoding,
) -> Vec<Diagnostic> {
    let related: Vec<_> = Vec::<Context<'_>>::from(error)
        .into_iter()
        .map(|ctx| DiagnosticRelatedInformation {
            location: Location {
                uri: uri.clone(),
                range: span_to_range(text, ctx.span, encoding),
            },
            message: ctx.message.into_owned(),
        })
        .collect();

    vec![Diagnostic {
        range: span_to_range(text, *error.range(), encoding),
        severity: Some(DiagnosticSeverity::Error),
        source: Some(SOURCE.into()),
        message: error.message().into(),
        related_information: (!related.is_empty()).then_some(related),
        ..Default::default()
    }]
}

fn touches(a: Range, b: Range) -> bool {
    a.start <= b.end && b.start <= a.end
}

fn build_code_actions(
    uri: &Uri,
    errors: &[Error],
    requested: Range,
    encoding: PositionEncoding,
) -> Vec<CodeActionResponse> {
    errors
        .iter()
        .filter(|error| {
            let range = span_to_range(error.source_text(), *error.range(), encoding);
            touches(range, requested)
        })
        .flat_map(|error| error_code_actions(uri, error, encoding))
        .collect()
}

fn error_code_actions(
    uri: &Uri,
    error: &Error,
    encoding: PositionEncoding,
) -> Vec<CodeActionResponse> {
    let text = error.source_text();
    let diagnostics = Some(diagnostics_from_error(uri, text, error, encoding));
    Vec::<Patch<'_>>::from(error)
        .into_iter()
        .map(|patch| {
            let changes = HashMap::from([(
                uri.clone(),
                vec![TextEdit {
                    range: span_to_range(text, patch.span, encoding),
                    new_text: patch.replacement.into_owned(),
                }],
            )]);
            CodeActionResponse::CodeAction(CodeAction {
                title: patch.message.into_owned(),
                kind: Some(CodeActionKind::QuickFix),
                diagnostics: diagnostics.clone(),
                edit: Some(WorkspaceEdit {
                    changes: Some(changes),
                    ..Default::default()
                }),
                ..Default::default()
            })
        })
        .collect()
}

pub(super) fn diagnostics_for(
    uri: &Uri,
    errors: &[Error],
    encoding: PositionEncoding,
) -> Vec<Diagnostic> {
    errors
        .iter()
        .flat_map(|error| diagnostics_from_error(uri, error.source_text(), error, encoding))
        .collect()
}

impl<S: Sink> Backend<S> {
    pub(super) fn diagnostic(
        &mut self,
        params: &DocumentDiagnosticParams,
    ) -> DocumentDiagnosticReport {
        let uri = &params.text_document.uri;
        let items = self.documents.get(uri).map_or_else(Vec::new, |open| {
            diagnostics_for(uri, &open.errors, self.position_encoding)
        });
        DocumentDiagnosticReport::RelatedFullDocumentDiagnosticReport(
            RelatedFullDocumentDiagnosticReport {
                related_documents: None,
                full_document_diagnostic_report: FullDocumentDiagnosticReport {
                    result_id: None,
                    items,
                },
            },
        )
    }

    pub(super) fn code_action(
        &mut self,
        params: &CodeActionParams,
    ) -> Option<Vec<CodeActionResponse>> {
        let uri = &params.text_document.uri;
        let open = self.documents.get(uri)?;
        Some(build_code_actions(
            uri,
            &open.errors,
            params.range,
            self.position_encoding,
        ))
    }
}

#[cfg(test)]
mod tests {
    use jjpwrgem_parse::{SyntaxOptions, validate_str_tolerant};

    use super::*;

    fn dummy_uri() -> Uri {
        Uri::parse("file:///test.json".to_owned()).expect("valid uri")
    }

    fn errors(text: &str) -> Vec<Error> {
        let (result, mut errors) = validate_str_tolerant(text, SyntaxOptions::JSON);
        errors.extend(result.err());
        errors
    }

    fn everything() -> Range {
        Range::new(Position::new(0, 0), Position::new(u32::MAX, u32::MAX))
    }

    #[test]
    fn valid_json_produces_no_diagnostics() {
        let diagnostics = diagnostics_for(
            &dummy_uri(),
            &errors(r#"{"a": 1}"#),
            PositionEncoding::Utf16,
        );
        assert_eq!(diagnostics, Vec::new());
    }

    #[test]
    fn invalid_json_produces_error_diagnostic() {
        let diagnostics =
            diagnostics_for(&dummy_uri(), &errors(r#"{"a": }"#), PositionEncoding::Utf16);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].severity, Some(DiagnosticSeverity::Error));
        assert_eq!(diagnostics[0].source.as_deref(), Some(SOURCE));
    }

    #[test]
    fn every_comma_mistake_is_a_diagnostic() {
        let diagnostics = diagnostics_for(
            &dummy_uri(),
            &errors(r#"{"a": 1 "b": 2,, "c": 3,}"#),
            PositionEncoding::Utf16,
        );
        assert_eq!(diagnostics.len(), 3);
    }

    #[test]
    fn trailing_comma_produces_code_action() {
        let actions = build_code_actions(
            &dummy_uri(),
            &errors(r#"{"a": 1,}"#),
            everything(),
            PositionEncoding::Utf16,
        );
        assert_ne!(actions, Vec::new());
    }

    #[test]
    fn code_actions_are_limited_to_errors_at_the_requested_range() {
        let text = r#"{"a": 1,, "b": 2,}"#;
        let all = build_code_actions(
            &dummy_uri(),
            &errors(text),
            everything(),
            PositionEncoding::Utf16,
        );
        let second = Range::new(Position::new(0, 17), Position::new(0, 17));
        let only_second =
            build_code_actions(&dummy_uri(), &errors(text), second, PositionEncoding::Utf16);
        assert_eq!((all.len(), only_second.len()), (2, 1));
    }

    #[test]
    fn valid_json_produces_no_code_actions() {
        let actions = build_code_actions(
            &dummy_uri(),
            &errors(r#"{"a": 1}"#),
            everything(),
            PositionEncoding::Utf16,
        );
        assert_eq!(actions, Vec::new());
    }
}

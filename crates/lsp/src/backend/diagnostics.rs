use std::collections::HashMap;

use gen_lsp_types::*;
use jjpwrgem_parse::{
    Error,
    diagnostics::{Applicability, Context, Patch},
};

use crate::{
    backend::{Backend, SOURCE},
    range::{PositionEncoding, Positions, overlaps},
    transport::Sink,
};

fn diagnostics_from_error(uri: &Uri, positions: &Positions<'_>, error: &Error) -> Vec<Diagnostic> {
    let related: Vec<_> = Vec::<Context<'_>>::from(error)
        .into_iter()
        .map(|ctx| DiagnosticRelatedInformation {
            location: Location {
                uri: uri.clone(),
                range: positions.range(ctx.span),
            },
            message: ctx.message.into_owned(),
        })
        .collect();

    vec![Diagnostic {
        range: positions.range(*error.range()),
        severity: Some(DiagnosticSeverity::Error),
        source: Some(SOURCE.into()),
        message: error.message().into(),
        related_information: (!related.is_empty()).then_some(related),
        ..Default::default()
    }]
}

/// positions for the document the errors were reported against
fn error_positions<'a>(errors: &[&'a Error], encoding: PositionEncoding) -> Option<Positions<'a>> {
    let text = errors.first()?.source_text();
    Some(Positions::new(text, encoding))
}

fn build_code_actions<'a>(
    uri: &Uri,
    errors: impl IntoIterator<Item = &'a Error>,
    requested: Range,
    encoding: PositionEncoding,
) -> Vec<CodeActionResponse> {
    let errors: Vec<&Error> = errors.into_iter().collect();
    let Some(positions) = error_positions(&errors, encoding) else {
        return Vec::new();
    };
    let requested_span = positions.span(requested);
    errors
        .into_iter()
        .filter(|error| overlaps(*error.range(), requested_span))
        .flat_map(|error| error_code_actions(uri, &positions, error))
        .collect()
}

fn error_code_actions(
    uri: &Uri,
    positions: &Positions<'_>,
    error: &Error,
) -> Vec<CodeActionResponse> {
    let diagnostics = Some(diagnostics_from_error(uri, positions, error));
    Vec::<Patch<'_>>::from(error)
        .into_iter()
        .map(|patch| {
            let is_preferred = (patch.applicability == Applicability::Safe).then_some(true);
            let changes = HashMap::from([(
                uri.clone(),
                vec![TextEdit {
                    range: positions.range(patch.span),
                    new_text: patch.replacement.into_owned(),
                }],
            )]);
            CodeActionResponse::CodeAction(CodeAction {
                title: patch.message.into_owned(),
                kind: Some(CodeActionKind::QuickFix),
                is_preferred,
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

pub(super) fn diagnostics_for<'a>(
    uri: &Uri,
    errors: impl IntoIterator<Item = &'a Error>,
    encoding: PositionEncoding,
) -> Vec<Diagnostic> {
    let errors: Vec<&Error> = errors.into_iter().collect();
    let Some(positions) = error_positions(&errors, encoding) else {
        return Vec::new();
    };
    errors
        .into_iter()
        .flat_map(|error| diagnostics_from_error(uri, &positions, error))
        .collect()
}

impl<S: Sink> Backend<S> {
    pub(super) fn diagnostic(
        &mut self,
        params: &DocumentDiagnosticParams,
    ) -> DocumentDiagnosticReport {
        let uri = &params.text_document.uri;
        let items = self.documents.get(uri).map_or_else(Vec::new, |open| {
            diagnostics_for(uri, open.parsed.errors(), self.position_encoding)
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
            open.parsed.errors(),
            params.range,
            self.position_encoding,
        ))
    }
}

#[cfg(test)]
mod tests {
    use jjpwrgem_parse::{SyntaxOptions, validate_str};

    use super::*;

    fn dummy_uri() -> Uri {
        Uri::parse("file:///test.json".to_owned()).expect("valid uri")
    }

    fn errors(text: &str) -> Vec<Error> {
        validate_str(text, SyntaxOptions::JSON)
            .err()
            .unwrap_or_default()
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

    fn preferred(text: &str) -> Vec<Option<bool>> {
        build_code_actions(
            &dummy_uri(),
            &errors(text),
            everything(),
            PositionEncoding::Utf16,
        )
        .into_iter()
        .map(|action| match action {
            CodeActionResponse::CodeAction(action) => action.is_preferred,
            CodeActionResponse::Command(_) => None,
        })
        .collect()
    }

    #[test]
    fn safe_quick_fix_is_preferred() {
        assert_eq!(preferred(r#"{"a": 1,}"#), [Some(true)]);
    }

    #[test]
    fn non_safe_quick_fix_is_not_preferred() {
        assert_eq!(preferred(r#"{"a": }"#), [None]);
    }
}

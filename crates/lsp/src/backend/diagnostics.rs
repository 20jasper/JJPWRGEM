use std::collections::HashMap;

use gen_lsp_types::*;
use jjpwrgem_parse::{
    Error,
    ast::Parsed,
    check::{CheckSettings, DuplicateKeys, duplicate_keys},
    diagnostics::{Applicability, Context, Patch},
};

use crate::{
    backend::{Backend, SOURCE},
    range::{Positions, overlaps},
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

fn build_code_actions(
    uri: &Uri,
    parsed: &Parsed<impl AsRef<str>>,
    requested: Range,
    positions: &Positions<'_>,
) -> Vec<CodeActionResponse> {
    let requested_span = positions.span(requested);
    parsed
        .errors()
        .filter(|error| overlaps(*error.range(), requested_span))
        .flat_map(|error| error_code_actions(uri, positions, error))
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

pub(super) fn diagnostics_for(
    uri: &Uri,
    parsed: &Parsed<impl AsRef<str>>,
    positions: &Positions<'_>,
    check: &CheckSettings,
) -> Vec<Diagnostic> {
    let dupes = match (check.duplicate_keys, parsed.document()) {
        (DuplicateKeys::Error, Some(document)) => duplicate_keys(document),
        _ => Vec::new(),
    };
    if dupes.is_empty() {
        return parsed
            .errors()
            .flat_map(|error| diagnostics_from_error(uri, positions, error))
            .collect();
    }
    let mut errors: Vec<&Error> = parsed.errors().chain(dupes.iter()).collect();
    errors.sort_by_key(|error| error.range().start);
    errors
        .into_iter()
        .flat_map(|error| diagnostics_from_error(uri, positions, error))
        .collect()
}

impl<S: Sink> Backend<S> {
    pub(super) fn diagnostic(
        &mut self,
        params: &DocumentDiagnosticParams,
    ) -> DocumentDiagnosticReport {
        let uri = &params.text_document.uri;
        let items = self.documents.get(uri).map_or_else(Vec::new, |open| {
            let positions = open.positions(self.position_encoding);
            diagnostics_for(uri, &open.parsed, &positions, &self.check)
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
            &open.parsed,
            params.range,
            &open.positions(self.position_encoding),
        ))
    }
}

#[cfg(test)]
mod tests {
    use jjpwrgem_parse::{SyntaxOptions, ast::Document};
    use line_index::LineIndex;

    use super::*;
    use crate::range::PositionEncoding;

    fn dummy_uri() -> Uri {
        Uri::parse("file:///test.json".to_owned()).expect("valid uri")
    }

    fn parse(text: &str) -> Parsed<&str> {
        Document::parse(text, SyntaxOptions::JSON)
    }

    fn diagnostics(text: &str) -> Vec<Diagnostic> {
        diagnostics_with(text, &CheckSettings::default())
    }

    fn diagnostics_with(text: &str, check: &CheckSettings) -> Vec<Diagnostic> {
        let index = LineIndex::new(text);
        let positions = Positions::new(text, &index, PositionEncoding::Utf16);
        diagnostics_for(&dummy_uri(), &parse(text), &positions, check)
    }

    fn actions(text: &str, requested: Range) -> Vec<CodeActionResponse> {
        let index = LineIndex::new(text);
        let positions = Positions::new(text, &index, PositionEncoding::Utf16);
        build_code_actions(&dummy_uri(), &parse(text), requested, &positions)
    }

    fn everything() -> Range {
        Range::new(Position::new(0, 0), Position::new(u32::MAX, u32::MAX))
    }

    #[test]
    fn valid_json_produces_no_diagnostics() {
        let text = r#"{"a": 1}"#;
        let diagnostics = diagnostics(text);
        assert_eq!(diagnostics, Vec::new());
    }

    #[test]
    fn invalid_json_produces_error_diagnostic() {
        let text = r#"{"a": }"#;
        let diagnostics = diagnostics(text);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].severity, Some(DiagnosticSeverity::Error));
        assert_eq!(diagnostics[0].source.as_deref(), Some(SOURCE));
    }

    #[test]
    fn every_comma_mistake_is_a_diagnostic() {
        let text = r#"{"a": 1 "b": 2,, "c": 3,}"#;
        let diagnostics = diagnostics(text);
        assert_eq!(diagnostics.len(), 3);
    }

    #[test]
    fn duplicate_key_produces_diagnostic_with_related_first_key() {
        let text = r#"{"a": 1, "\u0061": 2}"#;
        let diagnostics = diagnostics(text);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].message, r#"duplicate key `"a"`"#.into());
        assert_eq!(
            diagnostics[0].range,
            Range::new(Position::new(0, 9), Position::new(0, 17))
        );
        let related = diagnostics[0]
            .related_information
            .as_deref()
            .expect("duplicate key should point to first key");
        assert_eq!(related.len(), 1);
        assert_eq!(related[0].message, "first key found here");
        assert_eq!(
            related[0].location.range,
            Range::new(Position::new(0, 1), Position::new(0, 4))
        );

        let allow = CheckSettings {
            duplicate_keys: DuplicateKeys::Allow,
        };
        assert_eq!(diagnostics_with(text, &allow), Vec::new());
    }

    #[test]
    fn trailing_comma_produces_code_action() {
        let text = r#"{"a": 1,}"#;
        let actions = actions(text, everything());
        assert_ne!(actions, Vec::new());
    }

    #[test]
    fn code_actions_are_limited_to_errors_at_the_requested_range() {
        let text = r#"{"a": 1,, "b": 2,}"#;
        let all = actions(text, everything());
        let second = Range::new(Position::new(0, 17), Position::new(0, 17));
        let only_second = actions(text, second);
        assert_eq!((all.len(), only_second.len()), (2, 1));
    }

    #[test]
    fn valid_json_produces_no_code_actions() {
        let text = r#"{"a": 1}"#;
        let actions = actions(text, everything());
        assert_eq!(actions, Vec::new());
    }

    fn preferred(text: &str) -> Vec<Option<bool>> {
        actions(text, everything())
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

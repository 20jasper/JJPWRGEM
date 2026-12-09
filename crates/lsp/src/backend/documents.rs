use gen_lsp_types::*;
use jjpwrgem_parse::{
    SyntaxOptions,
    ast::{Document, Parsed},
};
use line_index::LineIndex;
use serde_json::Value;

use crate::{
    backend::{
        Backend, OpenDocument,
        diagnostics::diagnostics_for,
        settings::{Settings, parse_settings},
    },
    range::{PositionEncoding, Positions},
    transport::Sink,
};

fn apply_change(
    text: &mut String,
    change: TextDocumentContentChangeEvent,
    encoding: PositionEncoding,
) -> bool {
    let (range, new_text) = match change {
        TextDocumentContentChangeEvent::TextDocumentContentChangePartial(change) => {
            (change.range, change.text)
        }
        TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(change) => {
            *text = change.text;
            return true;
        }
    };

    let span = Positions::new(text, &LineIndex::new(text), encoding).span(range);
    if text.get(span.start..span.end).is_none() {
        return false;
    }

    text.replace_range(span, &new_text);
    true
}

fn syntax_for(language_id: &LanguageKind) -> SyntaxOptions {
    match language_id.as_str() {
        "jsonc" => SyntaxOptions::JSONC,
        _ => SyntaxOptions::JSON,
    }
}

impl<S: Sink> Backend<S> {
    pub(super) fn did_open(&mut self, params: DidOpenTextDocumentParams) {
        let TextDocumentItem {
            uri,
            language_id,
            text,
            ..
        } = params.text_document;
        let syntax = syntax_for(&language_id);
        let (parsed, lines) = self.parse_document(&uri, text, syntax);
        self.documents.insert(
            uri,
            OpenDocument {
                parsed,
                lines,
                syntax,
                warned_formatting: false,
            },
        );
    }

    pub(super) fn did_change(&mut self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.text_document_identifier.uri;
        let Some(mut open) = self.documents.remove(&uri) else {
            self.warn(format!("received change for unopened document: {uri:?}"));
            return;
        };

        let mut text = open.parsed.into_source();
        for change in params.content_changes {
            if !apply_change(&mut text, change, self.position_encoding) {
                self.warn("ignored invalid content change");
            }
        }

        (open.parsed, open.lines) = self.parse_document(&uri, text, open.syntax);
        self.documents.insert(uri, open);
    }

    pub(super) fn did_close(&mut self, params: DidCloseTextDocumentParams) {
        let uri = params.text_document.uri;
        self.documents.remove(&uri);
        if !self.client_pulls_diagnostics {
            self.publish_diagnostics(uri, vec![]);
        }
    }

    pub(super) fn did_change_configuration(&mut self, params: DidChangeConfigurationParams) {
        let previous = self.check.clone();
        self.update_settings(params.settings);
        if !self.client_pulls_diagnostics && self.check != previous {
            let updates: Vec<_> = self
                .documents
                .iter()
                .map(|(uri, open)| {
                    let positions = open.positions(self.position_encoding);
                    (
                        uri.clone(),
                        diagnostics_for(uri, &open.parsed, &positions, &self.check),
                    )
                })
                .collect();
            for (uri, diagnostics) in updates {
                self.publish_diagnostics(uri, diagnostics);
            }
        }
    }

    pub(super) fn update_settings(&mut self, value: Value) {
        let settings = match parse_settings(value) {
            Ok(settings) => settings,
            Err(error) => {
                self.show_warning(&format!("invalid settings, using defaults: {error}"));
                Settings::default()
            }
        };
        self.format = settings.format;
        self.check = settings.check;
    }

    fn parse_document(
        &mut self,
        uri: &Uri,
        text: String,
        syntax: SyntaxOptions,
    ) -> (Parsed<String>, LineIndex) {
        let parsed = Document::parse(text, syntax);
        let lines = LineIndex::new(parsed.source());
        if !self.client_pulls_diagnostics {
            let positions = Positions::new(parsed.source(), &lines, self.position_encoding);
            let diagnostics = diagnostics_for(uri, &parsed, &positions, &self.check);
            self.publish_diagnostics(uri.clone(), diagnostics);
        }
        (parsed, lines)
    }

    fn publish_diagnostics(&mut self, uri: Uri, diagnostics: Vec<Diagnostic>) {
        self.out
            .notify::<PublishDiagnosticsNotification>(PublishDiagnosticsParams {
                uri,
                version: None,
                diagnostics,
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[expect(deprecated, reason = "the field is required to build the struct")]
    fn change(range: Option<Range>, text: &str) -> TextDocumentContentChangeEvent {
        match range {
            Some(range) => TextDocumentContentChangePartial {
                range,
                range_length: None,
                text: text.into(),
            }
            .into(),
            None => TextDocumentContentChangeWholeDocument { text: text.into() }.into(),
        }
    }

    fn apply(text: &str, change: TextDocumentContentChangeEvent) -> (bool, String) {
        let mut text = text.to_owned();
        let applied = apply_change(&mut text, change, PositionEncoding::Utf16);
        (applied, text)
    }

    #[test]
    fn applies_full_text_change() {
        let (_, text) = apply(r#"{"a":1}"#, change(None, "true"));
        assert_eq!(text, "true");
    }

    #[test]
    fn applies_incremental_text_change() {
        let range = Range::new(Position::new(0, 5), Position::new(0, 6));
        let (_, text) = apply(r#"{"a":1}"#, change(Some(range), "2"));
        assert_eq!(text, r#"{"a":2}"#);
    }

    #[test]
    fn applies_incremental_change_with_utf16_surrogate_pair() {
        let range = Range::new(Position::new(0, 1), Position::new(0, 3));
        let (_, text) = apply("\"😀\"", change(Some(range), "x"));
        assert_eq!(text, "\"x\"");
    }

    #[test]
    fn applies_insertion_at_end() {
        let range = Range::new(Position::new(0, 7), Position::new(0, 7));
        let (applied, text) = apply(r#"{"a":1}"#, change(Some(range), ","));
        assert!(applied);
        assert_eq!(text, r#"{"a":1},"#);
    }

    #[test]
    fn ignores_reversed_range() {
        let range = Range::new(Position::new(0, 5), Position::new(0, 2));
        let (applied, text) = apply(r#"{"a":1}"#, change(Some(range), "x"));
        assert!(!applied);
        assert_eq!(text, r#"{"a":1}"#);
    }
}

use std::collections::HashMap;

use gen_lsp_types::Uri;
use jjpwrgem_parse::{
    SyntaxOptions,
    ast::{Document, Parsed},
    check::CheckSettings,
    format::FormatSettings,
};
use line_index::LineIndex;

use crate::{
    lsp_server::req_queue::Outgoing,
    range::{PositionEncoding, Positions},
    transport::{Sink, Writer},
};

mod diagnostics;
mod dispatch;
mod documents;
mod folding;
mod formatting;
mod lifecycle;
mod log;
mod message;
mod selection;
mod settings;
mod symbols;

const SOURCE: &str = "jjpwrgem";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lifecycle {
    Uninitialized,
    Running,
    ShutDown,
}

struct OpenDocument {
    parsed: Parsed<String>,
    lines: LineIndex,
    syntax: SyntaxOptions,
    warned_formatting: bool,
}

impl OpenDocument {
    fn positions(&self, encoding: PositionEncoding) -> Positions<'_> {
        Positions::new(self.parsed.source(), &self.lines, encoding)
    }
}

pub struct Backend<S> {
    out: Writer<S>,
    outgoing: Outgoing<()>,
    lifecycle: Lifecycle,
    documents: HashMap<Uri, OpenDocument>,
    position_encoding: PositionEncoding,
    client_pulls_diagnostics: bool,
    format: FormatSettings,
    check: CheckSettings,
    version: &'static str,
}

impl<S: Sink> Backend<S> {
    pub fn new(out: Writer<S>, version: &'static str) -> Self {
        Self {
            out,
            outgoing: Outgoing::new(),
            lifecycle: Lifecycle::Uninitialized,
            documents: HashMap::new(),
            position_encoding: PositionEncoding::Utf16,
            client_pulls_diagnostics: false,
            format: FormatSettings::default(),
            check: CheckSettings::default(),
            version,
        }
    }

    pub fn sink_mut(&mut self) -> &mut S {
        self.out.sink_mut()
    }

    fn with_document<T>(
        &self,
        uri: &Uri,
        f: impl FnOnce(&Document<String>, &Positions<'_>) -> T,
    ) -> Option<T> {
        let open = self.documents.get(uri)?;
        let document = open.parsed.document()?;
        Some(f(document, &open.positions(self.position_encoding)))
    }

    fn with_valid_document<T>(
        &self,
        uri: &Uri,
        f: impl FnOnce(&Document<String>, &Positions<'_>) -> T,
    ) -> Option<T> {
        let open = self.documents.get(uri)?;
        let Parsed::Valid(document) = &open.parsed else {
            return None;
        };
        Some(f(document, &open.positions(self.position_encoding)))
    }
}

use std::collections::HashMap;

use gen_lsp_types::Uri;
use jjpwrgem_parse::{
    SyntaxOptions,
    ast::{Document, Parsed},
    format::FormatSettings,
};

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
    syntax: SyntaxOptions,
    warned_formatting: bool,
}

pub struct Backend<S> {
    out: Writer<S>,
    outgoing: Outgoing<()>,
    lifecycle: Lifecycle,
    documents: HashMap<Uri, OpenDocument>,
    position_encoding: PositionEncoding,
    client_pulls_diagnostics: bool,
    format: FormatSettings,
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
        let document = self.documents.get(uri)?.parsed.document()?;
        let positions = Positions::new(document.source(), self.position_encoding);
        Some(f(document, &positions))
    }

    fn with_valid_document<T>(
        &self,
        uri: &Uri,
        f: impl FnOnce(&Document<String>, &Positions<'_>) -> T,
    ) -> Option<T> {
        let Parsed::Valid(document) = &self.documents.get(uri)?.parsed else {
            return None;
        };
        let positions = Positions::new(document.source(), self.position_encoding);
        Some(f(document, &positions))
    }
}

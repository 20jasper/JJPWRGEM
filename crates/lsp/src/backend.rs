use std::collections::HashMap;

use gen_lsp_types::Uri;
use jjpwrgem_parse::{SyntaxOptions, ast::Document, format::FormatSettings};

use crate::{
    lsp_server::req_queue::Outgoing,
    range::PositionEncoding,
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
    /// the recovered tree, or the source text when the parse stopped.
    parsed: Result<Document<String>, String>,
    /// every error in source order: the recovered ones, then the one that stopped the parse.
    errors: Vec<jjpwrgem_parse::Error>,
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

    fn with_document<T>(&self, uri: &Uri, f: impl FnOnce(&Document<String>) -> T) -> Option<T> {
        let open = self.documents.get(uri)?;
        match (&open.parsed, open.errors.is_empty()) {
            (Ok(document), true) => Some(f(document)),
            _ => None,
        }
    }
}

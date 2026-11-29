use gen_lsp_types::*;
use itertools::Itertools;
use jjpwrgem_parse::{Kind, ast::Document};

use crate::{
    backend::Backend,
    range::{BRACKET_LEN, Positions, interior},
    transport::Sink,
};

const MAX_FOLDING_RANGES: usize = 5000;

fn folding_ranges(document: &Document<String>, positions: &Positions<'_>) -> Vec<FoldingRange> {
    document
        .root()
        .traverse()
        .filter(|node| matches!(node.kind(), Kind::Array(_) | Kind::Object(_)))
        .filter_map(|node| {
            let range = node.span();
            let start_line = positions.line(range.start);
            let interior = interior(document, node);
            let end_line = if document.is_closed(node) {
                positions.line(interior.end).checked_sub(1)?
            } else {
                let trimmed = node.text()[BRACKET_LEN..].trim_end();
                positions.line(interior.start + trimmed.len() - 1)
            };
            (end_line > start_line).then_some((start_line, end_line))
        })
        .dedup_by(|a, b| a.0 == b.0)
        .take(MAX_FOLDING_RANGES)
        .map(|(start_line, end_line)| FoldingRange {
            start_line,
            end_line,
            ..Default::default()
        })
        .collect()
}

impl<S: Sink> Backend<S> {
    pub(super) fn folding_range(
        &mut self,
        params: &FoldingRangeParams,
    ) -> Option<Vec<FoldingRange>> {
        self.with_document(&params.text_document.uri, folding_ranges)
    }
}

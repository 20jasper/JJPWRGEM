use std::range::Range as ByteRange;

use gen_lsp_types::*;
use jjpwrgem_parse::{Node, ast::Document};
use line_index::{LineIndex, TextSize, WideEncoding};

pub(crate) const BRACKET_LEN: usize = 1;

pub(crate) fn interior(document: &Document<String>, node: Node<'_>) -> ByteRange<usize> {
    let span = node.span();
    let end = if document.is_closed(node) {
        span.end - BRACKET_LEN
    } else {
        span.end
    };
    ByteRange::from(span.start + BRACKET_LEN..end)
}

pub(crate) const FULL_DOCUMENT_RANGE: Range = Range {
    start: Position {
        line: 0,
        character: 0,
    },
    end: Position {
        line: u32::MAX,
        character: u32::MAX,
    },
};

pub(crate) const FILE_TOO_LARGE_PANIC_MSG: &str = "file over 4GiB; please open an issue at https://github.com/20jasper/jjpwrgem/issues if you'd like this supported";

#[derive(Debug, Clone, Copy, Default)]
pub enum PositionEncoding {
    #[default]
    Utf16,
    Utf8,
}

impl PositionEncoding {
    pub fn negotiate(capabilities: &ClientCapabilities) -> Self {
        let offers_utf8 = capabilities
            .general
            .as_ref()
            .and_then(|general| general.position_encodings.as_ref())
            .is_some_and(|encodings| encodings.contains(&PositionEncodingKind::UTF8));
        if offers_utf8 { Self::Utf8 } else { Self::Utf16 }
    }

    pub fn advertised(self) -> Option<PositionEncodingKind> {
        match self {
            Self::Utf8 => Some(PositionEncodingKind::UTF8),
            Self::Utf16 => None,
        }
    }
}

/// whether two spans share at least one offset, counting both ends
pub fn overlaps(a: ByteRange<usize>, b: ByteRange<usize>) -> bool {
    a.start <= b.end && b.start <= a.end
}

/// whether `offset` is within `span`, counting both ends
pub fn contains_inclusive(span: ByteRange<usize>, offset: usize) -> bool {
    (span.start..=span.end).contains(&offset)
}

pub struct Positions<'a> {
    text: &'a str,
    index: &'a LineIndex,
    encoding: PositionEncoding,
}

impl<'a> Positions<'a> {
    /// `index` must be the line index of `text`
    pub fn new(text: &'a str, index: &'a LineIndex, encoding: PositionEncoding) -> Self {
        Self {
            text,
            index,
            encoding,
        }
    }

    pub fn line(&self, offset: usize) -> u32 {
        self.line_col(offset).line
    }

    pub fn range(&self, span: ByteRange<usize>) -> Range {
        Range {
            start: self.position(span.start),
            end: self.position(span.end),
        }
    }

    pub fn span(&self, range: Range) -> ByteRange<usize> {
        ByteRange::from(self.offset(range.start)..self.offset(range.end))
    }

    pub fn offset(&self, position: Position) -> usize {
        let Some(line_range) = self.index.line(position.line) else {
            return self.text.len();
        };
        let line_start = usize::from(line_range.start());
        let full_line = &self.text[line_start..usize::from(line_range.end())];
        let line = full_line
            .strip_suffix('\n')
            .map_or(full_line, |line| line.strip_suffix('\r').unwrap_or(line));
        let line_end = line_start + line.len();

        let mut units = 0;
        for (offset, character) in line.char_indices() {
            if units >= position.character as usize {
                return line_start + offset;
            }
            units += match self.encoding {
                PositionEncoding::Utf8 => character.len_utf8(),
                PositionEncoding::Utf16 => character.len_utf16(),
            };
        }

        line_end
    }

    fn line_col(&self, offset: usize) -> line_index::LineCol {
        self.index.line_col(TextSize::new(
            u32::try_from(offset).expect(FILE_TOO_LARGE_PANIC_MSG),
        ))
    }

    fn position(&self, offset: usize) -> Position {
        let utf8 = self.line_col(offset);
        match self.encoding {
            PositionEncoding::Utf8 => Position {
                line: utf8.line,
                character: utf8.col,
            },
            PositionEncoding::Utf16 => {
                let utf16 = self
                    .index
                    .to_wide(WideEncoding::Utf16, utf8)
                    .expect("offset should be on a character boundary");
                Position {
                    line: utf16.line,
                    character: utf16.col,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("hello", 0, 0, 0)]
    #[case("hello", 3, 0, 3)]
    #[case("hello\nworld", 6, 1, 0)]
    #[case("hello\nworld", 8, 1, 2)]
    // multibyte: é = 2 UTF-8 bytes, 1 UTF-16 code unit
    #[case("hé", 1, 0, 1)]
    #[case("hé", 3, 0, 3)]
    // multibyte: 😀 = 4 UTF-8 bytes, 2 UTF-16 code units
    #[case("a😀b", 1, 0, 1)]
    #[case("a😀b", 5, 0, 5)]
    #[case("a😀b", 6, 0, 6)]
    fn position_from_offset_utf8(
        #[case] text: &str,
        #[case] offset: usize,
        #[case] line: u32,
        #[case] character: u32,
    ) {
        let index = LineIndex::new(text);
        assert_eq!(
            Positions::new(text, &index, PositionEncoding::Utf8).position(offset),
            Position { line, character }
        );
    }

    #[rstest]
    #[case("hello", 0, 0, 0)]
    #[case("hello", 3, 0, 3)]
    #[case("hello\nworld", 6, 1, 0)]
    #[case("hello\nworld", 8, 1, 2)]
    // multibyte: é = 2 UTF-8 bytes, 1 UTF-16 code unit
    #[case("hé", 1, 0, 1)]
    #[case("hé", 3, 0, 2)]
    // multibyte: 😀 = 4 UTF-8 bytes, 2 UTF-16 code units
    #[case("a😀b", 1, 0, 1)]
    #[case("a😀b", 5, 0, 3)]
    #[case("a😀b", 6, 0, 4)]
    fn position_from_offset_utf16(
        #[case] text: &str,
        #[case] offset: usize,
        #[case] line: u32,
        #[case] character: u32,
    ) {
        let index = LineIndex::new(text);
        assert_eq!(
            Positions::new(text, &index, PositionEncoding::Utf16).position(offset),
            Position { line, character }
        );
    }

    #[rstest]
    #[case("hello", Position { line: 0, character: 0 }, 0)]
    #[case("hello", Position { line: 0, character: 3 }, 3)]
    #[case("hello\nworld", Position { line: 1, character: 0 }, 6)]
    #[case("hello\nworld", Position { line: 1, character: 2 }, 8)]
    #[case("hi", Position { line: 0, character: 100 }, 2)]
    #[case("hi", Position { line: 100, character: 0 }, 2)]
    // é = 2 UTF-8 bytes
    #[case("hé", Position { line: 0, character: 1 }, 1)]
    #[case("hé", Position { line: 0, character: 2 }, 3)]
    // 😀 = 4 UTF-8 bytes
    #[case("a😀b", Position { line: 0, character: 1 }, 1)]
    #[case("a😀b", Position { line: 0, character: 5 }, 5)]
    #[case("a😀b", Position { line: 0, character: 6 }, 6)]
    fn position_to_byte_offset_utf8(
        #[case] text: &str,
        #[case] position: Position,
        #[case] expected: usize,
    ) {
        let index = LineIndex::new(text);
        assert_eq!(
            Positions::new(text, &index, PositionEncoding::Utf8).offset(position),
            expected
        );
    }

    #[rstest]
    #[case("hello", Position { line: 0, character: 0 }, 0)]
    #[case("hello", Position { line: 0, character: 3 }, 3)]
    #[case("hello\nworld", Position { line: 1, character: 0 }, 6)]
    #[case("hello\nworld", Position { line: 1, character: 2 }, 8)]
    #[case("hi", Position { line: 0, character: 100 }, 2)]
    #[case("hi", Position { line: 100, character: 0 }, 2)]
    // é = 1 UTF-16 code unit, 2 UTF-8 bytes
    #[case("hé", Position { line: 0, character: 1 }, 1)]
    #[case("hé", Position { line: 0, character: 2 }, 3)]
    // 😀 = 2 UTF-16 code units, 4 UTF-8 bytes
    #[case("a😀b", Position { line: 0, character: 1 }, 1)]
    #[case("a😀b", Position { line: 0, character: 3 }, 5)]
    #[case("a😀b", Position { line: 0, character: 4 }, 6)]
    fn position_to_byte_offset_utf16(
        #[case] text: &str,
        #[case] position: Position,
        #[case] expected: usize,
    ) {
        let index = LineIndex::new(text);
        assert_eq!(
            Positions::new(text, &index, PositionEncoding::Utf16).offset(position),
            expected
        );
    }
}

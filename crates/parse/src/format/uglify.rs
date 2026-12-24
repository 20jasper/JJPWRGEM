use core::range::Range;

use crate::{
    Result, SyntaxOptions,
    ast::Document,
    error::ErrorSink,
    format::Emitter,
    tokens::TokenStream,
    traverse::{Close, Visitor, parse_tokens, visit_document},
};

pub fn uglify_str(json: &str) -> Result<String> {
    let mut buf = String::with_capacity(json.len());
    uglify_str_into(&mut buf, json)?;
    Ok(buf)
}

pub fn uglify_str_into(buf: &mut String, json: &str) -> Result<()> {
    let original_len = buf.len();
    let visitor = UglifyEmitVisitor { buf: &mut *buf };
    let mut sink = ErrorSink::new(json);
    let _ = parse_tokens(
        &mut TokenStream::new(json, SyntaxOptions::JSON, &mut sink),
        SyntaxOptions::JSON,
        json,
        visitor,
    );
    let result: Result<()> = sink.into();
    if result.is_err() {
        buf.truncate(original_len);
    }
    result
}

#[derive(Debug)]
pub(crate) struct UglifyEmitVisitor<'b> {
    pub(crate) buf: &'b mut String,
}

impl Emitter for UglifyEmitVisitor<'_> {
    #[inline]
    fn push(&mut self, c: char) {
        self.buf.push(c);
    }

    #[inline]
    fn push_str(&mut self, s: &str) {
        self.buf.push_str(s);
    }
}

impl<'a> Visitor<'a> for UglifyEmitVisitor<'_> {
    type Output = ();

    #[inline]
    fn finish(self) {}

    #[inline]
    fn on_object_open(&mut self, _range: Range<usize>) {
        self.emit_object_open();
    }

    #[inline]
    fn on_object_key(&mut self, _range: Range<usize>, key: &'a str) {
        self.emit_string(key);
    }

    #[inline]
    fn on_object_key_val_delim(&mut self) {
        self.emit_key_val_delim();
    }

    #[inline]
    fn on_object_close(&mut self, _close: Close) {
        self.emit_object_close();
    }

    #[inline]
    fn on_array_open(&mut self, _range: Range<usize>) {
        self.emit_array_open();
    }

    #[inline]
    fn on_array_close(&mut self, _close: Close) {
        self.emit_array_close();
    }

    #[inline]
    fn on_null(&mut self, _range: Range<usize>) {
        self.emit_null();
    }

    #[inline]
    fn on_string(&mut self, _range: Range<usize>, s: &'a str) {
        self.emit_string(s);
    }

    #[inline]
    fn on_number(
        &mut self,
        (_, mantissa): (Range<usize>, &'a str),
        exponent: Option<(Range<usize>, &'a str)>,
    ) {
        self.emit_mantissa(mantissa);
        if let Some((_, exponent)) = exponent {
            self.emit_exponent(exponent);
        }
    }

    #[inline]
    fn on_boolean(&mut self, _range: Range<usize>, b: bool) {
        self.emit_boolean(b);
    }

    #[inline]
    fn on_item_delim(&mut self) {
        self.emit_item_delim();
    }
}

pub fn uglify_document<S: AsRef<str>>(doc: &Document<S>) -> String {
    let mut buf = String::new();
    uglify_document_into(&mut buf, doc);
    buf
}

pub fn uglify_document_into<S: AsRef<str>>(buf: &mut String, doc: &Document<S>) {
    let mut visitor = UglifyEmitVisitor { buf };
    visit_document(doc, &mut visitor);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uglify_str_into_leaves_buffer_unchanged_on_error() {
        let mut buf = String::from("prefix");
        assert!(uglify_str_into(&mut buf, r#"{"a": [1, }"#).is_err());
        assert_eq!(buf, "prefix");
    }

    #[test]
    fn uglify_str_into_appends_on_success() {
        let mut buf = String::from("prefix");
        uglify_str_into(&mut buf, r#"{ "a": [1, 2] }"#).unwrap();
        assert_eq!(buf, r#"prefix{"a":[1,2]}"#);
    }
}

use core::range::Range;

use crate::{
    Results, SyntaxOptions,
    tokens::TokenStream,
    traverse::{Close, Visitor, parse_tokens_checked},
};

#[derive(Debug)]
pub struct NoopVisitor;

impl<'a> Visitor<'a> for NoopVisitor {
    #[inline]
    fn on_object_open(&mut self, _range: Range<usize>) {}
    #[inline]
    fn on_object_key(&mut self, _range: Range<usize>, _key: &'a str) {}
    #[inline]
    fn on_object_close(&mut self, _close: Close) {}
    #[inline]
    fn on_array_open(&mut self, _range: Range<usize>) {}
    #[inline]
    fn on_array_close(&mut self, _close: Close) {}
    #[inline]
    fn on_null(&mut self, _range: Range<usize>) {}
    #[inline]
    fn on_string(&mut self, _range: Range<usize>, _value: &'a str) {}
    #[inline]
    fn on_mantissa(&mut self, _range: Range<usize>, _mantissa: &'a str) {}
    #[inline]
    fn on_exponent(&mut self, _range: Range<usize>, _exponent: &'a str) {}
    #[inline]
    fn on_boolean(&mut self, _range: Range<usize>, _value: bool) {}
    #[inline]
    fn on_object_key_val_delim(&mut self) {}
    #[inline]
    fn on_item_delim(&mut self) {}
}

/// returns every error found.
pub fn validate_str(json: &str, options: SyntaxOptions) -> Results<()> {
    let mut tokens = TokenStream::new(json, options);
    let mut visitor = NoopVisitor;
    parse_tokens_checked(&mut tokens, options, json, &mut visitor).map(drop)
}

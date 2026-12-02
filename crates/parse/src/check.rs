use core::range::Range;

use crate::{
    Result, SyntaxOptions,
    tokens::TokenStream,
    traverse::{Close, Visitor, finish, parse_tokens},
};

#[derive(Debug)]
pub struct NoopVisitor;

impl<'a> Visitor<'a> for NoopVisitor {
    type Output = ();

    #[inline]
    fn finish(self) {}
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

pub fn validate_str(json: &str, options: SyntaxOptions) -> Result<()> {
    let mut errors = Vec::new();
    let mut tokens = TokenStream::new(json, options, &mut errors);
    let result = parse_tokens(&mut tokens, options, json, NoopVisitor);
    finish(errors, result, json)
}

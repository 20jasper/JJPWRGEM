use core::range::Range;

use crate::{
    Error, Result, SyntaxOptions,
    error::{RawError, attach_shared_source},
    tokens::TokenStream,
    traverse::{Strict, Visitor, parse_tokens},
};

#[derive(Debug)]
pub struct NoopVisitor;

impl<'a> Visitor<'a> for NoopVisitor {
    #[inline]
    fn on_object_open(&mut self, _range: Range<usize>) {}
    #[inline]
    fn on_object_key(&mut self, _range: Range<usize>, _key: &'a str) {}
    #[inline]
    fn on_object_close(&mut self, _range: Range<usize>) {}
    #[inline]
    fn on_array_open(&mut self, _range: Range<usize>) {}
    #[inline]
    fn on_array_close(&mut self, _range: Range<usize>) {}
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
    let mut visitor = NoopVisitor;
    parse_tokens(
        &mut TokenStream::new(json, options),
        options,
        json,
        true,
        &mut visitor,
        &mut Strict,
    )
    .map_err(|raw| raw.with_source(json))?;
    Ok(())
}

pub fn validate_str_tolerant(json: &str, options: SyntaxOptions) -> Vec<Error> {
    let mut errors: Vec<RawError> = Vec::new();
    let mut visitor = NoopVisitor;
    let result = parse_tokens(
        &mut TokenStream::new(json, options),
        options,
        json,
        true,
        &mut visitor,
        &mut errors,
    );
    errors.extend(result.err());
    attach_shared_source(errors, json)
}

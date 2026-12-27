mod config;
mod prettify;
mod rules;
#[cfg(feature = "serde")]
pub mod serde;
pub(crate) mod uglify;

pub use config::{
    FORMAT_SETTINGS, FormatConfig, FormatMode, FormatSetting, FormatSettings, INPUT_SETTINGS,
    InputSetting, InputSettings, Parser,
};
pub use prettify::{prettify_document, prettify_document_into, prettify_str};
pub use rules::{ConfigError, FORMAT_RULES, FormatOption, Rule, rule_clause};
pub use uglify::{uglify_document, uglify_document_into, uglify_str, uglify_str_into};

use crate::{ast::Document, settings::choice_enum};

#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    variant_size_differences,
    reason = "built once per call and not perf sensitive"
)]
pub enum FormatRequest {
    Json(JsonMode),
    Jsonlines(JsonlinesOptions),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    variant_size_differences,
    reason = "built once per call and not perf sensitive"
)]
pub enum JsonMode {
    Prettify(PrettifyOptions),
    Uglify(UglifyOptions),
}

impl FormatRequest {
    pub fn line_ending(&self) -> LineEnding {
        match self {
            Self::Json(JsonMode::Prettify(options)) => options.line_ending,
            Self::Json(JsonMode::Uglify(options)) => options.line_ending,
            Self::Jsonlines(options) => options.line_ending,
        }
    }
}

impl Default for FormatRequest {
    fn default() -> Self {
        Self::Json(JsonMode::default())
    }
}

impl Default for JsonMode {
    fn default() -> Self {
        Self::Prettify(PrettifyOptions::default())
    }
}

pub const DEFAULT_PREFERRED_WIDTH: usize = 80;

#[derive(bon::Builder, Debug, Clone, PartialEq, Eq)]
pub struct PrettifyOptions {
    #[builder(default = DEFAULT_PREFERRED_WIDTH)]
    pub preferred_width: usize,
    #[builder(default)]
    pub line_ending: LineEnding,
}

impl Default for PrettifyOptions {
    fn default() -> Self {
        Self::builder().build()
    }
}

#[derive(bon::Builder, Default, Debug, Clone, PartialEq, Eq)]
pub struct UglifyOptions {
    /// Uglified output has no line breaks, so this only tells a caller how to end it
    #[builder(default)]
    pub line_ending: LineEnding,
}

#[derive(bon::Builder, Default, Debug, Clone, PartialEq, Eq)]
pub struct JsonlinesOptions {
    #[builder(default)]
    pub line_ending: LineEnding,
}

pub fn format_document<S: AsRef<str>>(doc: &Document<S>, mode: &JsonMode) -> String {
    match mode {
        JsonMode::Prettify(opts) => prettify_document(doc, opts.preferred_width, opts.line_ending),
        JsonMode::Uglify(_) => uglify_document(doc),
    }
}

use crate::tokens::{FALSE, NULL, TRUE};

pub(crate) fn join_into<T, B>(
    buf: &mut B,
    items: impl IntoIterator<Item = T>,
    mut item_fmt: impl FnMut(&mut B, &T),
    mut delim_fmt: impl FnMut(&mut B, &T),
) {
    let mut iter = items.into_iter();
    if let Some(first) = iter.next() {
        item_fmt(buf, &first);
        for item in iter {
            delim_fmt(buf, &item);
            item_fmt(buf, &item);
        }
    }
}

choice_enum! {
    #[cfg_attr(feature = "serde", derive(::serde::Deserialize), serde(rename_all = "lowercase"))]
    pub enum LineEnding default Lf {
        /// Unix line endings (LF)
        Lf = "lf",
        /// Windows line endings (CRLF)
        CrLf = "crlf",
    }
}

impl LineEnding {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
        }
    }
}

pub(crate) trait Emitter {
    fn push(&mut self, c: char);
    fn push_str(&mut self, s: &str);

    // defaults
    #[inline]
    fn push_quoted(&mut self, s: &str) {
        self.push('"');
        self.push_str(s);
        self.push('"');
    }

    #[inline]
    fn emit_null(&mut self) {
        self.push_str(NULL);
    }
    #[inline]
    fn emit_string(&mut self, s: &str) {
        self.push_quoted(s);
    }
    #[inline]
    fn emit_mantissa(&mut self, n: &str) {
        self.push_str(n);
    }
    #[inline]
    fn emit_exponent(&mut self, e: &str) {
        self.push('e');
        self.push_str(e);
    }
    #[inline]
    fn emit_boolean(&mut self, b: bool) {
        self.push_str(if b { TRUE } else { FALSE });
    }
    #[inline]
    fn emit_item_delim(&mut self) {
        self.push(',');
    }
    #[inline]
    fn emit_array_open(&mut self) {
        self.push('[');
    }
    #[inline]
    fn emit_array_close(&mut self) {
        self.push(']');
    }
    #[inline]
    fn emit_object_open(&mut self) {
        self.push('{');
    }
    #[inline]
    fn emit_object_close(&mut self) {
        self.push('}');
    }
    #[inline]
    fn emit_key_val_delim(&mut self) {
        self.push(':');
    }
}

//! Conversion settings. The Python layer fills every field from the `HTML2Text` instance once
//! per call; the defaults live in one table on the Python side (`scribal/_settings.py`), so this
//! struct has no `Default`: every value is supplied explicitly.

use std::collections::HashMap;

/// Every setting that changes the writer's or the wrapper's output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Wrap width; `None` or `0` disables wrapping; negative widths are an error when used.
    pub body_width: Option<i64>,
    pub baseurl: String,
    pub unicode_snob: bool,
    pub escape_snob: bool,
    pub links_each_paragraph: bool,
    pub inline_links: bool,
    pub protect_links: bool,
    pub wrap_links: bool,
    pub wrap_list_items: bool,
    pub wrap_tables: bool,
    pub google_doc: bool,
    pub ul_item_mark: String,
    pub emphasis_mark: String,
    pub strong_mark: String,
    pub single_line_break: bool,
    pub use_automatic_links: bool,
    pub hide_strikethrough: bool,
    pub mark_code: bool,
    pub backquote_code_style: bool,
    pub pad_tables: bool,
    pub default_image_alt: String,
    pub open_quote: String,
    pub close_quote: String,
    pub include_sup_sub: bool,
    pub google_list_indent: i64,
    pub ignore_links: bool,
    pub ignore_mailto_links: bool,
    pub ignore_images: bool,
    pub images_as_html: bool,
    pub images_to_alt: bool,
    pub images_with_size: bool,
    pub ignore_emphasis: bool,
    pub bypass_tables: bool,
    pub ignore_tables: bool,
    pub skip_internal_links: bool,
    /// `config.UNIFIABLE` when the caller changed it from the stock table (`None` otherwise):
    /// named entities are looked up in it at conversion time, as html2text does.
    pub unifiable: Option<HashMap<String, String>>,
    /// The interpreter's digit limit, which `int()` and `str()` of a list number or a character
    /// reference obey.
    pub int_limit: crate::text::intlimit::IntLimit,
}

/// The subset of settings the wrapping pass reads.
#[derive(Clone, Copy, Debug)]
pub struct WrapSettings<'a> {
    pub body_width: Option<i64>,
    pub wrap_links: bool,
    pub wrap_list_items: bool,
    pub wrap_tables: bool,
    pub backquote_code_style: bool,
    pub ul_item_mark: &'a str,
}

impl Settings {
    pub fn wrap(&self) -> WrapSettings<'_> {
        WrapSettings {
            body_width: self.body_width,
            wrap_links: self.wrap_links,
            wrap_list_items: self.wrap_list_items,
            wrap_tables: self.wrap_tables,
            backquote_code_style: self.backquote_code_style,
            ul_item_mark: &self.ul_item_mark,
        }
    }
}

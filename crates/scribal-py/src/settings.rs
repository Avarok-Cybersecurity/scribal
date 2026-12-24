//! Reading the settings the Python layer reads from an `HTML2Text` instance: one tuple of
//! values in `NAMES` order, then the entity table. A tuple of the wrong length is a bug there
//! and fails loudly.

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use scribal_core::text::intlimit::{IntLimit, LimitWording};
use scribal_core::{Revision, Settings};

/// The parser revision the Python layer chose (one of `PARSER_REVISIONS`).
pub fn revision_of(name: &str) -> PyResult<Revision> {
    Revision::from_name(name)
        .ok_or_else(|| PyValueError::new_err(format!("unknown parser revision {name:?}")))
}

/// The digit limit as the Python layer passes it: `sys.get_int_max_str_digits()` (0 when there
/// is none) and the index of its wording in `LIMIT_WORDINGS`.
pub fn int_limit_of(max_digits: usize, wording: usize) -> PyResult<IntLimit> {
    let wording = *LimitWording::ALL
        .get(wording)
        .ok_or_else(|| PyValueError::new_err(format!("unknown digit-limit wording {wording}")))?;
    Ok(IntLimit {
        max_digits,
        wording,
    })
}

/// The settings in the order `NAMES` lists them; the Python table must use the same order,
/// which `scribal._settings` checks when it is imported.
pub const NAMES: [&str; 35] = [
    "body_width",
    "baseurl",
    "unicode_snob",
    "escape_snob",
    "links_each_paragraph",
    "inline_links",
    "protect_links",
    "wrap_links",
    "wrap_list_items",
    "wrap_tables",
    "google_doc",
    "ul_item_mark",
    "emphasis_mark",
    "strong_mark",
    "single_line_break",
    "use_automatic_links",
    "hide_strikethrough",
    "mark_code",
    "backquote_code_style",
    "pad_tables",
    "default_image_alt",
    "open_quote",
    "close_quote",
    "include_sup_sub",
    "google_list_indent",
    "ignore_links",
    "ignore_mailto_links",
    "ignore_images",
    "images_as_html",
    "images_to_alt",
    "images_with_size",
    "ignore_emphasis",
    "bypass_tables",
    "ignore_tables",
    "skip_internal_links",
];

struct Values<'a, 'py>(&'a Bound<'py, PyTuple>);

impl<'py> Values<'_, 'py> {
    fn item(&self, key: &str) -> PyResult<Bound<'py, PyAny>> {
        let i = NAMES
            .iter()
            .position(|n| *n == key)
            .expect("a known setting name");
        self.0.get_item(i)
    }
    fn flag(&self, key: &str) -> PyResult<bool> {
        self.item(key)?.is_truthy()
    }
    fn text(&self, key: &str) -> PyResult<String> {
        self.item(key)?.extract()
    }
}

/// `body_width`: an int (bools count, as in Python), or `None`.
pub fn width(v: &Bound<'_, PyAny>) -> PyResult<Option<i64>> {
    if v.is_none() {
        return Ok(None);
    }
    v.extract::<i64>().map(Some).map_err(|_| {
        let name = v
            .get_type()
            .name()
            .map(|n| n.to_string())
            .unwrap_or_default();
        PyTypeError::new_err(format!(
            "'<=' not supported between instances of '{name}' and 'int'"
        ))
    })
}

/// `baseurl` may be `None`, which leaves relative URLs alone, like `''`.
fn base(v: &Bound<'_, PyAny>) -> PyResult<String> {
    if v.is_none() {
        Ok(String::new())
    } else {
        v.extract()
    }
}

/// Reads one tuple of setting values in `NAMES` order, followed by a changed
/// `config.UNIFIABLE` (a dict) or `None`, then the digit limit and its wording (`int_limit_of`).
pub fn from_tuple(t: &Bound<'_, PyTuple>) -> PyResult<Settings> {
    if t.len() != NAMES.len() + 3 {
        return Err(PyValueError::new_err(format!(
            "expected {} settings, the entity table and the digit limit, got {} values",
            NAMES.len(),
            t.len()
        )));
    }
    let d = Values(t);
    Ok(Settings {
        body_width: width(&d.item("body_width")?)?,
        baseurl: base(&d.item("baseurl")?)?,
        unicode_snob: d.flag("unicode_snob")?,
        escape_snob: d.flag("escape_snob")?,
        links_each_paragraph: d.flag("links_each_paragraph")?,
        inline_links: d.flag("inline_links")?,
        protect_links: d.flag("protect_links")?,
        wrap_links: d.flag("wrap_links")?,
        wrap_list_items: d.flag("wrap_list_items")?,
        wrap_tables: d.flag("wrap_tables")?,
        google_doc: d.flag("google_doc")?,
        ul_item_mark: d.text("ul_item_mark")?,
        emphasis_mark: d.text("emphasis_mark")?,
        strong_mark: d.text("strong_mark")?,
        single_line_break: d.flag("single_line_break")?,
        use_automatic_links: d.flag("use_automatic_links")?,
        hide_strikethrough: d.flag("hide_strikethrough")?,
        mark_code: d.flag("mark_code")?,
        backquote_code_style: d.flag("backquote_code_style")?,
        pad_tables: d.flag("pad_tables")?,
        default_image_alt: d.text("default_image_alt")?,
        open_quote: d.text("open_quote")?,
        close_quote: d.text("close_quote")?,
        include_sup_sub: d.flag("include_sup_sub")?,
        google_list_indent: d.item("google_list_indent")?.extract()?,
        ignore_links: d.flag("ignore_links")?,
        ignore_mailto_links: d.flag("ignore_mailto_links")?,
        ignore_images: d.flag("ignore_images")?,
        images_as_html: d.flag("images_as_html")?,
        images_to_alt: d.flag("images_to_alt")?,
        images_with_size: d.flag("images_with_size")?,
        ignore_emphasis: d.flag("ignore_emphasis")?,
        bypass_tables: d.flag("bypass_tables")?,
        ignore_tables: d.flag("ignore_tables")?,
        skip_internal_links: d.flag("skip_internal_links")?,
        unifiable: t.get_item(NAMES.len())?.extract()?,
        int_limit: int_limit_of(
            t.get_item(NAMES.len() + 1)?.extract()?,
            t.get_item(NAMES.len() + 2)?.extract()?,
        )?,
    })
}

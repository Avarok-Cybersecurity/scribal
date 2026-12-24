//! Reading the settings dict the Python layer builds from its settings table. Every field is
//! required: a missing key is a bug in the Python layer and fails loudly.

use pyo3::exceptions::{PyKeyError, PyTypeError};
use pyo3::prelude::*;
use pyo3::types::PyDict;
use scribal_core::Settings;

fn item<'py>(d: &Bound<'py, PyDict>, key: &str) -> PyResult<Bound<'py, PyAny>> {
    d.get_item(key)?
        .ok_or_else(|| PyKeyError::new_err(format!("missing setting {key:?}")))
}

fn flag(d: &Bound<'_, PyDict>, key: &str) -> PyResult<bool> {
    item(d, key)?.is_truthy()
}

fn text(d: &Bound<'_, PyDict>, key: &str) -> PyResult<String> {
    item(d, key)?.extract()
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
fn base(d: &Bound<'_, PyDict>) -> PyResult<String> {
    let v = item(d, "baseurl")?;
    if v.is_none() {
        Ok(String::new())
    } else {
        v.extract()
    }
}

pub fn from_dict(d: &Bound<'_, PyDict>) -> PyResult<Settings> {
    Ok(Settings {
        body_width: width(&item(d, "body_width")?)?,
        baseurl: base(d)?,
        unicode_snob: flag(d, "unicode_snob")?,
        escape_snob: flag(d, "escape_snob")?,
        links_each_paragraph: flag(d, "links_each_paragraph")?,
        inline_links: flag(d, "inline_links")?,
        protect_links: flag(d, "protect_links")?,
        wrap_links: flag(d, "wrap_links")?,
        wrap_list_items: flag(d, "wrap_list_items")?,
        wrap_tables: flag(d, "wrap_tables")?,
        google_doc: flag(d, "google_doc")?,
        ul_item_mark: text(d, "ul_item_mark")?,
        emphasis_mark: text(d, "emphasis_mark")?,
        strong_mark: text(d, "strong_mark")?,
        single_line_break: flag(d, "single_line_break")?,
        use_automatic_links: flag(d, "use_automatic_links")?,
        hide_strikethrough: flag(d, "hide_strikethrough")?,
        mark_code: flag(d, "mark_code")?,
        backquote_code_style: flag(d, "backquote_code_style")?,
        pad_tables: flag(d, "pad_tables")?,
        default_image_alt: text(d, "default_image_alt")?,
        open_quote: text(d, "open_quote")?,
        close_quote: text(d, "close_quote")?,
        include_sup_sub: flag(d, "include_sup_sub")?,
        google_list_indent: item(d, "google_list_indent")?.extract()?,
        ignore_links: flag(d, "ignore_links")?,
        ignore_mailto_links: flag(d, "ignore_mailto_links")?,
        ignore_images: flag(d, "ignore_images")?,
        images_as_html: flag(d, "images_as_html")?,
        images_to_alt: flag(d, "images_to_alt")?,
        images_with_size: flag(d, "images_with_size")?,
        ignore_emphasis: flag(d, "ignore_emphasis")?,
        bypass_tables: flag(d, "bypass_tables")?,
        ignore_tables: flag(d, "ignore_tables")?,
        skip_internal_links: flag(d, "skip_internal_links")?,
    })
}

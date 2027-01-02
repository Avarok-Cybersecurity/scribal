//! The pure helpers behind `scribal.utils` and the wrapping/entity methods of `HTML2Text`.

use crate::errors::to_py;
use crate::settings::{int_limit_of, width};
use pyo3::exceptions::PyIndexError;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use scribal_core::text::intlimit::IntLimit;
use scribal_core::text::{css, escape, optwrap as ow, pad};
use scribal_core::WrapSettings;
use std::collections::HashMap;

type Props = Vec<(String, String)>;

fn props_of(d: &Bound<'_, PyDict>) -> PyResult<Props> {
    d.iter()
        .map(|(k, v)| Ok((k.extract()?, v.extract()?)))
        .collect()
}

fn dict_of<'py>(py: Python<'py>, p: &Props) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    for (k, v) in p {
        d.set_item(k, v)?;
    }
    Ok(d)
}

#[pyfunction]
fn escape_md(text: &str) -> String {
    escape::escape_md(text)
}

#[pyfunction]
fn escape_md_section(text: &str, snob: bool) -> String {
    escape::escape_md_section(text, snob)
}

#[pyfunction]
fn reformat_table(lines: Vec<String>, right_margin: usize) -> PyResult<Vec<String>> {
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    pad::reformat_table(&refs, right_margin).map_err(to_py)
}

#[pyfunction]
fn pad_tables_in_text(text: &str, right_margin: usize) -> PyResult<String> {
    pad::pad_tables_in_text(text, right_margin).map_err(to_py)
}

#[pyfunction]
fn skipwrap(
    para: &str,
    wrap_links: bool,
    wrap_list_items: bool,
    wrap_tables: bool,
) -> PyResult<bool> {
    if para.is_empty() {
        return Err(PyIndexError::new_err("string index out of range"));
    }
    Ok(ow::skipwrap(para, wrap_links, wrap_list_items, wrap_tables))
}

#[pyfunction]
fn hn(tag: &str) -> PyResult<usize> {
    if tag.is_empty() {
        return Err(PyIndexError::new_err("string index out of range"));
    }
    Ok(scribal_core::text::hn(tag))
}

#[pyfunction]
fn dumb_property_dict<'py>(py: Python<'py>, style: &str) -> PyResult<Bound<'py, PyDict>> {
    dict_of(py, &css::dumb_property_dict(style))
}

#[pyfunction]
fn dumb_css_parser<'py>(py: Python<'py>, data: &str) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    for (sel, props) in css::dumb_css_parser(data) {
        d.set_item(sel, dict_of(py, &props)?)?;
    }
    Ok(d)
}

#[pyfunction]
#[pyo3(signature = (class_, style, style_def, parent_style))]
fn element_style<'py>(
    py: Python<'py>,
    class_: Option<&str>,
    style: Option<&str>,
    style_def: &Bound<'py, PyDict>,
    parent_style: &Bound<'py, PyDict>,
) -> PyResult<Bound<'py, PyDict>> {
    let mut defs = HashMap::new();
    for (k, v) in style_def.iter() {
        defs.insert(k.extract::<String>()?, props_of(v.cast::<PyDict>()?)?);
    }
    let parent = props_of(parent_style)?;
    dict_of(py, &css::element_style(class_, style, &defs, &parent))
}

#[pyfunction]
fn google_list_style(style: &Bound<'_, PyDict>) -> PyResult<&'static str> {
    Ok(css::google_list_style(&props_of(style)?))
}

#[pyfunction]
fn google_text_emphasis(style: &Bound<'_, PyDict>) -> PyResult<Vec<String>> {
    let p = props_of(style)?;
    Ok(css::google_text_emphasis(&p)
        .into_iter()
        .map(str::to_owned)
        .collect())
}

#[pyfunction]
fn google_fixed_width_font(style: &Bound<'_, PyDict>) -> PyResult<bool> {
    Ok(css::google_fixed_width_font(&props_of(style)?))
}

#[pyfunction]
fn list_numbering_start(start: Option<&str>, limit: usize, wording: usize) -> PyResult<String> {
    scribal_core::writer::numbering_start(start, int_limit_of(limit, wording)?)
        .to_str(IntLimit::NONE)
        .map_err(to_py)
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn optwrap(
    py: Python<'_>,
    text: &str,
    body_width: &Bound<'_, PyAny>,
    wrap_links: bool,
    wrap_list_items: bool,
    wrap_tables: bool,
    backquote_code_style: bool,
    ul_item_mark: &str,
) -> PyResult<String> {
    let s = WrapSettings {
        body_width: width(body_width)?,
        wrap_links,
        wrap_list_items,
        wrap_tables,
        backquote_code_style,
        ul_item_mark,
    };
    py.detach(|| ow::optwrap(text, &s)).map_err(to_py)
}

#[pyfunction]
fn google_nest_count(
    style: &Bound<'_, PyDict>,
    indent: i64,
    limit: usize,
    wording: usize,
) -> PyResult<String> {
    scribal_core::writer::nest_count(&props_of(style)?, indent, int_limit_of(limit, wording)?)
        .and_then(|n| n.to_str(IntLimit::NONE))
        .map_err(to_py)
}

#[pyfunction]
fn charref(name: &str, unicode_snob: bool, limit: usize, wording: usize) -> PyResult<String> {
    let limit = int_limit_of(limit, wording)?;
    scribal_core::writer::charref_text(name, unicode_snob, limit).map_err(to_py)
}

#[pyfunction]
fn entityref(name: &str, unicode_snob: bool, custom: Option<HashMap<String, String>>) -> String {
    scribal_core::writer::entityref_text(name, unicode_snob, custom.as_ref())
}

#[pyfunction]
fn tables<'py>(
    py: Python<'py>,
) -> PyResult<(Bound<'py, PyDict>, Bound<'py, PyDict>, Bound<'py, PyDict>)> {
    use scribal_core::writer::{control_replacement, unifiable, unifiable_n, UNIFIABLE_NAMES};
    let names = PyDict::new(py);
    for n in UNIFIABLE_NAMES {
        names.set_item(n, unifiable(n))?;
    }
    let by_cp = PyDict::new(py);
    let control = PyDict::new(py);
    for cp in 0..=0x10FFFFu32 {
        if let Some(t) = unifiable_n(cp) {
            by_cp.set_item(cp, t)?;
        }
        if let Some(r) = control_replacement(cp) {
            control.set_item(cp, r)?;
        }
    }
    Ok((names, by_cp, control))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(escape_md, m)?)?;
    m.add_function(wrap_pyfunction!(escape_md_section, m)?)?;
    m.add_function(wrap_pyfunction!(reformat_table, m)?)?;
    m.add_function(wrap_pyfunction!(pad_tables_in_text, m)?)?;
    m.add_function(wrap_pyfunction!(skipwrap, m)?)?;
    m.add_function(wrap_pyfunction!(hn, m)?)?;
    m.add_function(wrap_pyfunction!(dumb_property_dict, m)?)?;
    m.add_function(wrap_pyfunction!(dumb_css_parser, m)?)?;
    m.add_function(wrap_pyfunction!(element_style, m)?)?;
    m.add_function(wrap_pyfunction!(google_list_style, m)?)?;
    m.add_function(wrap_pyfunction!(google_text_emphasis, m)?)?;
    m.add_function(wrap_pyfunction!(google_fixed_width_font, m)?)?;
    m.add_function(wrap_pyfunction!(list_numbering_start, m)?)?;
    m.add_function(wrap_pyfunction!(optwrap, m)?)?;
    m.add_function(wrap_pyfunction!(charref, m)?)?;
    m.add_function(wrap_pyfunction!(entityref, m)?)?;
    m.add_function(wrap_pyfunction!(tables, m)?)?;
    m.add_function(wrap_pyfunction!(google_nest_count, m)?)?;
    Ok(())
}

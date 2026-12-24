//! The `scribal._scribal` extension module: the converter core and the text helpers, called by
//! the pure-Python package `scribal`.
#![forbid(unsafe_code)]

mod convert;
mod errors;
mod hook;
mod settings;
mod utils;

use pyo3::prelude::*;

#[pymodule]
fn _scribal(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<convert::Core>()?;
    m.add("SETTING_NAMES", settings::NAMES.to_vec())?;
    let wordings: Vec<&str> = scribal_core::text::intlimit::LimitWording::ALL
        .iter()
        .map(|w| w.name())
        .collect();
    m.add("LIMIT_WORDINGS", wordings)?;
    let revisions: Vec<&str> = scribal_core::Revision::ALL
        .iter()
        .map(|r| r.name())
        .collect();
    m.add("PARSER_REVISIONS", revisions)?;
    utils::register(m)?;
    Ok(())
}

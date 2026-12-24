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
    utils::register(m)?;
    Ok(())
}

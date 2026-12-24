//! Mapping core errors to the Python exceptions html2text raises.

use pyo3::exceptions::{
    PyAssertionError, PyIndexError, PyMemoryError, PyNotImplementedError, PyOverflowError,
    PyValueError, PyZeroDivisionError,
};
use pyo3::PyErr;
use scribal_core::{Error, ErrorKind};

pub fn to_py(e: Error) -> PyErr {
    match e.kind {
        ErrorKind::Value => PyValueError::new_err(e.message),
        ErrorKind::Index => PyIndexError::new_err(e.message),
        ErrorKind::Assertion => PyAssertionError::new_err(e.message),
        ErrorKind::NotImplemented => PyNotImplementedError::new_err(e.message),
        ErrorKind::ZeroDivision => PyZeroDivisionError::new_err(e.message),
        ErrorKind::Overflow => PyOverflowError::new_err(e.message),
        ErrorKind::Memory => PyMemoryError::new_err(()),
        ErrorKind::Hook => pyo3::exceptions::PyRuntimeError::new_err(e.message),
    }
}

/// Map a core error, taking the hook's own exception when the hook failed.
pub fn with_hook(e: Error, hook: Option<&mut crate::hook::PyHook>) -> PyErr {
    if e.kind == ErrorKind::Hook {
        if let Some(err) = hook.and_then(|h| h.err.take()) {
            return err;
        }
    }
    to_py(e)
}

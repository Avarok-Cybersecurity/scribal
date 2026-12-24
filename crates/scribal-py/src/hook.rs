//! The `tag_callback` bridge: called with the GIL for each tag, it collects the output calls
//! the callback makes (`o`, `p`, `pbr`, `soft_br`) and hands them back to the core in order.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};
use scribal_core::{Attr, Error, ErrorKind, Force, HookOutcome, Op, TagHook};

/// The attribute of the `HTML2Text` instance that collects output calls during a callback.
const OPS_ATTR: &str = "_scribal_ops";

pub struct PyHook {
    pub owner: Py<PyAny>,
    pub callback: Py<PyAny>,
    pub err: Option<PyErr>,
}

fn attrs_dict<'py>(
    py: Python<'py>,
    tag: &str,
    attrs: &[Attr<'_>],
    start: bool,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    for (k, v) in attrs {
        d.set_item(k.as_ref(), v.as_deref())?;
    }
    if start && tag == "img" {
        if let Some(src) = d.get_item("src")? {
            d.set_item("href", src)?;
        }
    }
    Ok(d)
}

pub fn force_of(code: u8) -> PyResult<Force> {
    match code {
        0 => Ok(Force::No),
        1 => Ok(Force::Yes),
        2 => Ok(Force::End),
        _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "bad force code {code}"
        ))),
    }
}

fn op_of(item: &Bound<'_, PyAny>) -> PyResult<Op> {
    let t = item.cast::<PyTuple>()?;
    let kind: String = t.get_item(0)?.extract()?;
    Ok(match kind.as_str() {
        "o" => Op::O {
            data: t.get_item(1)?.extract()?,
            puredata: t.get_item(2)?.is_truthy()?,
            force: force_of(t.get_item(3)?.extract()?)?,
        },
        "p" => Op::P,
        "pbr" => Op::Pbr,
        "soft_br" => Op::SoftBr,
        other => {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "unknown output call {other}"
            )))
        }
    })
}

impl PyHook {
    fn call(
        &mut self,
        py: Python<'_>,
        tag: &str,
        attrs: &[Attr<'_>],
        start: bool,
    ) -> PyResult<HookOutcome> {
        let owner = self.owner.bind(py);
        let ops = PyList::empty(py);
        owner.setattr(OPS_ATTR, &ops)?;
        let d = attrs_dict(py, tag, attrs, start)?;
        let result = self.callback.bind(py).call1((owner, tag, d, start));
        owner.setattr(OPS_ATTR, py.None())?;
        let handled = result?.is(&*pyo3::types::PyBool::new(py, true));
        let ops = ops
            .iter()
            .map(|o| op_of(&o))
            .collect::<PyResult<Vec<_>>>()?;
        Ok(HookOutcome { ops, handled })
    }
}

impl TagHook for PyHook {
    fn tag(
        &mut self,
        tag: &str,
        attrs: &[Attr<'_>],
        start: bool,
    ) -> scribal_core::Result<HookOutcome> {
        Python::attach(|py| self.call(py, tag, attrs, start)).map_err(|e| {
            self.err = Some(e);
            Error::new(ErrorKind::Hook, "tag_callback raised")
        })
    }
}

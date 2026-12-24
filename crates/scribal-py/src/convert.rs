//! `Core`: one `HTML2Text` instance's converter. Each call receives the settings, read once by
//! the Python layer, and runs without the GIL unless a `tag_callback` needs it.

use crate::errors::{to_py, with_hook};
use crate::hook::{force_of, PyHook};
use crate::settings::{from_tuple, revision_of};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString, PyTuple};
use scribal_core::{Attr, Converter, Op, TagHook};
use std::borrow::Cow;

#[pyclass(module = "scribal._scribal")]
pub struct Core {
    conv: Converter,
}

fn hook_of(owner: Option<Py<PyAny>>, callback: Option<Py<PyAny>>) -> Option<PyHook> {
    match (owner, callback) {
        (Some(owner), Some(callback)) => Some(PyHook {
            owner,
            callback,
            err: None,
        }),
        _ => None,
    }
}

fn attrs_of(attrs: &Bound<'_, PyAny>) -> PyResult<Vec<(String, Option<String>)>> {
    let mut out = Vec::new();
    if let Ok(d) = attrs.cast::<PyDict>() {
        for (k, v) in d.iter() {
            out.push((k.extract()?, v.extract()?));
        }
    } else {
        for pair in attrs.try_iter()? {
            let (k, v): (String, Option<String>) = pair?.extract()?;
            out.push((k, v));
        }
    }
    Ok(out)
}

impl Core {
    fn run<T: Send>(
        &mut self,
        py: Python<'_>,
        settings: &Bound<'_, PyTuple>,
        owner: Option<Py<PyAny>>,
        callback: Option<Py<PyAny>>,
        f: impl FnOnce(&mut Converter, Option<&mut dyn TagHook>) -> scribal_core::Result<T> + Send,
    ) -> PyResult<T> {
        self.conv.set_settings(from_tuple(settings)?);
        let mut hook = hook_of(owner, callback);
        let conv = &mut self.conv;
        let result = py.detach(|| f(conv, hook.as_mut().map(|h| h as &mut dyn TagHook)));
        result.map_err(|e| with_hook(e, hook.as_mut()))
    }
}

#[pymethods]
impl Core {
    /// `revision` names the CPython `html.parser` to reproduce (`PARSER_REVISIONS`).
    #[new]
    fn new(settings: &Bound<'_, PyTuple>, revision: &str) -> PyResult<Self> {
        let revision = revision_of(revision)?;
        Ok(Core {
            conv: Converter::new(from_tuple(settings)?, revision),
        })
    }

    #[pyo3(signature = (data, settings, owner=None, callback=None))]
    fn feed(
        &mut self,
        py: Python<'_>,
        data: &Bound<'_, PyString>,
        settings: &Bound<'_, PyTuple>,
        owner: Option<Py<PyAny>>,
        callback: Option<Py<PyAny>>,
    ) -> PyResult<()> {
        let data: Cow<'_, str> = data.to_cow()?;
        self.run(py, settings, owner, callback, |c, h| c.feed(&data, h))
    }

    #[pyo3(signature = (settings, owner=None, callback=None))]
    fn close(
        &mut self,
        py: Python<'_>,
        settings: &Bound<'_, PyTuple>,
        owner: Option<Py<PyAny>>,
        callback: Option<Py<PyAny>>,
    ) -> PyResult<()> {
        self.run(py, settings, owner, callback, |c, h| c.close(h))
    }

    #[pyo3(signature = (settings, owner=None, callback=None))]
    fn finish(
        &mut self,
        py: Python<'_>,
        settings: &Bound<'_, PyTuple>,
        owner: Option<Py<PyAny>>,
        callback: Option<Py<PyAny>>,
    ) -> PyResult<String> {
        self.run(py, settings, owner, callback, |c, h| c.finish(h))
    }

    #[pyo3(signature = (settings, owner=None, callback=None))]
    fn finish_pieces(
        &mut self,
        py: Python<'_>,
        settings: &Bound<'_, PyTuple>,
        owner: Option<Py<PyAny>>,
        callback: Option<Py<PyAny>>,
    ) -> PyResult<Vec<String>> {
        self.run(py, settings, owner, callback, |c, h| c.finish_pieces(h))
    }

    #[pyo3(signature = (data, settings, owner=None, callback=None))]
    fn handle(
        &mut self,
        py: Python<'_>,
        data: &Bound<'_, PyString>,
        settings: &Bound<'_, PyTuple>,
        owner: Option<Py<PyAny>>,
        callback: Option<Py<PyAny>>,
    ) -> PyResult<String> {
        let data: Cow<'_, str> = data.to_cow()?;
        self.run(py, settings, owner, callback, |c, h| c.handle(&data, h))
    }

    /// The wrapping and padding stages, on raw text (used when an `out` callback took it).
    fn postprocess(
        &mut self,
        py: Python<'_>,
        raw: &str,
        settings: &Bound<'_, PyTuple>,
    ) -> PyResult<String> {
        self.conv.set_settings(from_tuple(settings)?);
        let conv = &self.conv;
        py.detach(|| conv.postprocess(raw)).map_err(to_py)
    }

    /// `(abbr_title, abbr_data, abbr_list, acount, outcount)`.
    #[allow(clippy::type_complexity)]
    fn state(
        &self,
    ) -> (
        Option<String>,
        Option<String>,
        Vec<(String, String)>,
        usize,
        usize,
    ) {
        let s = self.conv.state();
        (
            s.abbr_title.map(str::to_owned),
            s.abbr_data.map(str::to_owned),
            s.abbr_list.to_vec(),
            s.acount,
            s.outcount,
        )
    }

    fn record_pieces(&mut self, on: bool) {
        self.conv.record_pieces(on);
    }

    fn take_pieces(&mut self) -> Vec<String> {
        self.conv.take_pieces()
    }

    fn reset_parser(&mut self) {
        self.conv.reset_parser();
    }

    fn o(
        &mut self,
        settings: &Bound<'_, PyTuple>,
        data: String,
        puredata: bool,
        force: u8,
    ) -> PyResult<()> {
        self.conv.set_settings(from_tuple(settings)?);
        let force = force_of(force)?;
        self.conv.apply(Op::O {
            data,
            puredata,
            force,
        });
        Ok(())
    }

    fn brk(&mut self, settings: &Bound<'_, PyTuple>, kind: &str) -> PyResult<()> {
        self.conv.set_settings(from_tuple(settings)?);
        let op = match kind {
            "p" => Op::P,
            "pbr" => Op::Pbr,
            "soft_br" => Op::SoftBr,
            other => {
                return Err(pyo3::exceptions::PyValueError::new_err(format!(
                    "unknown break {other}"
                )))
            }
        };
        self.conv.apply(op);
        Ok(())
    }

    #[pyo3(signature = (settings, tag, attrs, start, owner=None, callback=None))]
    #[allow(clippy::too_many_arguments)]
    fn tag_event(
        &mut self,
        py: Python<'_>,
        settings: &Bound<'_, PyTuple>,
        tag: &str,
        attrs: &Bound<'_, PyAny>,
        start: bool,
        owner: Option<Py<PyAny>>,
        callback: Option<Py<PyAny>>,
    ) -> PyResult<()> {
        let owned = attrs_of(attrs)?;
        self.run(py, settings, owner, callback, |c, h| {
            let borrowed: Vec<Attr<'_>> = owned
                .iter()
                .map(|(k, v)| (Cow::Borrowed(k.as_str()), v.as_deref().map(Cow::Borrowed)))
                .collect();
            c.tag_event(tag, &borrowed, start, h)
        })
    }

    fn data_event(
        &mut self,
        settings: &Bound<'_, PyTuple>,
        data: &str,
        entity_char: bool,
    ) -> PyResult<()> {
        self.conv.set_settings(from_tuple(settings)?);
        self.conv.data_event(data, entity_char);
        Ok(())
    }

    fn charref_event(&mut self, settings: &Bound<'_, PyTuple>, name: &str) -> PyResult<()> {
        self.conv.set_settings(from_tuple(settings)?);
        self.conv.charref_event(name).map_err(to_py)
    }

    fn entityref_event(&mut self, settings: &Bound<'_, PyTuple>, name: &str) -> PyResult<()> {
        self.conv.set_settings(from_tuple(settings)?);
        self.conv.entityref_event(name).map_err(to_py)
    }
}

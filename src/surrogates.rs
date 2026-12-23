//! Running string transforms on Python strings that contain lone surrogates.

use pyo3::exceptions::PyUnicodeEncodeError;
use pyo3::prelude::*;
use pyo3::types::{PyList, PyString};

/// Lone surrogates and U+FFFD, which stands in for them while an input is
/// processed as a Rust string.
const MASKED: &str = r"[\ud800-\udfff\ufffd]";
const MARKER: &str = "\u{fffd}";

/// Run `transform` on `word`, keeping any lone surrogates in the result.
///
/// Valid UTF-8 goes straight to `transform`. Otherwise each surrogate is
/// replaced by U+FFFD, the whole string is transformed once, and the original
/// characters (including any original U+FFFD) are put back in order.
///
/// `transform` must not add, remove or reorder U+FFFD, and must treat it as
/// upstream treats a surrogate: an uncased, non-word character.
pub fn preserving_surrogates<'py>(
    word: &Bound<'py, PyString>,
    transform: impl FnOnce(Python<'py>, &str) -> PyResult<String>,
) -> PyResult<Bound<'py, PyString>> {
    let py = word.py();
    match word.to_str() {
        Ok(s) => return Ok(PyString::new(py, &transform(py, s)?)),
        Err(e) if e.is_instance_of::<PyUnicodeEncodeError>(py) => {}
        Err(e) => return Err(e),
    }

    let re = py.import("re")?;
    let originals = re.call_method1("findall", (MASKED, word))?;
    let masked = re.call_method1("sub", (MASKED, MARKER, word))?;
    let transformed = transform(py, masked.cast::<PyString>()?.to_str()?)?;
    let parts = PyList::empty(py);
    for (i, part) in transformed.split(MARKER).enumerate() {
        if i > 0 {
            parts.append(originals.get_item(i - 1)?)?;
        }
        parts.append(part)?;
    }
    Ok(PyString::new(py, "")
        .call_method1("join", (parts,))?
        .cast_into::<PyString>()?)
}

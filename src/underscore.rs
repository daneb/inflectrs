//! Ports of upstream `underscore` and `dasherize`.

use pyo3::exceptions::PyUnicodeEncodeError;
use pyo3::prelude::*;
use pyo3::types::{PyList, PyString};

use crate::pystr::{is_py_decimal, py_lower};

/// Lone surrogates and the replacement character U+FFFD, which is used as
/// their marker while an input is processed as a Rust string.
const MASKED: &str = r"[\ud800-\udfff\ufffd]";
const MARKER: char = '\u{fffd}';

/// Upstream `re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", word)`: insert `_`
/// before the last uppercase letter of a run that is followed by a lowercase.
fn split_acronyms(chars: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(chars.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        out.push(c);
        let next_upper = chars.get(i + 1).is_some_and(char::is_ascii_uppercase);
        let then_lower = chars.get(i + 2).is_some_and(char::is_ascii_lowercase);
        if c.is_ascii_uppercase() && next_upper && then_lower {
            out.push('_');
        }
    }
    out
}

/// Upstream `re.sub(r"([a-z\d])([A-Z])", r"\1_\2", word)`.
fn split_lower_upper(py: Python<'_>, chars: &[char]) -> PyResult<Vec<char>> {
    let mut out = Vec::with_capacity(chars.len() + 4);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        out.push(c);
        let next_upper = chars.get(i + 1).is_some_and(char::is_ascii_uppercase);
        if next_upper && (c.is_ascii_lowercase() || is_py_decimal(py, c)?) {
            out.push('_');
            out.push(chars[i + 1]);
            i += 1;
        }
        i += 1;
    }
    Ok(out)
}

/// Upstream `underscore` on a string that is already valid UTF-8.
fn underscore_str(py: Python<'_>, word: &str) -> PyResult<String> {
    let chars: Vec<char> = word.chars().collect();
    let split = split_lower_upper(py, &split_acronyms(&chars))?;
    let joined: String = split
        .into_iter()
        .map(|c| if c == '-' { '_' } else { c })
        .collect();
    py_lower(py, &joined)
}

/// Run `transform` on `word` with lone surrogates and U+FFFD replaced by a
/// marker, then put the original characters back in order. Upstream Python
/// keeps these characters as they are, so the marker never changes them.
fn transform_preserving_surrogates<'py>(
    py: Python<'py>,
    word: &Bound<'py, PyString>,
    transform: impl FnOnce(Python<'py>, &str) -> PyResult<String>,
) -> PyResult<Bound<'py, PyString>> {
    let re = py.import("re")?;
    let originals = re.call_method1("findall", (MASKED, word))?;
    let masked = re.call_method1("sub", (MASKED, "\u{fffd}", word))?;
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

/// Make an underscored, lowercase form from the expression in the string.
///
/// Strings containing lone surrogates go through the same steps as upstream
/// Python `re.sub`/`str.lower`, so the surrogates stay in the result.
#[pyfunction(name = "underscore")]
pub fn py_underscore<'py>(word: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyString>> {
    let py = word.py();
    match word.to_str() {
        Ok(s) => Ok(PyString::new(py, &underscore_str(py, s)?)),
        Err(e) if e.is_instance_of::<PyUnicodeEncodeError>(py) => {
            transform_preserving_surrogates(py, word, underscore_str)
        }
        Err(e) => Err(e),
    }
}

/// Replace underscores with dashes in the string.
///
/// Like upstream `str.replace`, lone surrogates stay in the result.
#[pyfunction(name = "dasherize")]
pub fn py_dasherize<'py>(word: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyString>> {
    let py = word.py();
    match word.to_str() {
        Ok(s) => Ok(PyString::new(py, &s.replace('_', "-"))),
        Err(e) if e.is_instance_of::<PyUnicodeEncodeError>(py) => {
            transform_preserving_surrogates(py, word, |_, s| Ok(s.replace('_', "-")))
        }
        Err(e) => Err(e),
    }
}

/// `underscore` for callers in this crate that pass a valid UTF-8 `PyString`
/// (`titleize` and `tableize`); they expect a Rust `String` result.
pub fn underscore(word: &Bound<'_, PyString>) -> PyResult<String> {
    let py = word.py();
    underscore_str(py, word.to_str()?)
}

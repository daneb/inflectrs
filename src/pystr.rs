//! Unicode primitives that match CPython exactly.
//!
//! ASCII input takes a Rust fast path; everything else is delegated to the
//! running interpreter's `str` methods so the Unicode version and special
//! casing rules are identical to Python's.

use pyo3::prelude::*;
use pyo3::types::PyString;

/// Python `s.lower()`.
pub fn py_lower(py: Python<'_>, s: &str) -> PyResult<String> {
    if s.is_ascii() {
        return Ok(s.to_ascii_lowercase());
    }
    PyString::new(py, s).call_method0("lower")?.extract()
}

/// Python `s.upper()`.
pub fn py_upper(py: Python<'_>, s: &str) -> PyResult<String> {
    if s.is_ascii() {
        return Ok(s.to_ascii_uppercase());
    }
    PyString::new(py, s).call_method0("upper")?.extract()
}

/// Python `s.title()`.
pub fn py_title(py: Python<'_>, s: &str) -> PyResult<String> {
    if !s.is_ascii() {
        return PyString::new(py, s).call_method0("title")?.extract();
    }
    let mut previous_cased = false;
    Ok(s.chars()
        .map(|c| {
            let titled = if previous_cased {
                c.to_ascii_lowercase()
            } else {
                c.to_ascii_uppercase()
            };
            previous_cased = c.is_ascii_alphabetic();
            titled
        })
        .collect())
}

/// Python `s.capitalize()`.
pub fn py_capitalize(py: Python<'_>, s: &str) -> PyResult<String> {
    if !s.is_ascii() {
        return PyString::new(py, s).call_method0("capitalize")?.extract();
    }
    let mut chars = s.chars();
    Ok(match chars.next() {
        Some(first) => {
            let rest = chars.as_str().to_ascii_lowercase();
            format!("{}{rest}", first.to_ascii_uppercase())
        }
        None => String::new(),
    })
}

/// Python `unicodedata.normalize("NFKD", s)`.
pub fn py_nfkd(py: Python<'_>, s: &str) -> PyResult<String> {
    if s.is_ascii() {
        return Ok(s.to_owned());
    }
    py.import("unicodedata")?
        .call_method1("normalize", ("NFKD", s))?
        .extract()
}

/// Whether `c` matches Python `re`'s `\w` on str patterns (`str.isalnum()`
/// or `_`).
pub fn is_py_word(py: Python<'_>, c: char) -> PyResult<bool> {
    if c.is_ascii() {
        return Ok(c.is_ascii_alphanumeric() || c == '_');
    }
    let mut buf = [0u8; 4];
    PyString::new(py, c.encode_utf8(&mut buf))
        .call_method0("isalnum")?
        .extract()
}

/// Whether `c` matches Python `re`'s `\d` on str patterns (`str.isdecimal()`).
pub fn is_py_decimal(py: Python<'_>, c: char) -> PyResult<bool> {
    if c.is_ascii() {
        return Ok(c.is_ascii_digit());
    }
    let mut buf = [0u8; 4];
    PyString::new(py, c.encode_utf8(&mut buf))
        .call_method0("isdecimal")?
        .extract()
}

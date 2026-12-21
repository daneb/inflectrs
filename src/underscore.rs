//! Ports of upstream `underscore` and `dasherize`.

use pyo3::prelude::*;
use pyo3::types::PyString;

use crate::pystr::{is_py_decimal, py_lower};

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

/// Make an underscored, lowercase form from the expression in the string.
#[pyfunction]
pub fn underscore(word: &Bound<'_, PyString>) -> PyResult<String> {
    let py = word.py();
    let chars: Vec<char> = word.to_cow()?.chars().collect();
    let split = split_lower_upper(py, &split_acronyms(&chars))?;
    let joined: String = split
        .into_iter()
        .map(|c| if c == '-' { '_' } else { c })
        .collect();
    py_lower(py, &joined)
}

/// Replace underscores with dashes in the string.
#[pyfunction]
pub fn dasherize(word: &Bound<'_, PyString>) -> PyResult<String> {
    Ok(word.to_cow()?.replace('_', "-"))
}

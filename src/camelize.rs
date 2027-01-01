//! Port of upstream `camelize`.

use pyo3::prelude::*;
use pyo3::types::PyString;

use crate::pystr::{py_lower, py_upper};
use crate::surrogates::preserving_surrogates;

/// Convert strings to CamelCase.
///
/// Upstream: `re.sub(r"(?:^|_)(.)", lambda m: m.group(1).upper(), string)`,
/// or, for lowerCamelCase, `string[:1].lower() + camelize(string)[1:]`.
#[pyfunction]
#[pyo3(signature = (string, uppercase_first_letter = true))]
pub fn camelize<'py>(
    string: &Bound<'py, PyString>,
    uppercase_first_letter: bool,
) -> PyResult<Bound<'py, PyString>> {
    preserving_surrogates(string, |py, s| camelize_str(py, s, uppercase_first_letter))
}

fn camelize_str(py: Python<'_>, string: &str, uppercase_first_letter: bool) -> PyResult<String> {
    let upper = upper_camelize(py, string)?;
    if uppercase_first_letter {
        return Ok(upper);
    }
    let head: String = string.chars().take(1).collect();
    let tail: String = upper.chars().skip(1).collect();
    Ok(format!("{}{tail}", py_lower(py, &head)?))
}

/// Uppercase each character (other than `\n`, which `.` does not match) that
/// starts the string or follows an underscore, consuming the underscore.
/// Matches never overlap, so `a__b` yields `A_b`.
fn upper_camelize(py: Python<'_>, s: &str) -> PyResult<String> {
    let mut out = String::with_capacity(s.len());
    let mut buf = [0u8; 4];
    let mut chars = s.chars().peekable();
    if let Some(first) = chars.next_if(|&c| c != '\n') {
        out.push_str(&py_upper(py, first.encode_utf8(&mut buf))?);
    }
    while let Some(c) = chars.next() {
        match chars.peek() {
            Some(&next) if c == '_' && next != '\n' => {
                chars.next();
                out.push_str(&py_upper(py, next.encode_utf8(&mut buf))?);
            }
            _ => out.push(c),
        }
    }
    Ok(out)
}

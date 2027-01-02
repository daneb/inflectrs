//! Ports of upstream `transliterate` and `parameterize`.

use pyo3::prelude::*;
use pyo3::types::PyString;

use crate::pystr::{py_lower, py_nfkd};

/// Replace non-ASCII characters with an ASCII approximation. If no
/// approximation exists, the non-ASCII character is ignored.
///
/// Upstream: NFKD-normalize, then `encode('ascii', 'ignore')`.
#[pyfunction]
pub fn transliterate(string: &Bound<'_, PyString>) -> PyResult<String> {
    ascii_fold(string.py(), &string.to_string_lossy())
}

/// NFKD-normalize with the running interpreter's `unicodedata`, then drop
/// every non-ASCII character. Callers pass `to_string_lossy()` text: lone
/// surrogates become U+FFFD there, which (like the surrogate upstream) has no
/// decomposition and is dropped here.
fn ascii_fold(py: Python<'_>, s: &str) -> PyResult<String> {
    if s.is_ascii() {
        return Ok(s.to_owned());
    }
    Ok(py_nfkd(py, s)?.chars().filter(char::is_ascii).collect())
}

/// Replace special characters in a string so that it may be used as part of a
/// 'pretty' URL.
#[pyfunction]
#[pyo3(signature = (string, separator = "-"))]
pub fn parameterize(string: &Bound<'_, PyString>, separator: &str) -> PyResult<String> {
    let py = string.py();
    let ascii = ascii_fold(py, &string.to_string_lossy())?;
    let mut result = replace_unwanted(&ascii, separator);
    if !separator.is_empty() {
        let sep: Vec<char> = separator.chars().collect();
        result = squeeze_separator(&result.chars().collect::<Vec<_>>(), &sep);
        result = strip_separator(&result.chars().collect::<Vec<_>>(), &sep);
    }
    py_lower(py, &result)
}

/// Upstream `re.sub(r"(?i)[^a-z0-9\-_]+", separator, string)` on ASCII input.
fn replace_unwanted(s: &str, separator: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_run = false;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
            out.push(c);
            in_run = false;
        } else if !in_run {
            out.push_str(separator);
            in_run = true;
        }
    }
    out
}

/// Upstream `re.sub(re.escape(sep) + "{2,}", sep, string)`: the quantifier
/// binds to the separator's last character only.
fn squeeze_separator(s: &[char], sep: &[char]) -> String {
    let (last, prefix) = sep.split_last().expect("separator is non-empty");
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s[i..].starts_with(prefix) {
            let start = i + prefix.len();
            let repeats = s[start..].iter().take_while(|&c| c == last).count();
            if repeats >= 2 {
                out.extend(sep);
                i = start + repeats;
                continue;
            }
        }
        out.push(s[i]);
        i += 1;
    }
    out
}

/// Upstream `re.sub(r"(?i)^sep|sep$", "", string)`, where `$` matches at the
/// end or just before a trailing newline.
fn strip_separator(s: &[char], sep: &[char]) -> String {
    let len = s.len();
    let at_end = |end: usize| end == len || (end + 1 == len && s[len - 1] == '\n');
    let mut out = String::with_capacity(len);
    let mut i = 0;
    while i < len {
        let end = i + sep.len();
        let matched = end <= len
            && s[i..end].iter().zip(sep).all(|(&a, &b)| chars_eq_ignorecase(a, b));
        if matched && (i == 0 || at_end(end)) {
            i = end;
            continue;
        }
        out.push(s[i]);
        i += 1;
    }
    out
}

/// Python `re` IGNORECASE equality for single characters.
fn chars_eq_ignorecase(a: char, b: char) -> bool {
    a == b || fold(a) == fold(b)
}

fn fold(c: char) -> char {
    match c {
        '\u{212A}' => 'k',
        '\u{017F}' => 's',
        _ => {
            let mut lower = c.to_lowercase();
            match (lower.next(), lower.next()) {
                (Some(l), None) => l,
                _ => c,
            }
        }
    }
}

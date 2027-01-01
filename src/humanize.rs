//! Port of upstream `humanize`.

use pyo3::prelude::*;
use pyo3::types::PyString;

use crate::pystr::{is_py_word, py_upper};
use crate::surrogates::preserving_surrogates;

/// Capitalize the first word and turn underscores into spaces and strip a
/// trailing ``"_id"``, like Rails, to create pretty output.
///
/// Upstream: strip `_id$`, replace `_` with ` `, lowercase every
/// `(?i)[a-z\d]*` run, then uppercase a leading `\w` character.
#[pyfunction]
pub fn humanize<'py>(word: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyString>> {
    preserving_surrogates(word, humanize_str)
}

/// `humanize` on a Rust string, for callers that already hold one.
pub fn humanize_str(py: Python<'_>, word: &str) -> PyResult<String> {
    let spaced = strip_trailing_id(word).replace('_', " ");
    let lowered = lower_ignorecase_ascii_letters(&spaced);
    capitalize_first_word_char(py, &lowered)
}

/// Python `re.sub(r"_id$", "", word)`: `$` matches at the end or just before
/// a final newline, and only one match is possible without MULTILINE.
fn strip_trailing_id(word: &str) -> String {
    if let Some(stem) = word.strip_suffix("_id") {
        return stem.to_owned();
    }
    if let Some(stem) = word.strip_suffix("_id\n") {
        return format!("{stem}\n");
    }
    word.to_owned()
}

/// Lowercase the characters matched by Python's `(?i)[a-z\d]`. Digits are
/// unchanged by `lower()`, so only letters that case-fold into `a-z` change.
fn lower_ignorecase_ascii_letters(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'A'..='Z' => out.push(c.to_ascii_lowercase()),
            '\u{212A}' => out.push('k'),
            '\u{0130}' => out.push_str("i\u{0307}"),
            _ => out.push(c),
        }
    }
    out
}

/// Python `re.sub(r"^\w", lambda m: m.group(0).upper(), word)`.
fn capitalize_first_word_char(py: Python<'_>, s: &str) -> PyResult<String> {
    let Some(first) = s.chars().next() else {
        return Ok(String::new());
    };
    if !is_py_word(py, first)? {
        return Ok(s.to_owned());
    }
    let (head, rest) = s.split_at(first.len_utf8());
    Ok(format!("{}{rest}", py_upper(py, head)?))
}

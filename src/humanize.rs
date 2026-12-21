//! Port of upstream `humanize`.

use pyo3::prelude::*;
use pyo3::types::PyString;

/// Capitalize the first word and turn underscores into spaces and strip a
/// trailing ``"_id"``, like Rails, to create pretty output.
///
/// Upstream: strip `_id$`, replace `_` with ` `, lowercase every
/// `(?i)[a-z\d]*` run, then uppercase a leading `\w` character.
#[pyfunction]
pub fn humanize(word: &Bound<'_, PyString>) -> PyResult<String> {
    let py = word.py();
    let word = word.to_str()?;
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
    let rest = &s[first.len_utf8()..];
    if first.is_ascii() {
        if first.is_ascii_alphanumeric() || first == '_' {
            return Ok(format!("{}{rest}", first.to_ascii_uppercase()));
        }
        return Ok(s.to_owned());
    }
    let mut buf = [0u8; 4];
    let head = PyString::new(py, first.encode_utf8(&mut buf));
    if !head.call_method0("isalnum")?.extract::<bool>()? {
        return Ok(s.to_owned());
    }
    let upper: String = head.call_method0("upper")?.extract()?;
    Ok(format!("{upper}{rest}"))
}

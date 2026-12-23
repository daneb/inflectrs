//! Port of upstream `titleize`.

use pyo3::exceptions::PyUnicodeEncodeError;
use pyo3::prelude::*;
use pyo3::types::{PyList, PyString};

use crate::humanize::humanize;
use crate::pystr::{is_py_decimal, is_py_word, py_capitalize, py_lower, py_title};
use crate::underscore::underscore;

/// Capitalize all the words and replace some characters in the string to
/// create a nicer looking title. Ordinal suffixes (1st, 2nd, ...) stay
/// lowercase.
#[pyfunction]
pub fn titleize<'py>(word: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyString>> {
    let py = word.py();
    match word.to_str() {
        Ok(s) => return Ok(PyString::new(py, &titleize_str(py, s)?)),
        Err(e) if e.is_instance_of::<PyUnicodeEncodeError>(py) => {}
        Err(e) => return Err(e),
    }

    // Surrogates are non-word characters, like U+FFFD. Process the whole
    // string so that _id is stripped only at the true end, then restore
    // all markers (including any original U+FFFD) in order.
    let re = py.import("re")?;
    let pattern = r"[\ud800-\udfff\ufffd]";
    let originals = re.call_method1("findall", (pattern, word))?;
    let masked = re.call_method1("sub", (pattern, "\u{fffd}", word))?;
    let titled = titleize_str(py, masked.cast::<PyString>()?.to_str()?)?;
    let parts = PyList::empty(py);
    for (i, part) in titled.split('\u{fffd}').enumerate() {
        if i > 0 {
            parts.append(originals.get_item(i - 1)?)?;
        }
        parts.append(part)?;
    }
    Ok(PyString::new(py, "")
        .call_method1("join", (parts,))?
        .cast_into::<PyString>()?)
}

fn titleize_str(py: Python<'_>, word: &str) -> PyResult<String> {
    let word = lower_ordinals(py, word)?;
    let underscored = underscore(&PyString::new(py, &word))?;
    let humanized = humanize(&PyString::new(py, &underscored))?;
    let titled = py_title(py, &humanized)?;
    let capitalized = capitalize_word_starts(py, &titled)?;
    lower_ordinals(py, &capitalized)
}

/// Python `re.sub(r"\b('?\w)", lambda m: m.group(1).capitalize(), s)`.
fn capitalize_word_starts(py: Python<'_>, s: &str) -> PyResult<String> {
    let chars: Vec<char> = s.chars().collect();
    let words = chars
        .iter()
        .map(|&c| is_py_word(py, c))
        .collect::<PyResult<Vec<bool>>>()?;
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        let at_boundary = (i > 0 && words[i - 1]) != words[i];
        let len = if !at_boundary {
            0
        } else if chars[i] == '\'' && words.get(i + 1) == Some(&true) {
            2
        } else if words[i] {
            1
        } else {
            0
        };
        if len == 0 {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let group: String = chars[i..i + len].iter().collect();
        out.push_str(&py_capitalize(py, &group)?);
        i += len;
    }
    Ok(out)
}

/// Lowercase every match of Python
/// `(?<!\d)\d+(?i:st|nd|rd|th)(?=$|[\W_]|[A-Z][a-z])`.
fn lower_ordinals(py: Python<'_>, s: &str) -> PyResult<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        if !is_py_decimal(py, chars[i])? {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let mut end = i + 1;
        while end < chars.len() && is_py_decimal(py, chars[end])? {
            end += 1;
        }
        let matched_end = end + 2;
        let is_ordinal = has_ordinal_suffix(&chars[end..])
            && ordinal_lookahead(py, &chars[matched_end..])?;
        let stop = if is_ordinal { matched_end } else { end };
        let run: String = chars[i..stop].iter().collect();
        if is_ordinal {
            out.push_str(&py_lower(py, &run)?);
        } else {
            out.push_str(&run);
        }
        i = stop;
    }
    Ok(out)
}

/// Python `(?i:st|nd|rd|th)` at the start of `rest`.
fn has_ordinal_suffix(rest: &[char]) -> bool {
    let fold = |c: char| match c {
        '\u{017F}' => 's',
        _ => c.to_ascii_lowercase(),
    };
    match rest {
        [a, b, ..] => matches!(
            (fold(*a), fold(*b)),
            ('s', 't') | ('n', 'd') | ('r', 'd') | ('t', 'h')
        ),
        _ => false,
    }
}

/// Python `(?=$|[\W_]|[A-Z][a-z])` at the start of `rest`.
fn ordinal_lookahead(py: Python<'_>, rest: &[char]) -> PyResult<bool> {
    Ok(match rest {
        [] | ['\n'] => true,
        [a, b, ..] if a.is_ascii_uppercase() && b.is_ascii_lowercase() => true,
        [c, ..] => *c == '_' || !is_py_word(py, *c)?,
    })
}

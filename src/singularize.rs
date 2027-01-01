//! Port of upstream `singularize`.

use std::sync::OnceLock;

use pyo3::prelude::*;
use pyo3::types::PyString;

use crate::pluralize::{case_insensitive, Rule, IRREGULARS};
use crate::pystr::is_py_word;
use crate::surrogates::preserving_surrogates;

/// Upstream `SINGULARS` before the irregulars are inserted, in Python syntax.
const SINGULARS: [(&str, &str); 34] = [
    (r"(?i)(database)s$", r"\1"),
    (r"(?i)(quiz)zes$", r"\1"),
    (r"(?i)(matr)ices$", r"\1ix"),
    (r"(?i)(vert|ind)ices$", r"\1ex"),
    (r"(?i)(passer)sby$", r"\1by"),
    (r"(?i)^(ox)en", r"\1"),
    (r"(?i)(alias|status|bias|atlas|(?:^|_)gas)(es)?$", r"\1"),
    (r"(?i)(octop|vir)(us|i)$", r"\1us"),
    (r"(?i)^(a)x[ie]s$", r"\1xis"),
    (r"(?i)(cris|test)(is|es)$", r"\1is"),
    (r"(?i)(shoe)s$", r"\1"),
    (r"(?i)(o)es$", r"\1"),
    (r"(?i)(bus)(es)?$", r"\1"),
    (r"(?i)(m|l)ice$", r"\1ouse"),
    (r"(?i)(x|ch|ss|sh)es$", r"\1"),
    (r"(?i)(m)ovies$", r"\1ovie"),
    (r"(?i)(s)eries$", r"\1eries"),
    (r"(?i)([^aeiouy]|qu)ies$", r"\1y"),
    (r"(?i)(reserve)s$", r"\1"),
    (r"(?i)([lr])ves$", r"\1f"),
    (r"(?i)(tive)s$", r"\1"),
    (r"(?i)(hive)s$", r"\1"),
    (r"(?i)([^f])ves$", r"\1fe"),
    (r"(?i)(t)he(sis|ses)$", r"\1hesis"),
    (r"(?i)(s)ynop(sis|ses)$", r"\1ynopsis"),
    (r"(?i)(p)rogno(sis|ses)$", r"\1rognosis"),
    (r"(?i)(p)arenthe(sis|ses)$", r"\1arenthesis"),
    (r"(?i)(d)iagno(sis|ses)$", r"\1iagnosis"),
    (r"(?i)(b)a(sis|ses)$", r"\1asis"),
    (r"(?i)(a)naly(sis|ses)$", r"\1nalysis"),
    (r"(?i)([ti])a$", r"\1um"),
    (r"(?i)(n)ews$", r"\1ews"),
    (r"(?i)(ss)$", r"\1"),
    (r"(?i)s$", ""),
];

/// The singular rules one `_irregular(singular, plural)` call inserts, front first.
fn irregular_rules(singular: &str, plural: &str) -> Vec<Rule> {
    let (s0, s_rest) = singular.split_at(1);
    let (p0, p_rest) = plural.split_at(1);
    if s0.eq_ignore_ascii_case(p0) {
        return vec![Rule::new(
            &format!("(?i)({p0}){p_rest}$"),
            &format!(r"\1{s_rest}"),
        )];
    }
    let p_ci = case_insensitive(p_rest);
    [p0.to_ascii_lowercase(), p0.to_ascii_uppercase()]
        .iter()
        .zip([s0.to_ascii_lowercase(), s0.to_ascii_uppercase()])
        .map(|(p_first, s_first)| {
            Rule::new(&format!("{p_first}{p_ci}$"), &format!("{s_first}{s_rest}"))
        })
        .collect()
}

/// Upstream `SINGULARS` after every irregular has been inserted at the front.
fn singulars() -> &'static [Rule] {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    RULES.get_or_init(|| {
        let irregulars = IRREGULARS
            .iter()
            .rev()
            .flat_map(|(singular, plural)| irregular_rules(singular, plural));
        let regulars = SINGULARS.iter().map(|(rule, repl)| Rule::new(rule, repl));
        irregulars.chain(regulars).collect()
    })
}

/// Case-insensitive equality of two characters, as under Python's `(?i)`.
fn chars_match(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase()) || py_fold(a) == py_fold(b)
}

/// Python `re` folds U+0130 and U+0131 to `i` and U+017F to `s` under `(?i)`.
fn py_fold(c: char) -> char {
    match c {
        'I' | '\u{130}' | '\u{131}' => 'i',
        'S' | '\u{17F}' => 's',
        _ => c,
    }
}

/// Upstream `re.search(r'(?i)\b(%s)\Z' % entry, word)` for a literal `entry`.
fn ends_with_word(py: Python<'_>, word: &str, entry: &str) -> PyResult<bool> {
    let mut word_chars = word.chars();
    for expected in entry.chars().rev() {
        match word_chars.next_back() {
            Some(actual) if chars_match(actual, expected) => {}
            _ => return Ok(false),
        }
    }
    let before = word_chars.next_back();
    let first = entry.chars().next();
    let is_word = |c: Option<char>| c.map_or(Ok(false), |c| is_py_word(py, c));
    Ok(is_word(before)? != is_word(first)?)
}

/// Whether `entry` has no regex metacharacters, so literal matching gives the same result.
fn is_plain(entry: &str) -> bool {
    entry
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_'))
}

/// Upstream `re.search(r'(?i)\b(%s)\Z' % entry, word)`, run by Python's `re`.
fn ends_with_pattern(re: &Bound<'_, PyModule>, word: &str, entry: &str) -> PyResult<bool> {
    let pattern = format!(r"(?i)\b({entry})\Z");
    Ok(!re.call_method1("search", (pattern, word))?.is_none())
}

/// Whether `word` ends in any entry of the current `inflectrs.UNCOUNTABLES`.
fn is_uncountable(py: Python<'_>, word: &str) -> PyResult<bool> {
    let uncountables = PyModule::import(py, "inflectrs")?.getattr("UNCOUNTABLES")?;
    let mut re = None;
    for entry in uncountables.try_iter()? {
        let entry = entry?.str()?;
        let entry = entry.to_cow()?;
        let matched = if is_plain(&entry) {
            ends_with_word(py, word, &entry)?
        } else {
            let re = match &re {
                Some(re) => re,
                None => re.insert(PyModule::import(py, "re")?),
            };
            ends_with_pattern(re, word, &entry)?
        };
        if matched {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Return the singular form of a word, the reverse of `pluralize`.
#[pyfunction]
pub fn singularize<'py>(word: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyString>> {
    preserving_surrogates(word, singularize_str)
}

/// Upstream `singularize` on a string that is already valid UTF-8.
fn singularize_str(py: Python<'_>, word: &str) -> PyResult<String> {
    if is_uncountable(py, word)? {
        return Ok(word.to_owned());
    }
    let singular = singulars().iter().find_map(|rule| rule.substitute(word));
    Ok(singular.unwrap_or_else(|| word.to_owned()))
}

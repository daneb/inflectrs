//! Ports of upstream `UNCOUNTABLES`, the irregular words and `pluralize`.

use std::sync::OnceLock;

use pyo3::prelude::*;
use pyo3::types::PyString;
use regex::{Captures, Regex};

use crate::pystr::py_lower;
use crate::surrogates::preserving_surrogates;

/// Upstream `UNCOUNTABLES`, exposed on the module as a mutable `set`.
pub const UNCOUNTABLES: [&str; 11] = [
    "equipment", "fish", "information", "jeans", "money", "pasta", "rice", "series", "sheep",
    "species", "diabetes",
];

/// Upstream `PLURALS` before the irregulars are inserted, in Python syntax.
const PLURALS: [(&str, &str); 23] = [
    (r"(?i)(quiz)$", r"\1zes"),
    (r"(?i)^(oxen)$", r"\1"),
    (r"(?i)^(ox)$", r"\1en"),
    (r"(?i)(m|l)ice$", r"\1ice"),
    (r"(?i)(m|l)ouse$", r"\1ice"),
    (r"(?i)(passer)s?by$", r"\1sby"),
    (r"(?i)(matr|vert|ind)(?:ix|ex)$", r"\1ices"),
    (r"(?i)(x|ch|ss|sh)$", r"\1es"),
    (r"(?i)([^aeiouy]|qu)y$", r"\1ies"),
    (r"(?i)(hive)$", r"\1s"),
    (r"(?i)([lr])f$", r"\1ves"),
    (r"(?i)([^f])fe$", r"\1ves"),
    (r"(?i)sis$", "ses"),
    (r"(?i)([ti])a$", r"\1a"),
    (r"(?i)([ti])um$", r"\1a"),
    (r"(?i)(buffal|potat|tomat)o$", r"\1oes"),
    (r"(?i)(bu)s$", r"\1ses"),
    (r"(?i)(alias|status|bias|atlas|(?:^|_)gas)$", r"\1es"),
    (r"(?i)(octop|vir)i$", r"\1i"),
    (r"(?i)(octop|vir)us$", r"\1i"),
    (r"(?i)^(ax|test)is$", r"\1es"),
    (r"(?i)s$", "s"),
    (r"$", "s"),
];

/// Upstream `_irregular(singular, plural)` calls, in call order.
pub(crate) const IRREGULARS: [(&str, &str); 11] = [
    ("person", "people"),
    ("man", "men"),
    ("human", "humans"),
    ("child", "children"),
    ("sex", "sexes"),
    ("move", "moves"),
    ("cow", "kine"),
    ("zombie", "zombies"),
    ("goose", "geese"),
    ("mongoose", "mongooses"),
    ("foot", "feet"),
];

/// One `(rule, replacement)` pair compiled for the Rust `regex` crate.
pub(crate) struct Rule {
    regex: Regex,
    replacement: String,
    end_anchored: bool,
}

impl Rule {
    /// Translate a Python pattern (usually `$`-terminated) and `\1` replacement.
    pub(crate) fn new(pattern: &str, replacement: &str) -> Self {
        let (body, end_anchored) = match pattern.strip_suffix('$') {
            Some(body) => (body, true),
            None => (pattern, false),
        };
        let body = match body.strip_prefix("(?i)") {
            Some(rest) => format!("(?i){}", python_ignorecase_i(rest)),
            None => body.to_owned(),
        };
        let anchor = if end_anchored { r"\z" } else { "" };
        Rule {
            regex: Regex::new(&format!("{body}{anchor}")).expect("valid inflection rule"),
            replacement: replacement.replace(r"\1", "${1}"),
            end_anchored,
        }
    }

    /// Python `re.sub(rule, replacement, word)` when the rule matches, where
    /// `$` matches just before a final newline as well as at the very end.
    pub(crate) fn substitute(&self, word: &str) -> Option<String> {
        if !self.end_anchored {
            return self.regex.is_match(word).then(|| {
                self.regex
                    .replace_all(word, self.replacement.as_str())
                    .into_owned()
            });
        }
        let before_newline = word
            .strip_suffix('\n')
            .and_then(|stem| self.regex.captures(stem));
        let resume = before_newline.as_ref().map_or(0, |c| whole(c).end());
        let at_end = self.regex.captures_at(word, resume);
        if before_newline.is_none() && at_end.is_none() {
            return None;
        }
        let mut out = String::with_capacity(word.len() + 8);
        let mut last = 0;
        for caps in [before_newline, at_end].into_iter().flatten() {
            out.push_str(&word[last..whole(&caps).start()]);
            caps.expand(&self.replacement, &mut out);
            last = whole(&caps).end();
        }
        out.push_str(&word[last..]);
        Some(out)
    }
}

fn whole<'h>(caps: &Captures<'h>) -> regex::Match<'h> {
    caps.get(0).expect("group 0 always participates")
}

/// Under Python's `(?i)`, `i` also matches U+0130 and U+0131, which Unicode
/// simple case folding (used by the `regex` crate) does not include.
fn python_ignorecase_i(pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len() + 16);
    let mut in_class = false;
    for c in pattern.chars() {
        match c {
            '[' => in_class = true,
            ']' => in_class = false,
            'i' if in_class => {
                out.push_str("i\u{0130}\u{0131}");
                continue;
            }
            'i' => {
                out.push_str("[i\u{0130}\u{0131}]");
                continue;
            }
            _ => {}
        }
        out.push(c);
    }
    out
}

/// Upstream `caseinsensitive`: `[xX]` for every character.
pub(crate) fn case_insensitive(s: &str) -> String {
    s.chars()
        .map(|c| format!("[{c}{}]", c.to_ascii_uppercase()))
        .collect()
}

/// The rules one `_irregular(singular, plural)` call inserts, front first.
fn irregular_rules(singular: &str, plural: &str) -> Vec<Rule> {
    let (s0, s_rest) = singular.split_at(1);
    let (p0, p_rest) = plural.split_at(1);
    if s0.eq_ignore_ascii_case(p0) {
        let replacement = format!(r"\1{p_rest}");
        return vec![
            Rule::new(&format!("(?i)({p0}){p_rest}$"), &replacement),
            Rule::new(&format!("(?i)({s0}){s_rest}$"), &replacement),
        ];
    }
    let (lower, upper) = (p0.to_ascii_lowercase(), p0.to_ascii_uppercase());
    let (s_ci, p_ci) = (case_insensitive(s_rest), case_insensitive(p_rest));
    let (lower_plural, upper_plural) = (format!("{lower}{p_rest}"), format!("{upper}{p_rest}"));
    vec![
        Rule::new(&format!("{lower}{p_ci}$"), &lower_plural),
        Rule::new(&format!("{upper}{p_ci}$"), &upper_plural),
        Rule::new(&format!("{}{s_ci}$", s0.to_ascii_lowercase()), &lower_plural),
        Rule::new(&format!("{}{s_ci}$", s0.to_ascii_uppercase()), &upper_plural),
    ]
}

/// Upstream `PLURALS` after every irregular has been inserted at the front.
fn plurals() -> &'static [Rule] {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    RULES.get_or_init(|| {
        let irregulars = IRREGULARS
            .iter()
            .rev()
            .flat_map(|(singular, plural)| irregular_rules(singular, plural));
        let regulars = PLURALS.iter().map(|(rule, repl)| Rule::new(rule, repl));
        irregulars.chain(regulars).collect()
    })
}

/// Upstream `word.lower() in UNCOUNTABLES`, reading the current module binding.
fn is_uncountable(py: Python<'_>, word: &str) -> PyResult<bool> {
    PyModule::import(py, "inflectrs")?
        .getattr("UNCOUNTABLES")?
        .contains(py_lower(py, word)?)
}

/// Upstream `pluralize` on a string that is already valid UTF-8.
pub(crate) fn pluralize_str(py: Python<'_>, word: &str) -> PyResult<String> {
    if word.is_empty() || is_uncountable(py, word)? {
        return Ok(word.to_owned());
    }
    let plural = plurals().iter().find_map(|rule| rule.substitute(word));
    Ok(plural.unwrap_or_else(|| word.to_owned()))
}

/// Return the plural form of a word.
#[pyfunction]
pub fn pluralize<'py>(word: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyString>> {
    preserving_surrogates(word, pluralize_str)
}

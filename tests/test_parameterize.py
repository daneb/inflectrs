"""Tests for parameterize, ported from inflection 0.6.1.

Upstream reference:

    def parameterize(string, separator='-'):
        string = transliterate(string)
        # Turn unwanted chars into the separator
        string = re.sub(r"(?i)[^a-z0-9\\-_]+", separator, string)
        if separator:
            re_sep = re.escape(separator)
            # No more than one of the separator in a row.
            string = re.sub(r'%s{2,}' % re_sep, separator, string)
            # Remove leading/trailing separator.
            string = re.sub(r"(?i)^%(sep)s|%(sep)s$" % {'sep': re_sep}, '', string)
        return string.lower()
"""

import unicodedata

import pytest

import inflectrs


@pytest.mark.parametrize(
    ("string", "separator", "expected"),
    [
        ("Donald E. Knuth", "-", "donald-e-knuth"),
        ("Donald E. Knuth", "_", "donald_e_knuth"),
        ("  --Hello,  World!--  ", "-", "hello-world"),
        ("Ünïcödé text", "+", "unicode+text"),
        ("a b c", "--", "a--b--c"),
        ("a b c", "", "abc"),
        ("a.b", ".", "a.b"),
        ("Random text with *(bad)* characters", "-", "random-text-with-bad-characters"),
        ("Trailing bad characters!@#", "-", "trailing-bad-characters"),
        ("!@#Leading bad characters", "-", "leading-bad-characters"),
        ("Squeeze   separators", "-", "squeeze-separators"),
        ("Test with + sign", "_", "test_with_sign"),
        ("", "-", ""),
    ],
)
def test_parameterize_matches_upstream(string, separator, expected):
    assert inflectrs.parameterize(string, separator) == expected


def test_parameterize_collapses_repeated_dashes():
    assert inflectrs.parameterize("a---b") == "a-b"


def test_parameterize_keeps_dashes_when_separator_is_underscore():
    assert inflectrs.parameterize("-a--b-", "_") == "-a--b-"


def test_parameterize_multichar_separator_repeat_applies_to_last_char_only():
    # re.escape("--") + "{2,}" == r"\-\-{2,}": only 3+ dashes collapse.
    assert inflectrs.parameterize("a---b", "--") == "a--b"


def test_parameterize_multichar_separator_keeps_exact_double():
    assert inflectrs.parameterize("a--b", "--") == "a--b"


def test_parameterize_strips_only_one_leading_and_trailing_separator():
    assert inflectrs.parameterize("__a__", "_") == "a"


def test_parameterize_strips_leading_and_trailing_separator_case_insensitively():
    assert inflectrs.parameterize("xax", "X") == "a"


def test_parameterize_treats_regex_metacharacter_separator_literally():
    assert inflectrs.parameterize("a b*c", "*") == "a*b*c"


def test_parameterize_dot_separator_does_not_match_any_char():
    assert inflectrs.parameterize(".ab.", ".") == "ab"


def test_parameterize_newline_separator_strips_trailing_newline():
    assert inflectrs.parameterize("a b!", "\n") == "a\nb"


def test_parameterize_empty_separator_keeps_dashes_and_underscores():
    assert inflectrs.parameterize("-a_ b-", "") == "-a_b-"


def test_parameterize_default_separator_is_dash():
    assert inflectrs.parameterize("Donald E. Knuth") == inflectrs.parameterize(
        "Donald E. Knuth", "-"
    )


def test_parameterize_default_separator_output():
    assert inflectrs.parameterize("Donald E. Knuth") == "donald-e-knuth"


def test_parameterize_is_exposed_on_module():
    assert callable(getattr(inflectrs, "parameterize", None))


def test_parameterize_accepts_keyword_arguments():
    assert (
        inflectrs.parameterize(string="Donald E. Knuth", separator="_")
        == "donald_e_knuth"
    )


def test_parameterize_accepts_string_keyword_without_separator():
    assert inflectrs.parameterize(string="Donald E. Knuth") == "donald-e-knuth"


def test_parameterize_accepts_positional_string_and_keyword_separator():
    assert inflectrs.parameterize("Donald E. Knuth", separator="+") == "donald+e+knuth"


def test_parameterize_returns_str():
    assert type(inflectrs.parameterize("Donald E. Knuth")) is str


def _upstream_transliterate(string):
    normalized = unicodedata.normalize("NFKD", string)
    return normalized.encode("ascii", "ignore").decode("ascii")


_ALL_NON_SURROGATE_CHARS = [
    chr(cp) for cp in range(0x110000) if not 0xD800 <= cp <= 0xDFFF
]


def test_parameterize_agrees_with_unicodedata_transliteration_for_every_char():
    differing = [
        f"U+{ord(c):04X}"
        for c in _ALL_NON_SURROGATE_CHARS
        if inflectrs.parameterize("a" + c + "b")
        != inflectrs.parameterize("a" + _upstream_transliterate(c) + "b")
    ]
    assert differing == []


def test_parameterize_returns_empty_string_for_only_a_lone_surrogate():
    assert inflectrs.parameterize("\ud800") == ""


def test_parameterize_drops_lone_surrogate_before_a_space():
    assert inflectrs.parameterize("Donald\ud800 E. Knuth") == "donald-e-knuth"


def test_parameterize_lone_surrogate_between_letters_produces_no_separator():
    assert inflectrs.parameterize("a\ud800b") == "ab"


def test_parameterize_leading_lone_surrogate_with_underscore_separator():
    assert inflectrs.parameterize("\ud800a b", "_") == "a_b"


@pytest.mark.parametrize("string", [None, 1])
def test_parameterize_raises_type_error_for_non_str_argument(string):
    with pytest.raises(TypeError):
        inflectrs.parameterize(string)

"""Tests for transliterate, ported from inflection 0.6.1.

Upstream reference:

    def transliterate(string):
        normalized = unicodedata.normalize('NFKD', string)
        return normalized.encode('ascii', 'ignore').decode('ascii')
"""

import unicodedata

import pytest

import inflectrs


@pytest.mark.parametrize(
    ("string", "expected"),
    [
        ("älämölö", "alamolo"),
        ("Ærøskøbing", "rskbing"),
        ("ﬁve ½", "five 12"),
        ("日本", ""),
        ("", ""),
        ("plain ASCII-text_1", "plain ASCII-text_1"),
        ("Ünïcödé", "Unicode"),
    ],
)
def test_transliterate_matches_upstream(string, expected):
    assert inflectrs.transliterate(string) == expected


def test_transliterate_is_exposed_on_module():
    assert callable(getattr(inflectrs, "transliterate", None))


def test_transliterate_accepts_string_keyword():
    assert inflectrs.transliterate(string="älämölö") == "alamolo"


def test_transliterate_returns_str():
    assert type(inflectrs.transliterate("älämölö")) is str


def _upstream_transliterate(string):
    normalized = unicodedata.normalize("NFKD", string)
    return normalized.encode("ascii", "ignore").decode("ascii")


_ALL_NON_SURROGATE_CHARS = [
    chr(cp) for cp in range(0x110000) if not 0xD800 <= cp <= 0xDFFF
]


def test_transliterate_matches_running_python_unicodedata_for_every_char():
    differing = [
        f"U+{ord(c):04X}: got {inflectrs.transliterate(c)!r}, "
        f"expected {_upstream_transliterate(c)!r}"
        for c in _ALL_NON_SURROGATE_CHARS
        if inflectrs.transliterate(c) != _upstream_transliterate(c)
    ]
    assert differing == []


def test_transliterate_drops_lone_surrogates_mixed_with_transliterable_chars():
    assert inflectrs.transliterate("\ud800älamölo\udfff") == "alamolo"


def test_transliterate_returns_empty_string_for_only_a_lone_surrogate():
    assert inflectrs.transliterate("\ud800") == ""


@pytest.mark.parametrize("string", [None, 1])
def test_transliterate_raises_type_error_for_non_str_argument(string):
    with pytest.raises(TypeError):
        inflectrs.transliterate(string)

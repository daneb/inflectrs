"""Tests for transliterate, ported from inflection 0.6.1.

Upstream reference:

    def transliterate(string):
        normalized = unicodedata.normalize('NFKD', string)
        return normalized.encode('ascii', 'ignore').decode('ascii')
"""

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


@pytest.mark.parametrize("string", [None, 1])
def test_transliterate_raises_type_error_for_non_str_argument(string):
    with pytest.raises(TypeError):
        inflectrs.transliterate(string)

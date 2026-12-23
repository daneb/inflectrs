"""Tests for dasherize, ported from inflection 0.6.1.

Upstream reference:

    def dasherize(word):
        return word.replace('_', '-')
"""

import pytest

import inflectrs


def test_dasherize_replaces_underscores():
    assert inflectrs.dasherize("puni_puni") == "puni-puni"


def test_dasherize_keeps_existing_dashes():
    assert inflectrs.dasherize("a_b-c") == "a-b-c"


def test_dasherize_returns_empty_string_for_empty_input():
    assert inflectrs.dasherize("") == ""


def test_dasherize_preserves_case_and_non_ascii():
    assert inflectrs.dasherize("Äpfel_Bäume") == "Äpfel-Bäume"


def test_dasherize_is_exposed_on_module():
    assert callable(getattr(inflectrs, "dasherize", None))


def test_dasherize_accepts_word_keyword():
    assert inflectrs.dasherize(word="puni_puni") == "puni-puni"


@pytest.mark.parametrize("word", [None, 1])
def test_dasherize_raises_type_error_for_non_str_argument(word):
    with pytest.raises(TypeError):
        inflectrs.dasherize(word)


def test_dasherize_without_argument_raises_type_error():
    with pytest.raises(TypeError):
        inflectrs.dasherize()


def test_dasherize_preserves_lone_surrogates():
    assert inflectrs.dasherize("\ud800_a\ufffd_b") == "\ud800-a\ufffd-b"

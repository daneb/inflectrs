"""Tests for underscore, ported from inflection 0.6.1.

Upstream reference:

    def underscore(word):
        word = re.sub(r"([A-Z]+)([A-Z][a-z])", r'\\1_\\2', word)
        word = re.sub(r"([a-z\\d])([A-Z])", r'\\1_\\2', word)
        word = word.replace("-", "_")
        return word.lower()
"""

import pytest

import inflectrs


def test_underscore_splits_camel_case():
    assert inflectrs.underscore("DeviceType") == "device_type"


def test_underscore_handles_leading_acronym():
    assert inflectrs.underscore("IOError") == "io_error"


def test_underscore_handles_acronym_followed_by_words():
    assert inflectrs.underscore("HTMLTidyGenerator") == "html_tidy_generator"


def test_underscore_splits_after_digit():
    assert inflectrs.underscore("Area51Controller") == "area51_controller"


def test_underscore_splits_after_non_ascii_decimal():
    assert inflectrs.underscore("Area٣Controller") == "area٣_controller"


def test_underscore_does_not_split_after_non_decimal_digit():
    assert inflectrs.underscore("Area²Controller") == "area²controller"


def test_underscore_turns_dashes_into_underscores():
    assert inflectrs.underscore("Product-Code") == "product_code"


def test_underscore_only_splits_ascii_boundaries_and_lowercases_unicode():
    assert inflectrs.underscore("ÄpfelBäume") == "äpfel_bäume"


def test_underscore_returns_empty_string_for_empty_input():
    assert inflectrs.underscore("") == ""


def test_underscore_lowercases_with_python_semantics():
    assert inflectrs.underscore("İ") == "İ".lower()


def test_underscore_is_exposed_on_module():
    assert callable(getattr(inflectrs, "underscore", None))


def test_underscore_accepts_word_keyword():
    assert inflectrs.underscore(word="DeviceType") == "device_type"


@pytest.mark.parametrize("word", [None, 1])
def test_underscore_raises_type_error_for_non_str_argument(word):
    with pytest.raises(TypeError):
        inflectrs.underscore(word)


def test_underscore_without_argument_raises_type_error():
    with pytest.raises(TypeError):
        inflectrs.underscore()


def test_underscore_preserves_lone_surrogates():
    assert inflectrs.underscore("\ud800A") == "\ud800a"
    assert inflectrs.underscore("a_b\ud800") == "a_b\ud800"


def test_underscore_splits_camel_case_around_lone_surrogates():
    assert inflectrs.underscore("\ud800FooBar\udfff-Baz") == "\ud800foo_bar\udfff_baz"


def test_underscore_preserves_replacement_characters_with_surrogates():
    assert inflectrs.underscore("a\ufffdB\ud800C") == "a\ufffdb\ud800c"

"""Tests for titleize, ported from inflection 0.6.1.

titleize composes humanize(underscore(word)), title-cases the result and
keeps ordinal suffixes (st/nd/rd/th) lowercase, matching
``(?<!\\d)\\d+(?i:st|nd|rd|th)(?=$|[\\W_]|[A-Z][a-z])``.
"""

import pytest

import inflectrs


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("man from the boondocks", "Man From The Boondocks"),
        ("x-men: the last stand", "X Men: The Last Stand"),
        ("TheManWithoutAPast", "The Man Without A Past"),
        ("raiders_of_the_lost_ark", "Raiders Of The Lost Ark"),
        ("2ND PART", "2nd Part"),
        ("the 21ST century", "The 21st Century"),
        ("o'neil's pub", "O'neil's Pub"),
        ("über café", "Über Café"),
    ],
)
def test_titleize_matches_upstream_table(word, expected):
    assert inflectrs.titleize(word) == expected


def test_titleize_returns_str():
    assert type(inflectrs.titleize("man from the boondocks")) is str


def test_titleize_returns_empty_string_for_empty_input():
    assert inflectrs.titleize("") == ""


def test_titleize_keeps_trailing_newline():
    assert inflectrs.titleize("the boondocks\n") == "The Boondocks\n"


def test_titleize_ordinal_before_trailing_newline_stays_lowercase():
    assert inflectrs.titleize("the 2ND\n") == "The 2nd\n"


def test_titleize_ordinal_at_end_of_string_stays_lowercase():
    assert inflectrs.titleize("the 3RD") == "The 3rd"


def test_titleize_ordinal_followed_by_underscore_stays_lowercase():
    assert inflectrs.titleize("4TH_floor") == "4th Floor"


def test_titleize_ordinal_followed_by_non_word_char_stays_lowercase():
    assert inflectrs.titleize("1ST-place") == "1st Place"


def test_titleize_ordinal_followed_by_upper_then_lower_stays_lowercase():
    assert inflectrs.titleize("2NDPart") == "2nd Part"


def test_titleize_digits_without_ordinal_suffix_are_unchanged():
    assert inflectrs.titleize("route 66") == "Route 66"


def test_titleize_digit_followed_by_letter_uses_python_title():
    assert inflectrs.titleize("2x") == "2X"


def test_titleize_suffix_followed_by_lowercase_letter_is_not_an_ordinal():
    assert inflectrs.titleize("2nds") == "2Nds"


def test_titleize_is_exposed_on_module():
    assert callable(getattr(inflectrs, "titleize", None))


def test_titleize_accepts_single_positional_argument():
    assert inflectrs.titleize("x") == "X"


def test_titleize_accepts_word_keyword():
    assert inflectrs.titleize(word="x") == "X"


def test_titleize_without_argument_raises_type_error():
    with pytest.raises(TypeError):
        inflectrs.titleize()


def test_titleize_with_too_many_arguments_raises_type_error():
    with pytest.raises(TypeError):
        inflectrs.titleize("x", "y")


@pytest.mark.parametrize("word", [None, 1])
def test_titleize_raises_type_error_for_non_str_argument(word):
    with pytest.raises(TypeError):
        inflectrs.titleize(word)


@pytest.mark.parametrize(
    "name",
    [
        "ordinal",
        "ordinalize",
        "underscore",
        "dasherize",
        "humanize",
        "camelize",
        "transliterate",
        "parameterize",
    ],
)
def test_previously_ported_functions_remain_exposed(name):
    assert callable(getattr(inflectrs, name, None))


def test_titleize_preserves_surrogates_and_replacement_characters():
    assert inflectrs.titleize("a_id\ud800myDog\ufffd2ND\udfffitem_id") == (
        "A Id\ud800My Dog\ufffd2nd\udfffItem"
    )

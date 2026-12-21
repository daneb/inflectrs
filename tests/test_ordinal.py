"""Tests for ordinal/ordinalize, ported from inflection 0.6.1.

Upstream reference:

    def ordinal(number):
        number = abs(int(number))
        if number % 100 in (11, 12, 13):
            return "th"
        return {1: "st", 2: "nd", 3: "rd"}.get(number % 10, "th")

    def ordinalize(number):
        return "{}{}".format(number, ordinal(number))
"""

import pytest

import inflectrs

BIG = 10**30 + 2


@pytest.mark.parametrize(
    ("number", "expected"),
    [(1, "st"), (2, "nd"), (3, "rd"), (4, "th")],
)
def test_ordinal_returns_basic_suffixes(number, expected):
    assert inflectrs.ordinal(number) == expected


@pytest.mark.parametrize("number", [11, 12, 13, 111, 1012, 1013])
def test_ordinal_returns_th_for_teens(number):
    assert inflectrs.ordinal(number) == "th"


@pytest.mark.parametrize(
    ("number", "expected"),
    [(1002, "nd"), (1003, "rd"), (-11, "th"), (-1021, "st")],
)
def test_ordinal_handles_large_and_negative_numbers(number, expected):
    assert inflectrs.ordinal(number) == expected


@pytest.mark.parametrize("number", [0, 10, 100, 4])
def test_ordinal_returns_th_for_zero_and_other_th_endings(number):
    assert inflectrs.ordinal(number) == "th"


def test_ordinal_handles_integers_larger_than_64_bits():
    assert inflectrs.ordinal(BIG) == "nd"


def test_ordinal_handles_negative_integers_larger_than_64_bits():
    assert inflectrs.ordinal(-BIG) == "nd"


@pytest.mark.parametrize(
    ("number", "expected"),
    [("22", "nd"), (1.5, "st"), (True, "st")],
)
def test_ordinal_accepts_int_coercible_arguments(number, expected):
    assert inflectrs.ordinal(number) == expected


def test_ordinal_raises_value_error_for_non_numeric_string():
    with pytest.raises(ValueError):
        inflectrs.ordinal("abc")


def test_ordinalize_raises_value_error_for_non_numeric_string():
    with pytest.raises(ValueError):
        inflectrs.ordinalize("abc")


@pytest.mark.parametrize("number", [None, [1]])
def test_ordinal_raises_type_error_for_non_coercible_argument(number):
    with pytest.raises(TypeError):
        inflectrs.ordinal(number)


@pytest.mark.parametrize("number", [None, [1]])
def test_ordinalize_raises_type_error_for_non_coercible_argument(number):
    with pytest.raises(TypeError):
        inflectrs.ordinalize(number)


@pytest.mark.parametrize(
    ("number", "expected"),
    [
        (1, "1st"),
        (2, "2nd"),
        (1002, "1002nd"),
        (1003, "1003rd"),
        (-11, "-11th"),
        (-1021, "-1021st"),
    ],
)
def test_ordinalize_appends_suffix_to_number(number, expected):
    assert inflectrs.ordinalize(number) == expected


def test_ordinalize_formats_string_argument_as_given():
    assert inflectrs.ordinalize("22") == "22nd"


def test_ordinalize_formats_float_argument_as_given():
    assert inflectrs.ordinalize(1.5) == "1.5st"


def test_ordinalize_formats_bool_argument_as_given():
    assert inflectrs.ordinalize(True) == "Truest"


def test_ordinalize_handles_integers_larger_than_64_bits():
    assert inflectrs.ordinalize(BIG) == str(BIG) + "nd"


def test_ordinal_accepts_number_keyword():
    assert inflectrs.ordinal(number=2) == "nd"


def test_ordinalize_accepts_number_keyword():
    assert inflectrs.ordinalize(number=2) == "2nd"


def test_ordinal_without_argument_raises_type_error():
    with pytest.raises(TypeError):
        inflectrs.ordinal()


def test_ordinalize_without_argument_raises_type_error():
    with pytest.raises(TypeError):
        inflectrs.ordinalize()

"""Tests for camelize, ported from inflection 0.6.1.

Upstream reference:

    def camelize(string, uppercase_first_letter=True):
        if uppercase_first_letter:
            return re.sub(r"(?:^|_)(.)", lambda m: m.group(1).upper(), string)
        else:
            return string[0].lower() + camelize(string)[1:]
"""

import pytest

import inflectrs


@pytest.mark.parametrize(
    ("args", "expected"),
    [
        (("device_type",), "DeviceType"),
        (("device_type", False), "deviceType"),
        (("io_error",), "IoError"),
        (("Capital",), "Capital"),
        (("_leading",), "_leading"),
        (("trailing_",), "Trailing_"),
        (("",), ""),
        (("", False), ""),
        (("über_straße",), "ÜberStraße"),
        (("a__b",), "A_b"),
    ],
)
def test_camelize_matches_upstream_table(args, expected):
    result = inflectrs.camelize(*args)
    assert result == expected
    assert type(result) is str


def test_camelize_is_exposed_on_module():
    assert callable(getattr(inflectrs, "camelize", None))


def test_camelize_defaults_to_upper_camel_case():
    assert inflectrs.camelize("device_type") == "DeviceType"


def test_camelize_positional_true_gives_upper_camel_case():
    assert inflectrs.camelize("device_type", True) == "DeviceType"


def test_camelize_keyword_true_gives_upper_camel_case():
    assert inflectrs.camelize("device_type", uppercase_first_letter=True) == "DeviceType"


def test_camelize_keyword_false_gives_lower_camel_case():
    assert inflectrs.camelize("device_type", uppercase_first_letter=False) == "deviceType"


def test_camelize_sharp_s_at_start_expands_to_ss():
    assert inflectrs.camelize("ß_x") == "SSX"


def test_camelize_sharp_s_after_underscore_expands_to_ss():
    assert inflectrs.camelize("x_ß") == "XSS"


def test_camelize_lower_mode_slices_upper_result_by_code_point():
    assert inflectrs.camelize("ß_x", False) == "ßSX"


def test_camelize_lower_mode_lowercases_non_ascii_first_letter():
    assert inflectrs.camelize("Über_straße", False) == "überStraße"


def test_camelize_does_not_consume_newline_after_leading_underscore():
    assert inflectrs.camelize("_\nab") == "_\nab"


def test_camelize_leading_newline_is_not_capitalized():
    assert inflectrs.camelize("\nfoo_bar") == "\nfooBar"


def test_camelize_keeps_trailing_newline():
    assert inflectrs.camelize("foo_bar\n") == "FooBar\n"


@pytest.mark.parametrize(
    ("args", "expected"),
    [
        (("device_type\ud800",), "DeviceType\ud800"),
        (("\ud800device_type",), "\ud800deviceType"),
        (("a_\udfffb",), "A\udfffb"),
        (("Device_type\ud800", False), "deviceType\ud800"),
        (("a�b\ud800_c",), "A�b\ud800C"),
    ],
    ids=["trailing", "leading", "after-underscore", "lower-camel", "with-fffd"],
)
def test_camelize_keeps_lone_surrogates(args, expected):
    result = inflectrs.camelize(*args)
    assert result == expected
    assert type(result) is str


@pytest.mark.parametrize(
    ("args", "expected"),
    [
        (("a_�b",), "A�b"),
        (("�_x",), "�X"),
        (("�_x", False), "�X"),
        (("a__b", False), "a_b"),
    ],
)
def test_camelize_without_surrogates_is_unchanged(args, expected):
    result = inflectrs.camelize(*args)
    assert result == expected
    assert type(result) is str


@pytest.mark.parametrize("value", [None, 123])
def test_camelize_raises_type_error_for_non_str_argument(value):
    with pytest.raises(TypeError):
        inflectrs.camelize(value)

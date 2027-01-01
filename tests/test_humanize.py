"""Tests for humanize, ported from inflection 0.6.1.

Upstream reference:

    def humanize(word):
        word = re.sub(r"_id$", "", word)
        word = word.replace('_', ' ')
        word = re.sub(r"(?i)([a-z\\d]*)", lambda m: m.group(1).lower(), word)
        word = re.sub(r"^\\w", lambda m: m.group(0).upper(), word)
        return word
"""

import pytest

import inflectrs


def test_humanize_turns_underscores_into_spaces_and_capitalizes():
    assert inflectrs.humanize("employee_salary") == "Employee salary"


def test_humanize_strips_trailing_id():
    assert inflectrs.humanize("author_id") == "Author"


def test_humanize_on_bare_id_returns_empty_string():
    assert inflectrs.humanize("_id") == ""


def test_humanize_strips_id_before_trailing_newline():
    assert inflectrs.humanize("author_id\n") == "Author\n"


def test_humanize_only_strips_id_at_end():
    assert inflectrs.humanize("author_id_x") == "Author id x"


def test_humanize_with_non_ascii_uppercase():
    assert inflectrs.humanize("ÜBER_cool") == "Über cool"


def test_humanize_returns_empty_string_for_empty_input():
    assert inflectrs.humanize("") == ""


def test_humanize_lowercases_ascii_letters_after_first():
    assert inflectrs.humanize("HELLO_WORLD") == "Hello world"


def test_humanize_lowercases_kelvin_sign_like_python_ignorecase():
    assert inflectrs.humanize("aK") == "Ak"


def test_humanize_uppercases_first_char_with_python_semantics():
    assert inflectrs.humanize("ß_x") == "SS x"


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("a\u0130", "Ai\u0307"),
        ("\u0130x", "I\u0307x"),
    ],
)
def test_humanize_lowercases_dotted_capital_i_to_two_characters(word, expected):
    assert inflectrs.humanize(word) == expected


@pytest.mark.parametrize(
    ("word", "expected"),
    [("\u2014foo_BAR", "\u2014foo bar"), ("\u20ac_id", "\u20ac")],
)
def test_humanize_keeps_non_ascii_first_char_that_is_not_a_word_char(word, expected):
    assert inflectrs.humanize(word) == expected


def test_humanize_does_not_capitalize_leading_space():
    assert inflectrs.humanize("_foo") == " foo"


def test_humanize_is_exposed_on_module():
    assert callable(getattr(inflectrs, "humanize", None))


def test_humanize_accepts_word_keyword():
    assert inflectrs.humanize(word="employee_salary") == "Employee salary"


@pytest.mark.parametrize("word", [None, 1])
def test_humanize_raises_type_error_for_non_str_argument(word):
    with pytest.raises(TypeError):
        inflectrs.humanize(word)


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("employee_salary\ud800", "Employee salary\ud800"),
        ("\ud800Author_id", "\ud800author"),
        ("Post\udfffTITLE_id\n", "Post\udffftitle\n"),
        ("a�B\ud800_c", "A�b\ud800 c"),
    ],
)
def test_humanize_keeps_lone_surrogates(word, expected):
    assert inflectrs.humanize(word) == expected


def test_humanize_with_lone_surrogate_returns_str():
    assert type(inflectrs.humanize("a_b\ud800")) is str


def test_humanize_without_surrogate_returns_str():
    assert type(inflectrs.humanize("a_b")) is str


def test_humanize_without_argument_raises_type_error():
    with pytest.raises(TypeError):
        inflectrs.humanize()

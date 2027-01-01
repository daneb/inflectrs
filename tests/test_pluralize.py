"""Tests for UNCOUNTABLES and pluralize, ported from inflection 0.6.1.

Upstream reference:

    def pluralize(word):
        if not word or word.lower() in UNCOUNTABLES:
            return word
        else:
            for rule, replacement in PLURALS:
                if re.search(rule, word):
                    return re.sub(rule, replacement, word)
            return word
"""

import inspect

import pytest

import inflectrs

DEFAULT_UNCOUNTABLES = {
    "equipment",
    "fish",
    "information",
    "jeans",
    "money",
    "pasta",
    "rice",
    "series",
    "sheep",
    "species",
    "diabetes",
}


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("post", "posts"),
        ("posts", "posts"),
        ("octopus", "octopi"),
        ("sheep", "sheep"),
        ("CamelOctopus", "CamelOctopi"),
        ("person", "people"),
        ("Person", "People"),
        ("cow", "kine"),
        ("child", "children"),
        ("quiz", "quizzes"),
        ("matrix", "matrices"),
        ("half", "halves"),
        ("knife", "knives"),
        ("status", "statuses"),
        ("natural_gas", "natural_gases"),
        ("", ""),
    ],
)
def test_pluralize_matches_upstream_table(word, expected):
    assert inflectrs.pluralize(word) == expected


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("saga", "sagas"),
        ("sagas", "sagas"),
        ("omegas", "omegas"),
        ("gas", "gases"),
        ("natural_gas", "natural_gases"),
        ("bias", "biases"),
        ("Atlas", "Atlases"),
        ("status", "statuses"),
    ],
)
def test_pluralize_es_rule_matches_upstream_for_gas_bias_atlas(word, expected):
    assert inflectrs.pluralize(word) == expected


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("goose", "geese"),
        ("geese", "geese"),
        ("mongoose", "mongooses"),
        ("foot", "feet"),
        ("Feet", "Feet"),
    ],
)
def test_pluralize_matches_upstream_for_added_irregulars(word, expected):
    assert inflectrs.pluralize(word) == expected


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("\ud800cat", "\ud800cats"),
        ("cat\ud800", "cat\ud800s"),
        ("a�\ud800 person", "a�\ud800 people"),
    ],
)
def test_pluralize_keeps_lone_surrogates(word, expected):
    assert inflectrs.pluralize(word) == expected


def test_pluralize_keeps_case_of_captured_group():
    assert inflectrs.pluralize("QUIZ") == "QUIZzes"


def test_pluralize_unicode_word_gets_s_suffix():
    assert inflectrs.pluralize("café") == "cafés"


def test_pluralize_dollar_matches_before_and_after_trailing_newline():
    # re.sub(r"$", "s", "post\n") matches twice.
    assert inflectrs.pluralize("post\n") == "posts\ns"


def test_pluralize_s_rule_matches_before_trailing_newline():
    assert inflectrs.pluralize("posts\n") == "posts\n"


def test_uncountables_is_a_set():
    assert type(inflectrs.UNCOUNTABLES) is set


def test_uncountables_has_upstream_words():
    assert inflectrs.UNCOUNTABLES == DEFAULT_UNCOUNTABLES


def test_pluralize_sees_in_place_add_to_uncountables():
    try:
        inflectrs.UNCOUNTABLES.add("post")
        assert inflectrs.pluralize("post") == "post"
    finally:
        inflectrs.UNCOUNTABLES.discard("post")


def test_pluralize_sees_in_place_remove_from_uncountables():
    inflectrs.UNCOUNTABLES.add("post")
    inflectrs.UNCOUNTABLES.remove("post")
    assert inflectrs.pluralize("post") == "posts"


def test_pluralize_honours_rebound_uncountables_for_new_word():
    original = inflectrs.UNCOUNTABLES
    try:
        inflectrs.UNCOUNTABLES = {"post"}
        assert inflectrs.pluralize("post") == "post"
    finally:
        inflectrs.UNCOUNTABLES = original


def test_pluralize_honours_rebound_uncountables_for_dropped_word():
    original = inflectrs.UNCOUNTABLES
    try:
        inflectrs.UNCOUNTABLES = {"post"}
        assert inflectrs.pluralize("sheep") == "sheeps"
    finally:
        inflectrs.UNCOUNTABLES = original


def test_pluralize_uses_original_uncountables_after_rebinding_back():
    original = inflectrs.UNCOUNTABLES
    inflectrs.UNCOUNTABLES = {"post"}
    inflectrs.UNCOUNTABLES = original
    assert (inflectrs.pluralize("post"), inflectrs.pluralize("sheep")) == (
        "posts",
        "sheep",
    )


@pytest.mark.parametrize("word", ["Sheep", "SHEEP", "FiSh"])
def test_pluralize_checks_uncountables_case_insensitively(word):
    assert inflectrs.pluralize(word) == word


@pytest.mark.parametrize("word", [None, 1, b"post", ["post"]])
def test_pluralize_raises_type_error_for_non_str_argument(word):
    with pytest.raises(TypeError):
        inflectrs.pluralize(word)


def test_pluralize_is_exposed_on_module():
    assert callable(getattr(inflectrs, "pluralize", None))


def test_pluralize_takes_single_parameter_named_word():
    assert list(inspect.signature(inflectrs.pluralize).parameters) == ["word"]


def test_pluralize_accepts_word_keyword():
    assert inflectrs.pluralize(word="post") == "posts"


def test_pluralize_returns_str():
    assert type(inflectrs.pluralize("post")) is str


@pytest.mark.parametrize(
    "name",
    [
        "__version__",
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
def test_earlier_exports_still_present(name):
    assert hasattr(inflectrs, name)

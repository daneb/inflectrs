"""Tests for tableize, ported from inflection 0.6.1.

Upstream reference:

    def tableize(word):
        return pluralize(underscore(word))
"""

import inspect

import pytest

import inflectrs


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("RawScaledScorer", "raw_scaled_scorers"),
        ("egg_and_ham", "egg_and_hams"),
        ("fancyCategory", "fancy_categories"),
        ("Person", "people"),
        ("BusinessSheep", "business_sheeps"),
    ],
)
def test_tableize_matches_upstream_examples(word, expected):
    assert inflectrs.tableize(word) == expected


def test_tableize_returns_str():
    assert type(inflectrs.tableize("RawScaledScorer")) is str


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("", ""),
        ("Sheep", "sheep"),
        ("equipment", "equipment"),
        ("Child", "children"),
        ("Admin::UserAccount", "admin::user_accounts"),
        ("a-b", "a_bs"),
        ("Café", "cafés"),
        ("ÀbcDef", "àbc_defs"),
        ("Post\n", "posts\ns"),
    ],
)
def test_tableize_matches_upstream_for_edge_inputs(word, expected):
    assert inflectrs.tableize(word) == expected


@pytest.mark.parametrize(
    "word",
    [
        "",
        "Sheep",
        "equipment",
        "Child",
        "Admin::UserAccount",
        "a-b",
        "Café",
        "ÀbcDef",
        "Post\n",
        "RawScaledScorer",
    ],
)
def test_tableize_equals_pluralize_of_underscore(word):
    assert inflectrs.tableize(word) == inflectrs.pluralize(inflectrs.underscore(word))


def test_tableize_sees_in_place_add_to_uncountables():
    try:
        inflectrs.UNCOUNTABLES.add("post")
        assert inflectrs.tableize("Post") == "post"
    finally:
        inflectrs.UNCOUNTABLES.discard("post")


def test_tableize_after_in_place_add_is_undone():
    inflectrs.UNCOUNTABLES.add("post")
    inflectrs.UNCOUNTABLES.discard("post")
    assert inflectrs.tableize("Post") == "posts"


def test_tableize_honours_rebound_uncountables():
    original = inflectrs.UNCOUNTABLES
    try:
        inflectrs.UNCOUNTABLES = {"post"}
        assert inflectrs.tableize("Post") == "post"
    finally:
        inflectrs.UNCOUNTABLES = original


def test_tableize_after_rebinding_back():
    original = inflectrs.UNCOUNTABLES
    inflectrs.UNCOUNTABLES = {"post"}
    inflectrs.UNCOUNTABLES = original
    assert inflectrs.tableize("Post") == "posts"


@pytest.mark.parametrize("word", [None, 1])
def test_tableize_raises_type_error_for_non_str_argument(word):
    with pytest.raises(TypeError):
        inflectrs.tableize(word)


def test_tableize_raises_type_error_with_no_arguments():
    with pytest.raises(TypeError):
        inflectrs.tableize()


def test_tableize_accepts_word_keyword():
    assert inflectrs.tableize(word="Person") == "people"


def test_tableize_takes_single_parameter_named_word():
    assert list(inspect.signature(inflectrs.tableize).parameters) == ["word"]

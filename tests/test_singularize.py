"""Tests for singularize, ported from inflection 0.6.1.

Expected values are hard-coded because upstream is not installed.
"""

import pytest

import inflectrs


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("posts", "post"),
        ("octopi", "octopus"),
        ("sheep", "sheep"),
        ("word", "word"),
        ("CamelOctopi", "CamelOctopus"),
        ("people", "person"),
        ("kine", "cow"),
        ("KINE", "Cow"),
        ("matrices", "matrix"),
        ("analyses", "analysis"),
        ("news", "news"),
        ("bus", "bus"),
        ("glasses", "glass"),
        ("", ""),
        ("gases", "gas"),
        ("natural_gases", "natural_gas"),
        ("biases", "bias"),
        ("Atlases", "Atlas"),
        ("reserves", "reserve"),
        ("nature_reserves", "nature_reserve"),
        ("geese", "goose"),
        ("mongooses", "mongoose"),
        ("feet", "foot"),
        ("sagas", "saga"),
        ("species", "species"),
        ("People", "Person"),
        ("POSTS", "POST"),
        ("posts\n", "post\n"),
        ("species\n", "specy\n"),
    ],
)
def test_singularize_matches_upstream_table(word, expected):
    assert inflectrs.singularize(word) == expected


def test_singularize_sees_in_place_add_to_uncountables():
    try:
        inflectrs.UNCOUNTABLES.add("posts")
        assert inflectrs.singularize("posts") == "posts"
    finally:
        inflectrs.UNCOUNTABLES.discard("posts")


def test_singularize_follows_rules_after_in_place_add_is_undone():
    inflectrs.UNCOUNTABLES.add("posts")
    inflectrs.UNCOUNTABLES.discard("posts")
    assert inflectrs.singularize("posts") == "post"


def test_singularize_honours_rebound_uncountables():
    original = inflectrs.UNCOUNTABLES
    try:
        inflectrs.UNCOUNTABLES = original | {"posts"}
        assert inflectrs.singularize("posts") == "posts"
    finally:
        inflectrs.UNCOUNTABLES = original


def test_singularize_uses_original_uncountables_after_rebinding_back():
    original = inflectrs.UNCOUNTABLES
    inflectrs.UNCOUNTABLES = original | {"posts"}
    inflectrs.UNCOUNTABLES = original
    assert inflectrs.singularize("posts") == "post"


def test_singularize_applies_rules_when_species_removed_from_uncountables():
    try:
        inflectrs.UNCOUNTABLES.discard("species")
        assert inflectrs.singularize("species") == "specy"
    finally:
        inflectrs.UNCOUNTABLES.add("species")


def test_singularize_keeps_species_after_it_is_restored():
    inflectrs.UNCOUNTABLES.discard("species")
    inflectrs.UNCOUNTABLES.add("species")
    assert inflectrs.singularize("species") == "species"


@pytest.mark.parametrize(
    "word",
    [
        "specıes",  # dotless i matches 'i' under Python (?i)
        "specİes",  # capital I with dot above matches 'i'
        "specieſ",  # long s matches 's'
        "jeanſ",  # long s matches 's'
    ],
)
def test_singularize_leaves_uncountable_with_python_casefold_letter_unchanged(word):
    assert inflectrs.singularize(word) == word


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("species", "species"),
        ("Species", "Species"),
        ("posts", "post"),
        ("people", "person"),
    ],
)
def test_singularize_keeps_existing_behaviour_for_ordinary_words(word, expected):
    assert inflectrs.singularize(word) == expected


@pytest.mark.parametrize("word", [None, 1, b"posts"])
def test_singularize_raises_type_error_for_non_str_argument(word):
    with pytest.raises(TypeError):
        inflectrs.singularize(word)

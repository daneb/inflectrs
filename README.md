# inflectrs

A Rust port of [inflection](https://github.com/jpvanhal/inflection), a port of the Ruby on Rails inflector to Python.
It has the same functions, with the same results as `inflection` 0.6.1 apart from the differences below.

```bash
pip install inflectrs
```

```python
import inflectrs

inflectrs.pluralize("octopus")          # "octopi"
inflectrs.singularize("people")         # "person"
inflectrs.tableize("RawScaledScorer")   # "raw_scaled_scorers"
inflectrs.parameterize("Donald E. Knuth")  # "donald-e-knuth"
```

Status: all the functions are ported, and all 517 of upstream's own tests pass. It needs Python 3.11 or
later. It was built by the [lightsOff](https://github.com/daneb/lightsOff) factory, in the steps listed in
[PORTING.md](https://github.com/daneb/inflectrs/blob/main/PORTING.md).

## Differences from inflection

* Upstream's `PLURALS` and `SINGULARS` rule lists aren't exposed, so you can't add your own rules. `UNCOUNTABLES` is,
  and you can add or remove words at runtime.
* `titleize`, `underscore` and `dasherize` preserve lone surrogates, such as `"\ud800"`. The other string functions
  raise `UnicodeEncodeError` for strings that contain them.

## Uncountable words

`UNCOUNTABLES` holds the words whose singular and plural are the same, and you can add your own. As in `inflection`,
`singularize` treats each entry as a regular expression, and `pluralize` compares it with the whole word. Never build
entries from untrusted input: a badly written pattern can make `singularize` very slow, and an invalid one makes it raise
`re.error`.

## Development

```bash
uv sync --locked --no-install-project
cargo fetch --locked
.venv/bin/maturin develop --uv
.venv/bin/python -m pytest -q
```

## Releasing

1. Set the new version in `Cargo.toml`, `pyproject.toml` and `tests/test_module.py`, run `cargo check` and `uv lock`
   to update the lockfiles, and merge that.
2. Tag the merged commit and push the tag: `git tag v0.1.0 && git push origin v0.1.0`.
3. The [release workflow](https://github.com/daneb/inflectrs/actions/workflows/release.yml) builds and tests the
   wheels, then publishes them to PyPI.

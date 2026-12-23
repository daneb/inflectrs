# inflectrs

A Rust port of [inflection](https://github.com/jpvanhal/inflection), a port of the Ruby on Rails inflector to Python.
It has the same functions, with the same results as `inflection` 0.6.1 apart from the differences below.

```python
import inflectrs

inflectrs.pluralize("octopus")          # "octopi"
inflectrs.singularize("people")         # "person"
inflectrs.tableize("RawScaledScorer")   # "raw_scaled_scorers"
inflectrs.parameterize("Donald E. Knuth")  # "donald-e-knuth"
```

Status: all the functions are ported, and all 517 of upstream's own tests pass. It isn't published to PyPI or
crates.io yet, so build it from source as shown below. It was built by the
[lightsOff](https://github.com/daneb/lightsOff) factory, in the steps listed in [PORTING.md](PORTING.md).

## Differences from inflection

* Upstream's `PLURALS` and `SINGULARS` rule lists aren't exposed, so you can't add your own rules. `UNCOUNTABLES` is,
  and you can add or remove words at runtime.
* `titleize`, `underscore` and `dasherize` preserve lone surrogates, such as `"\ud800"`. The other string functions
  raise `UnicodeEncodeError` for strings that contain them.

## Development

```bash
uv sync --locked --no-install-project
cargo fetch --locked
.venv/bin/maturin develop --uv
.venv/bin/python -m pytest -q
```

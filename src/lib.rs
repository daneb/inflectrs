use pyo3::prelude::*;
use pyo3::types::{PyInt, PySet};

mod camelize;
mod humanize;
mod parameterize;
mod pluralize;
mod pystr;
mod singularize;
mod surrogates;
mod tableize;
mod titleize;
mod underscore;

/// Return the suffix that should be added to a number to denote the position
/// in an ordered sequence such as 1st, 2nd, 3rd, 4th.
///
/// Mirrors upstream `abs(int(number))`, so any `int()`-coercible argument is
/// accepted, arbitrary-precision integers work, and `int()` errors propagate.
#[pyfunction]
fn ordinal(number: &Bound<'_, PyAny>) -> PyResult<&'static str> {
    let py = number.py();
    let integer = py.get_type::<PyInt>().call1((number,))?;
    let last_two: u8 = integer.call_method0("__abs__")?.rem(100)?.extract()?;
    if (11..=13).contains(&last_two) {
        return Ok("th");
    }
    Ok(match last_two % 10 {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    })
}

/// Turn a number into an ordinal string used to denote the position in an
/// ordered sequence such as 1st, 2nd, 3rd, 4th.
///
/// Like upstream `"{}{}".format(number, ordinal(number))`, the original
/// argument is formatted as given rather than its `int()` conversion.
#[pyfunction]
fn ordinalize(number: &Bound<'_, PyAny>) -> PyResult<String> {
    let py = number.py();
    let formatted: String = PyModule::import(py, "builtins")?
        .getattr("format")?
        .call1((number,))?
        .extract()?;
    Ok(format!("{formatted}{}", ordinal(number)?))
}

/// A Rust port of the Python `inflection` library.
#[pymodule]
fn inflectrs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_function(wrap_pyfunction!(ordinal, m)?)?;
    m.add_function(wrap_pyfunction!(ordinalize, m)?)?;
    m.add_function(wrap_pyfunction!(underscore::py_underscore, m)?)?;
    m.add_function(wrap_pyfunction!(underscore::py_dasherize, m)?)?;
    m.add_function(wrap_pyfunction!(humanize::humanize, m)?)?;
    m.add_function(wrap_pyfunction!(camelize::camelize, m)?)?;
    m.add_function(wrap_pyfunction!(titleize::titleize, m)?)?;
    m.add_function(wrap_pyfunction!(parameterize::transliterate, m)?)?;
    m.add_function(wrap_pyfunction!(parameterize::parameterize, m)?)?;
    m.add("UNCOUNTABLES", PySet::new(m.py(), pluralize::UNCOUNTABLES)?)?;
    m.add_function(wrap_pyfunction!(pluralize::pluralize, m)?)?;
    m.add_function(wrap_pyfunction!(singularize::singularize, m)?)?;
    m.add_function(wrap_pyfunction!(tableize::tableize, m)?)?;
    Ok(())
}

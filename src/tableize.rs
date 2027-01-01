//! Port of upstream `tableize`.

use pyo3::prelude::*;
use pyo3::types::PyString;

use crate::pluralize::pluralize_str;
use crate::surrogates::preserving_surrogates;
use crate::underscore::underscore;

/// Create the name of a table like Rails does for models to table names:
/// upstream `pluralize(underscore(word))`.
#[pyfunction]
pub fn tableize<'py>(word: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyString>> {
    preserving_surrogates(word, |py, s| {
        let underscored = underscore(&PyString::new(py, s))?;
        pluralize_str(py, &underscored)
    })
}

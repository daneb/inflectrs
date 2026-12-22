//! Port of upstream `tableize`.

use pyo3::prelude::*;
use pyo3::types::PyString;

use crate::pluralize::pluralize;
use crate::underscore::underscore;

/// Create the name of a table like Rails does for models to table names:
/// upstream `pluralize(underscore(word))`.
#[pyfunction]
pub fn tableize(word: &Bound<'_, PyString>) -> PyResult<String> {
    let underscored = underscore(word)?;
    pluralize(&PyString::new(word.py(), &underscored))
}

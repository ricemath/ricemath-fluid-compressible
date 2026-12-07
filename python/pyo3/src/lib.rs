// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmfluidcompressible._native_pyo3`.
//!
//! The exception classes have the names, bases, fields and status numbers of
//! `python/pyrmfluidcompressible/_errors.py`, and a core error raises the class that the ctypes
//! layer raises for the same C status.
#![forbid(unsafe_code)]

use pyo3::exceptions::{PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_fluid_compressible::Error;

/// The full name of the module, also the `__module__` of its classes.
const MODULE: &str = "pyrmfluidcompressible._native_pyo3";
/// The first status code that carries an argument position (as in `_errors.py`).
const FIRST_POSITION_CODE: i32 = 256;
/// The status kind names, indexed by kind (as `rm_comp_status_name`).
const KIND_NAMES: [&str; 7] = [
    "ok",
    "invalid_input",
    "no_value",
    "no_convergence",
    "null_pointer",
    "panic",
    "unknown_error",
];
/// The class of a status kind that has no class of its own.
const UNKNOWN_CLASS: &str = "UnknownCoreError";
/// The instance fields of every error class.
const FIELDS: [&str; 11] = [
    "status",
    "kind",
    "kind_name",
    "name",
    "reason",
    "position",
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
];
/// The classes below the base, in the order of `_errors.py`: name, status kind (none for the
/// fallback class), builtin second base and doc string.
const CLASSES: [(&str, Option<i32>, Option<&str>, &str); 6] = [
    (
        "InvalidInputError",
        Some(1),
        Some("ValueError"),
        "An input is outside its domain.",
    ),
    (
        "NoValueError",
        Some(2),
        Some("ArithmeticError"),
        "No finite value exists for the inputs.",
    ),
    (
        "NoConvergenceError",
        Some(3),
        Some("ArithmeticError"),
        "The solver did not converge.",
    ),
    (
        "NullPointerError",
        Some(4),
        None,
        "The output pointer is null.",
    ),
    ("CorePanicError", Some(5), None, "The core call panicked."),
    (UNKNOWN_CLASS, None, None, "An unrecognized core error."),
];

/// Builds the exception of status `code` with `field` and `reason`, as the ctypes `check` does
/// for a detail struct that carries only the field and the reason.
fn status_error(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyResult<PyErr> {
    let kind = code & 255;
    let class = CLASSES
        .iter()
        .find(|c| c.1 == Some(kind))
        .map_or(UNKNOWN_CLASS, |c| c.0);
    let kind_name = usize::try_from(kind)
        .ok()
        .and_then(|k| KIND_NAMES.get(k))
        .copied();
    let kind_name = kind_name.unwrap_or("unknown");
    let message = format!("{kind_name}: {field}: {reason}");
    let error = py.import(MODULE)?.getattr(class)?.call1((message,))?;
    for name in FIELDS {
        error.setattr(name, py.None())?;
    }
    error.setattr("status", code)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", field)?;
    error.setattr("reason", reason)?;
    error.setattr(
        "position",
        (code >= FIRST_POSITION_CODE).then(|| (code >> 8) - 1),
    )?;
    Ok(PyErr::from_value(error))
}

/// The exception of a core error from a function with the argument names `inputs`. The code
/// rule is that of the C library: the kind, plus 256 times (position + 1) when the named
/// argument is one of `inputs`.
fn core_error(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let (kind, field, reason) = match *e {
        Error::InvalidInput { name, reason } => (1, name, reason),
        Error::NoValue { reason } => (2, "", reason),
        Error::NoConvergence { reason } => (3, "", reason),
        _ => (6, "", ""),
    };
    let position = inputs
        .iter()
        .position(|&argument| !field.is_empty() && argument == field)
        .and_then(|position| i32::try_from(position).ok())
        .map_or(0, |position| FIRST_POSITION_CODE * (position + 1));
    status_error(py, kind + position, field, reason).unwrap_or_else(|failure| failure)
}

/// Raises the exception of status `code` with `field` and `reason` (a test hook).
#[pyfunction]
#[pyo3(name = "_raise_status")]
fn raise_status(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyResult<()> {
    Err(status_error(py, code, field, reason)?)
}

/// Raises the exception of one sample core error of status kind `kind` (a test hook). The
/// sample function has the arguments `gamma` and `mach`; the invalid input is `mach`.
#[pyfunction]
#[pyo3(name = "_raise_core_error")]
fn raise_core_error(py: Python<'_>, kind: i32) -> PyResult<()> {
    let e = match kind {
        1 => Error::InvalidInput {
            name: "mach",
            reason: "must be finite and >= 0",
        },
        2 => Error::NoValue {
            reason: "no Mach number of the branch gives this ratio",
        },
        3 => Error::NoConvergence {
            reason: "the iteration did not meet its stop rule",
        },
        _ => {
            return Err(PyValueError::new_err(format!(
                "no core error has the kind {kind}"
            )));
        }
    };
    Err(core_error(py, &e, &["gamma", "mach"]))
}

/// Creates the class `name` with `bases` and `doc` in `module`.
fn add_class<'py>(
    module: &Bound<'py, PyModule>,
    name: &str,
    bases: Vec<Bound<'py, PyAny>>,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let py = module.py();
    let namespace = PyDict::new(py);
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__module__", MODULE)?;
    let class = py
        .get_type::<PyType>()
        .call1((name, PyTuple::new(py, bases)?, namespace))?;
    module.add(name, &class)?;
    Ok(class)
}

/// The module `pyrmfluidcompressible._native_pyo3`: the error classes, the map `_KINDS` from
/// status kind to class, and the test hooks.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    module.setattr("__name__", MODULE)?;
    let exception = py.get_type::<PyException>().into_any();
    let doc = "Base class: the status code and the detail struct of one failed call.";
    let base = add_class(module, "FluidCompressibleError", vec![exception], doc)?;
    let kinds = PyDict::new(py);
    for (name, status, builtin, doc) in CLASSES {
        let mut bases = vec![base.clone()];
        if let Some(builtin) = builtin {
            bases.push(py.import("builtins")?.getattr(builtin)?);
        }
        let class = add_class(module, name, bases, doc)?;
        if let Some(status) = status {
            kinds.set_item(status, class)?;
        }
    }
    module.add("_KINDS", kinds)?;
    module.add("FIRST_POSITION_CODE", FIRST_POSITION_CODE)?;
    module.add("_FIELDS", FIELDS.to_vec())?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    Ok(())
}

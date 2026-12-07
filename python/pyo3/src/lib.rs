// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmfluidcompressible._native_pyo3`.
//!
//! This part holds the module skeleton and the exception classes. The classes have the names,
//! the bases, the fields and the status numbers of `python/pyrmfluidcompressible/_errors.py`,
//! and a core error raises the class that the ctypes layer raises for the same C status.
#![forbid(unsafe_code)]

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple, PyType};
use ricemath_fluid_compressible::Error;

/// The full name of the module, also the `__module__` of its classes.
const MODULE: &str = "pyrmfluidcompressible._native_pyo3";
/// The first status code that carries an argument position (as in `_errors.py`).
const FIRST_POSITION_CODE: i32 = 256;
/// The status of an input that is not valid.
const INVALID_INPUT: i32 = 1;
/// The status of an inputs set with no finite value.
const NO_VALUE: i32 = 2;
/// The status of a solver that did not converge.
const NO_CONVERGENCE: i32 = 3;
/// The status of a null output pointer.
const NULL_POINTER: i32 = 4;
/// The status of a panic in the core.
const PANIC: i32 = 5;
/// The status of an unrecognized core error.
const UNKNOWN_ERROR: i32 = 6;

/// The base class name of every error class.
const BASE: &str = "FluidCompressibleError";
/// The class of a status kind that has no class of its own.
const UNKNOWN_CLASS: &str = "UnknownCoreError";

/// One error class below the base: name, status kind, extra builtin base and doc string.
struct ClassSpec {
    /// The class name.
    name: &'static str,
    /// The status kind of the class, or `None` for the fallback class.
    status: Option<i32>,
    /// The builtin exception that is the second base, if any.
    builtin: Option<Builtin>,
    /// The class doc string.
    doc: &'static str,
}

/// A builtin exception class used as a second base.
#[derive(Clone, Copy)]
enum Builtin {
    /// `ValueError`.
    Value,
    /// `ArithmeticError`.
    Arithmetic,
}

/// The classes below the base, in the order of `_errors.py`.
const CLASSES: [ClassSpec; 6] = [
    ClassSpec {
        name: "InvalidInputError",
        status: Some(INVALID_INPUT),
        builtin: Some(Builtin::Value),
        doc: "An input is outside its domain.",
    },
    ClassSpec {
        name: "NoValueError",
        status: Some(NO_VALUE),
        builtin: Some(Builtin::Arithmetic),
        doc: "No finite value exists for the inputs.",
    },
    ClassSpec {
        name: "NoConvergenceError",
        status: Some(NO_CONVERGENCE),
        builtin: Some(Builtin::Arithmetic),
        doc: "The solver did not converge.",
    },
    ClassSpec {
        name: "NullPointerError",
        status: Some(NULL_POINTER),
        builtin: None,
        doc: "The output pointer is null.",
    },
    ClassSpec {
        name: "CorePanicError",
        status: Some(PANIC),
        builtin: None,
        doc: "The core call panicked.",
    },
    ClassSpec {
        name: UNKNOWN_CLASS,
        status: None,
        builtin: None,
        doc: "An unrecognized core error.",
    },
];

/// The kind carried by a status code (as `rm_comp_error_kind`).
const fn error_kind(code: i32) -> i32 {
    code & 255
}

/// The name of a status kind (as `rm_comp_status_name`).
const fn status_name(status: i32) -> &'static str {
    match status {
        0 => "ok",
        INVALID_INPUT => "invalid_input",
        NO_VALUE => "no_value",
        NO_CONVERGENCE => "no_convergence",
        NULL_POINTER => "null_pointer",
        PANIC => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The class name of a status code: the class of its kind, else the fallback class.
fn class_name(code: i32) -> &'static str {
    let kind = error_kind(code);
    CLASSES
        .iter()
        .find(|spec| spec.status == Some(kind))
        .map_or(UNKNOWN_CLASS, |spec| spec.name)
}

/// The status code, field and reason of a core error, with the code rule of the C library:
/// the kind, plus 256 times (position + 1) when the named argument is one of `inputs`.
fn fault_of(e: &Error, inputs: &[&str]) -> (i32, &'static str, &'static str) {
    let (kind, field, reason) = match *e {
        Error::InvalidInput { name, reason } => (INVALID_INPUT, name, reason),
        Error::NoValue { reason } => (NO_VALUE, "", reason),
        Error::NoConvergence { reason } => (NO_CONVERGENCE, "", reason),
        _ => (UNKNOWN_ERROR, "", ""),
    };
    let position = inputs
        .iter()
        .position(|&argument| !field.is_empty() && argument == field)
        .and_then(|position| i32::try_from(position).ok())
        .map_or(0, |position| FIRST_POSITION_CODE * (position + 1));
    (kind + position, field, reason)
}

/// Builds the exception of a status code with its field and reason, as the ctypes `check`
/// does for a detail struct that carries only the field and the reason.
fn status_error(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyResult<PyErr> {
    let module = py.import(MODULE)?;
    let class = module.getattr(class_name(code))?;
    let kind_name = status_name(error_kind(code));
    let message = format!("{kind_name}: {field}: {reason}");
    let error = class.call1((message,))?;
    let position = (code >= FIRST_POSITION_CODE).then(|| (code >> 8) - 1);
    error.setattr("status", code)?;
    error.setattr("kind", error_kind(code))?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", field)?;
    error.setattr("reason", reason)?;
    error.setattr("position", position)?;
    for absent in ["expected", "found", "index", "expected_value", "found_value"] {
        error.setattr(absent, py.None())?;
    }
    Ok(PyErr::from_value(error))
}

/// The exception of a core error from a function with the argument names `inputs`.
fn core_error(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let (code, field, reason) = fault_of(e, inputs);
    status_error(py, code, field, reason).unwrap_or_else(|failure| failure)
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
        INVALID_INPUT => Error::InvalidInput {
            name: "mach",
            reason: "must be finite and >= 0",
        },
        NO_VALUE => Error::NoValue {
            reason: "no Mach number of the branch gives this ratio",
        },
        NO_CONVERGENCE => Error::NoConvergence {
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

/// Creates the error classes in `module` and the map `_KINDS` from status kind to class.
fn add_error_classes(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let make = |name: &str, bases: Bound<'_, PyTuple>, doc: &str| -> PyResult<Py<PyAny>> {
        let namespace = PyDict::new(py);
        namespace.set_item("__doc__", doc)?;
        namespace.set_item("__module__", MODULE)?;
        let class = py.get_type::<PyType>().call1((name, bases, namespace))?;
        module.add(name, &class)?;
        Ok(class.unbind())
    };
    let base = make(
        BASE,
        PyTuple::new(py, [py.get_type::<PyException>()])?,
        "Base class: the status code and the detail fields of one failed call.",
    )?;
    let kinds = PyDict::new(py);
    for spec in &CLASSES {
        let mut bases = vec![base.bind(py).clone()];
        match spec.builtin {
            Some(Builtin::Value) => bases.push(py.get_type::<PyValueError>().into_any()),
            Some(Builtin::Arithmetic) => {
                bases.push(py.get_type::<PyArithmeticError>().into_any());
            }
            None => {}
        }
        let class = make(spec.name, PyTuple::new(py, bases)?, spec.doc)?;
        if let Some(status) = spec.status {
            kinds.set_item(status, class)?;
        }
    }
    module.add("_KINDS", kinds)?;
    module.add("FIRST_POSITION_CODE", FIRST_POSITION_CODE)?;
    let fields = [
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
    module.add("_FIELDS", PyList::new(py, fields)?)?;
    Ok(())
}

/// The module `pyrmfluidcompressible._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.setattr("__name__", MODULE)?;
    add_error_classes(module)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    Ok(())
}

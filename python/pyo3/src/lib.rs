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
use ricemath_fluid_compressible::{self as math, Error, Regime, ShockBranch};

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

/// The reason of the panic fault, as in the C library.
const PANIC_REASON: &str = "the library had an internal error";

/// Converts a regime code (0 subsonic, 1 supersonic), rejecting all other values.
fn regime_from_code(code: i32) -> Option<Regime> {
    match code {
        0 => Some(Regime::Subsonic),
        1 => Some(Regime::Supersonic),
        _ => None,
    }
}

/// Converts a shock branch code (0 weak, 1 strong), rejecting all other values.
fn branch_from_code(code: i32) -> Option<ShockBranch> {
    match code {
        0 => Some(ShockBranch::Weak),
        1 => Some(ShockBranch::Strong),
        _ => None,
    }
}

/// Runs `call` with the GIL released and maps its error as the C library does: a core error
/// gives the class of its kind, a panic gives `CorePanicError`. `inputs` are the C argument
/// names, which set the position part of the status.
fn run<T: Send>(
    py: Python<'_>,
    inputs: &[&str],
    call: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<T> {
    let result = py.detach(|| std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)));
    match result {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(e)) => Err(core_error(py, &e, inputs)),
        Err(_) => Err(status_error(py, 5, "", PANIC_REASON)?),
    }
}

/// Makes the f64 and f32 functions of a core function with float arguments only.
macro_rules! forward {
    ($double:ident, $single:ident, $module:ident::$core:ident($($arg:ident),+)) => {
        forward!(@one $double, f64, $module::$core($($arg),+));
        forward!(@one $single, f32, $module::$core($($arg),+));
    };
    (@one $name:ident, $float:ty, $module:ident::$core:ident($($arg:ident),+)) => {
        #[doc = concat!("`", stringify!($core), "` in ", stringify!($float), ", with the GIL released.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        fn $name(py: Python<'_>, $($arg: $float),+) -> PyResult<f64> {
            let inputs = [$(stringify!($arg),)+ "out"];
            run(py, &inputs, move || math::$module::$core::<$float>($($arg),+)).map(f64::from)
        }
    };
}

/// Makes the f64 and f32 functions of a core function whose last argument is a code
/// (`regime` or `branch`).
macro_rules! coded {
    ($double:ident, $single:ident, $module:ident::$core:ident($($arg:ident),+), $code:ident => $convert:ident, $reason:literal) => {
        coded!(@one $double, f64, $module::$core($($arg),+), $code => $convert, $reason);
        coded!(@one $single, f32, $module::$core($($arg),+), $code => $convert, $reason);
    };
    (@one $name:ident, $float:ty, $module:ident::$core:ident($($arg:ident),+), $code:ident => $convert:ident, $reason:literal) => {
        #[doc = concat!("`", stringify!($core), "` in ", stringify!($float), ", with the GIL released.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg,)+ $code))]
        fn $name(py: Python<'_>, $($arg: $float,)+ $code: i32) -> PyResult<f64> {
            let inputs = [$(stringify!($arg),)+ stringify!($code), "out"];
            run(py, &inputs, move || {
                let $code = $convert($code).ok_or(Error::InvalidInput {
                    name: stringify!($code),
                    reason: $reason,
                })?;
                math::$module::$core::<$float>($($arg,)+ $code)
            })
            .map(f64::from)
        }
    };
}

forward! { isentropic_temperature_ratio, isentropic_temperature_ratio_f32, isentropic::isentropic_temperature_ratio(gamma, mach) }
forward! { isentropic_pressure_ratio, isentropic_pressure_ratio_f32, isentropic::isentropic_pressure_ratio(gamma, mach) }
forward! { isentropic_density_ratio, isentropic_density_ratio_f32, isentropic::isentropic_density_ratio(gamma, mach) }
forward! { isentropic_area_ratio, isentropic_area_ratio_f32, isentropic::isentropic_area_ratio(gamma, mach) }
forward! { isentropic_mach_from_temperature_ratio, isentropic_mach_from_temperature_ratio_f32, isentropic_inverse::isentropic_mach_from_temperature_ratio(gamma, ratio) }
forward! { isentropic_mach_from_pressure_ratio, isentropic_mach_from_pressure_ratio_f32, isentropic_inverse::isentropic_mach_from_pressure_ratio(gamma, ratio) }
forward! { isentropic_mach_from_density_ratio, isentropic_mach_from_density_ratio_f32, isentropic_inverse::isentropic_mach_from_density_ratio(gamma, ratio) }
forward! { normal_shock_mach, normal_shock_mach_f32, normal_shock::normal_shock_mach(gamma, mach) }
forward! { normal_shock_pressure_ratio, normal_shock_pressure_ratio_f32, normal_shock::normal_shock_pressure_ratio(gamma, mach) }
forward! { normal_shock_density_ratio, normal_shock_density_ratio_f32, normal_shock::normal_shock_density_ratio(gamma, mach) }
forward! { normal_shock_temperature_ratio, normal_shock_temperature_ratio_f32, normal_shock::normal_shock_temperature_ratio(gamma, mach) }
forward! { normal_shock_total_pressure_ratio, normal_shock_total_pressure_ratio_f32, normal_shock::normal_shock_total_pressure_ratio(gamma, mach) }
forward! { normal_shock_pitot_ratio, normal_shock_pitot_ratio_f32, normal_shock::normal_shock_pitot_ratio(gamma, mach) }
forward! { oblique_shock_deflection, oblique_shock_deflection_f32, oblique::oblique_shock_deflection(gamma, mach, beta) }
forward! { oblique_shock_downstream_mach, oblique_shock_downstream_mach_f32, oblique::oblique_shock_downstream_mach(gamma, mach, beta) }
forward! { oblique_shock_max_deflection, oblique_shock_max_deflection_f32, oblique::oblique_shock_max_deflection(gamma, mach) }
forward! { oblique_shock_max_deflection_wave_angle, oblique_shock_max_deflection_wave_angle_f32, oblique::oblique_shock_max_deflection_wave_angle(gamma, mach) }
forward! { oblique_shock_sonic_wave_angle, oblique_shock_sonic_wave_angle_f32, oblique::oblique_shock_sonic_wave_angle(gamma, mach) }
forward! { oblique_shock_sonic_deflection, oblique_shock_sonic_deflection_f32, oblique::oblique_shock_sonic_deflection(gamma, mach) }
forward! { prandtl_meyer_angle, prandtl_meyer_angle_f32, prandtl_meyer::prandtl_meyer_angle(gamma, mach) }
forward! { prandtl_meyer_max_angle, prandtl_meyer_max_angle_f32, prandtl_meyer::prandtl_meyer_max_angle(gamma) }
forward! { prandtl_meyer_mach, prandtl_meyer_mach_f32, prandtl_meyer::prandtl_meyer_mach(gamma, nu) }
forward! { expansion_fan_mach, expansion_fan_mach_f32, prandtl_meyer::expansion_fan_mach(gamma, mach, turn) }
forward! { mach_angle, mach_angle_f32, prandtl_meyer::mach_angle(mach) }
forward! { fanno_temperature_ratio, fanno_temperature_ratio_f32, fanno::fanno_temperature_ratio(gamma, mach) }
forward! { fanno_pressure_ratio, fanno_pressure_ratio_f32, fanno::fanno_pressure_ratio(gamma, mach) }
forward! { fanno_density_ratio, fanno_density_ratio_f32, fanno::fanno_density_ratio(gamma, mach) }
forward! { fanno_velocity_ratio, fanno_velocity_ratio_f32, fanno::fanno_velocity_ratio(gamma, mach) }
forward! { fanno_total_pressure_ratio, fanno_total_pressure_ratio_f32, fanno::fanno_total_pressure_ratio(gamma, mach) }
forward! { fanno_friction_parameter, fanno_friction_parameter_f32, fanno::fanno_friction_parameter(gamma, mach) }
forward! { rayleigh_pressure_ratio, rayleigh_pressure_ratio_f32, rayleigh::rayleigh_pressure_ratio(gamma, mach) }
forward! { rayleigh_temperature_ratio, rayleigh_temperature_ratio_f32, rayleigh::rayleigh_temperature_ratio(gamma, mach) }
forward! { rayleigh_density_ratio, rayleigh_density_ratio_f32, rayleigh::rayleigh_density_ratio(gamma, mach) }
forward! { rayleigh_velocity_ratio, rayleigh_velocity_ratio_f32, rayleigh::rayleigh_velocity_ratio(gamma, mach) }
forward! { rayleigh_total_temperature_ratio, rayleigh_total_temperature_ratio_f32, rayleigh::rayleigh_total_temperature_ratio(gamma, mach) }
forward! { rayleigh_total_pressure_ratio, rayleigh_total_pressure_ratio_f32, rayleigh::rayleigh_total_pressure_ratio(gamma, mach) }
forward! { normal_shock_mach_from_pressure_ratio, normal_shock_mach_from_pressure_ratio_f32, normal_shock_inverse::normal_shock_mach_from_pressure_ratio(gamma, ratio) }
forward! { normal_shock_mach_from_density_ratio, normal_shock_mach_from_density_ratio_f32, normal_shock_inverse::normal_shock_mach_from_density_ratio(gamma, ratio) }
forward! { normal_shock_mach_from_temperature_ratio, normal_shock_mach_from_temperature_ratio_f32, normal_shock_inverse::normal_shock_mach_from_temperature_ratio(gamma, ratio) }
forward! { normal_shock_mach_from_total_pressure_ratio, normal_shock_mach_from_total_pressure_ratio_f32, normal_shock_inverse::normal_shock_mach_from_total_pressure_ratio(gamma, ratio) }
forward! { normal_shock_mach_from_downstream_mach, normal_shock_mach_from_downstream_mach_f32, normal_shock_inverse::normal_shock_mach_from_downstream_mach(gamma, mach2) }
forward! { fanno_mach_from_temperature_ratio, fanno_mach_from_temperature_ratio_f32, fanno_inverse::fanno_mach_from_temperature_ratio(gamma, ratio) }
forward! { fanno_mach_from_pressure_ratio, fanno_mach_from_pressure_ratio_f32, fanno_inverse::fanno_mach_from_pressure_ratio(gamma, ratio) }
forward! { rayleigh_mach_from_pressure_ratio, rayleigh_mach_from_pressure_ratio_f32, rayleigh_inverse::rayleigh_mach_from_pressure_ratio(gamma, ratio) }
coded! { isentropic_mach_from_area_ratio, isentropic_mach_from_area_ratio_f32, isentropic_inverse::isentropic_mach_from_area_ratio(gamma, ratio), regime => regime_from_code, "must be 0 (subsonic) or 1 (supersonic)" }
coded! { fanno_mach_from_friction_parameter, fanno_mach_from_friction_parameter_f32, fanno_inverse::fanno_mach_from_friction_parameter(gamma, value), regime => regime_from_code, "must be 0 (subsonic) or 1 (supersonic)" }
coded! { fanno_mach_from_total_pressure_ratio, fanno_mach_from_total_pressure_ratio_f32, fanno_inverse::fanno_mach_from_total_pressure_ratio(gamma, ratio), regime => regime_from_code, "must be 0 (subsonic) or 1 (supersonic)" }
coded! { rayleigh_mach_from_total_temperature_ratio, rayleigh_mach_from_total_temperature_ratio_f32, rayleigh_inverse::rayleigh_mach_from_total_temperature_ratio(gamma, ratio), regime => regime_from_code, "must be 0 (subsonic) or 1 (supersonic)" }
coded! { rayleigh_mach_from_total_pressure_ratio, rayleigh_mach_from_total_pressure_ratio_f32, rayleigh_inverse::rayleigh_mach_from_total_pressure_ratio(gamma, ratio), regime => regime_from_code, "must be 0 (subsonic) or 1 (supersonic)" }
coded! { oblique_shock_wave_angle, oblique_shock_wave_angle_f32, oblique_wave::oblique_shock_wave_angle(gamma, mach, theta), branch => branch_from_code, "must be 0 (weak) or 1 (strong)" }

/// Adds every public function of the ctypes layer, f64 and f32 forms, to `module`.
fn add_functions(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add_functions_0(module)?;
    add_functions_1(module)?;
    add_functions_2(module)?;
    Ok(())
}

/// Adds part 0 of the public functions to `module`.
fn add_functions_0(module: &Bound<'_, PyModule>) -> PyResult<()> {
    for function in [
        wrap_pyfunction!(isentropic_temperature_ratio, module)?,
        wrap_pyfunction!(isentropic_temperature_ratio_f32, module)?,
        wrap_pyfunction!(isentropic_pressure_ratio, module)?,
        wrap_pyfunction!(isentropic_pressure_ratio_f32, module)?,
        wrap_pyfunction!(isentropic_density_ratio, module)?,
        wrap_pyfunction!(isentropic_density_ratio_f32, module)?,
        wrap_pyfunction!(isentropic_area_ratio, module)?,
        wrap_pyfunction!(isentropic_area_ratio_f32, module)?,
        wrap_pyfunction!(isentropic_mach_from_temperature_ratio, module)?,
        wrap_pyfunction!(isentropic_mach_from_temperature_ratio_f32, module)?,
        wrap_pyfunction!(isentropic_mach_from_pressure_ratio, module)?,
        wrap_pyfunction!(isentropic_mach_from_pressure_ratio_f32, module)?,
        wrap_pyfunction!(isentropic_mach_from_density_ratio, module)?,
        wrap_pyfunction!(isentropic_mach_from_density_ratio_f32, module)?,
        wrap_pyfunction!(isentropic_mach_from_area_ratio, module)?,
        wrap_pyfunction!(isentropic_mach_from_area_ratio_f32, module)?,
        wrap_pyfunction!(normal_shock_mach, module)?,
        wrap_pyfunction!(normal_shock_mach_f32, module)?,
        wrap_pyfunction!(normal_shock_pressure_ratio, module)?,
        wrap_pyfunction!(normal_shock_pressure_ratio_f32, module)?,
        wrap_pyfunction!(normal_shock_density_ratio, module)?,
        wrap_pyfunction!(normal_shock_density_ratio_f32, module)?,
        wrap_pyfunction!(normal_shock_temperature_ratio, module)?,
        wrap_pyfunction!(normal_shock_temperature_ratio_f32, module)?,
        wrap_pyfunction!(normal_shock_total_pressure_ratio, module)?,
        wrap_pyfunction!(normal_shock_total_pressure_ratio_f32, module)?,
        wrap_pyfunction!(normal_shock_pitot_ratio, module)?,
        wrap_pyfunction!(normal_shock_pitot_ratio_f32, module)?,
        wrap_pyfunction!(oblique_shock_deflection, module)?,
        wrap_pyfunction!(oblique_shock_deflection_f32, module)?,
        wrap_pyfunction!(oblique_shock_downstream_mach, module)?,
        wrap_pyfunction!(oblique_shock_downstream_mach_f32, module)?,
        wrap_pyfunction!(oblique_shock_max_deflection, module)?,
        wrap_pyfunction!(oblique_shock_max_deflection_f32, module)?,
    ] {
        module.add_function(function)?;
    }
    Ok(())
}

/// Adds part 1 of the public functions to `module`.
fn add_functions_1(module: &Bound<'_, PyModule>) -> PyResult<()> {
    for function in [
        wrap_pyfunction!(oblique_shock_max_deflection_wave_angle, module)?,
        wrap_pyfunction!(oblique_shock_max_deflection_wave_angle_f32, module)?,
        wrap_pyfunction!(oblique_shock_sonic_wave_angle, module)?,
        wrap_pyfunction!(oblique_shock_sonic_wave_angle_f32, module)?,
        wrap_pyfunction!(oblique_shock_sonic_deflection, module)?,
        wrap_pyfunction!(oblique_shock_sonic_deflection_f32, module)?,
        wrap_pyfunction!(prandtl_meyer_angle, module)?,
        wrap_pyfunction!(prandtl_meyer_angle_f32, module)?,
        wrap_pyfunction!(prandtl_meyer_max_angle, module)?,
        wrap_pyfunction!(prandtl_meyer_max_angle_f32, module)?,
        wrap_pyfunction!(prandtl_meyer_mach, module)?,
        wrap_pyfunction!(prandtl_meyer_mach_f32, module)?,
        wrap_pyfunction!(expansion_fan_mach, module)?,
        wrap_pyfunction!(expansion_fan_mach_f32, module)?,
        wrap_pyfunction!(mach_angle, module)?,
        wrap_pyfunction!(mach_angle_f32, module)?,
        wrap_pyfunction!(fanno_temperature_ratio, module)?,
        wrap_pyfunction!(fanno_temperature_ratio_f32, module)?,
        wrap_pyfunction!(fanno_pressure_ratio, module)?,
        wrap_pyfunction!(fanno_pressure_ratio_f32, module)?,
        wrap_pyfunction!(fanno_density_ratio, module)?,
        wrap_pyfunction!(fanno_density_ratio_f32, module)?,
        wrap_pyfunction!(fanno_velocity_ratio, module)?,
        wrap_pyfunction!(fanno_velocity_ratio_f32, module)?,
        wrap_pyfunction!(fanno_total_pressure_ratio, module)?,
        wrap_pyfunction!(fanno_total_pressure_ratio_f32, module)?,
        wrap_pyfunction!(fanno_friction_parameter, module)?,
        wrap_pyfunction!(fanno_friction_parameter_f32, module)?,
        wrap_pyfunction!(rayleigh_pressure_ratio, module)?,
        wrap_pyfunction!(rayleigh_pressure_ratio_f32, module)?,
        wrap_pyfunction!(rayleigh_temperature_ratio, module)?,
        wrap_pyfunction!(rayleigh_temperature_ratio_f32, module)?,
        wrap_pyfunction!(rayleigh_density_ratio, module)?,
        wrap_pyfunction!(rayleigh_density_ratio_f32, module)?,
    ] {
        module.add_function(function)?;
    }
    Ok(())
}

/// Adds part 2 of the public functions to `module`.
fn add_functions_2(module: &Bound<'_, PyModule>) -> PyResult<()> {
    for function in [
        wrap_pyfunction!(rayleigh_velocity_ratio, module)?,
        wrap_pyfunction!(rayleigh_velocity_ratio_f32, module)?,
        wrap_pyfunction!(rayleigh_total_temperature_ratio, module)?,
        wrap_pyfunction!(rayleigh_total_temperature_ratio_f32, module)?,
        wrap_pyfunction!(rayleigh_total_pressure_ratio, module)?,
        wrap_pyfunction!(rayleigh_total_pressure_ratio_f32, module)?,
        wrap_pyfunction!(normal_shock_mach_from_pressure_ratio, module)?,
        wrap_pyfunction!(normal_shock_mach_from_pressure_ratio_f32, module)?,
        wrap_pyfunction!(normal_shock_mach_from_density_ratio, module)?,
        wrap_pyfunction!(normal_shock_mach_from_density_ratio_f32, module)?,
        wrap_pyfunction!(normal_shock_mach_from_temperature_ratio, module)?,
        wrap_pyfunction!(normal_shock_mach_from_temperature_ratio_f32, module)?,
        wrap_pyfunction!(normal_shock_mach_from_total_pressure_ratio, module)?,
        wrap_pyfunction!(normal_shock_mach_from_total_pressure_ratio_f32, module)?,
        wrap_pyfunction!(normal_shock_mach_from_downstream_mach, module)?,
        wrap_pyfunction!(normal_shock_mach_from_downstream_mach_f32, module)?,
        wrap_pyfunction!(fanno_mach_from_temperature_ratio, module)?,
        wrap_pyfunction!(fanno_mach_from_temperature_ratio_f32, module)?,
        wrap_pyfunction!(fanno_mach_from_pressure_ratio, module)?,
        wrap_pyfunction!(fanno_mach_from_pressure_ratio_f32, module)?,
        wrap_pyfunction!(rayleigh_mach_from_pressure_ratio, module)?,
        wrap_pyfunction!(rayleigh_mach_from_pressure_ratio_f32, module)?,
        wrap_pyfunction!(fanno_mach_from_friction_parameter, module)?,
        wrap_pyfunction!(fanno_mach_from_friction_parameter_f32, module)?,
        wrap_pyfunction!(fanno_mach_from_total_pressure_ratio, module)?,
        wrap_pyfunction!(fanno_mach_from_total_pressure_ratio_f32, module)?,
        wrap_pyfunction!(rayleigh_mach_from_total_temperature_ratio, module)?,
        wrap_pyfunction!(rayleigh_mach_from_total_temperature_ratio_f32, module)?,
        wrap_pyfunction!(rayleigh_mach_from_total_pressure_ratio, module)?,
        wrap_pyfunction!(rayleigh_mach_from_total_pressure_ratio_f32, module)?,
        wrap_pyfunction!(oblique_shock_wave_angle, module)?,
        wrap_pyfunction!(oblique_shock_wave_angle_f32, module)?,
    ] {
        module.add_function(function)?;
    }
    Ok(())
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
    add_functions(module)?;
    let members = [("SUBSONIC", 0), ("SUPERSONIC", 1)];
    let keywords = PyDict::new(py);
    keywords.set_item("module", MODULE)?;
    let regime = py
        .import("enum")?
        .getattr("IntEnum")?
        .call(("Regime", members), Some(&keywords))?;
    regime.setattr("__doc__", "Flow regime of an inverse that has two roots.")?;
    module.add("Regime", regime)?;
    Ok(())
}

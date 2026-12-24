//! Shared support of the optional uncertainty C ABI: notes, error translation, validation, commit.
//! `ricemath_fluid_compressible_uncertain.h` documents the layouts and the codes.
use super::{Fault, RM_COMP_NULL_POINTER, RM_COMP_UNKNOWN_ERROR, error_code, fault_of};
use core::ffi::c_char;
use ricemath_fluid_compressible::{
    Float,
    uncertain::{Measured, Uncertain, UncertainError, WarningKind},
};

/// A standard deviation is negative, infinite or NaN.
pub const RM_COMP_BAD_STD_DEV: i32 = 7;
/// The correlation matrix is not valid.
pub const RM_COMP_BAD_CORRELATION: i32 = 8;
/// The only output has no correct standard deviation.
pub const RM_COMP_UNAVAILABLE: i32 = 9;
/// Note kind: an input is near a limit.
pub const RM_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable.
pub const RM_NOTE_UNAVAILABLE: i32 = 2;

/// Double input with a deviation (frozen layout).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured {
    /// The value.
    pub value: f64,
    /// The standard deviation.
    pub std_dev: f64,
}
/// Double output with a note (frozen layout).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut {
    /// The value.
    pub value: f64,
    /// The standard deviation.
    pub std_dev: f64,
    /// The note; 0 is nothing to report.
    pub note: i32,
}
/// Float input with a deviation (frozen layout).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredF32 {
    /// The value.
    pub value: f32,
    /// The standard deviation.
    pub std_dev: f32,
}
/// Float output with a note (frozen layout).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOutF32 {
    /// The value.
    pub value: f32,
    /// The standard deviation.
    pub std_dev: f32,
    /// The note; 0 is nothing to report.
    pub note: i32,
}

impl From<(f64, f64, i32)> for RmMeasuredOut {
    fn from((value, std_dev, note): (f64, f64, i32)) -> Self {
        Self {
            value,
            std_dev,
            note,
        }
    }
}
impl From<(f32, f32, i32)> for RmMeasuredOutF32 {
    fn from((value, std_dev, note): (f32, f32, i32)) -> Self {
        Self {
            value,
            std_dev,
            note,
        }
    }
}

/// The note of kind `kind` for the zero-based input `position`, or kind alone for `None`.
#[must_use]
pub fn encode_note(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1)?.checked_mul(256))
        .map_or(kind, |n| kind + n)
}

/// The note of a result: 0 without a warning, else `near_limit` at the position of its input.
#[must_use]
pub fn note_of<T>(result: &Uncertain<T>, inputs: &[&str]) -> i32 {
    result.warning.map_or(0, |w| {
        let kind = match w.kind {
            WarningKind::NearLimit | _ => RM_NOTE_NEAR_LIMIT,
        };
        encode_note(kind, inputs.iter().position(|&n| n == w.input))
    })
}

/// Static text of a note.
#[unsafe(no_mangle)]
#[must_use]
pub extern "C" fn rm_fluid_compressible_note_text(note: i32) -> *const c_char {
    match (note == 0, note & 255) {
        (true, _) => c"no note",
        (_, RM_NOTE_NEAR_LIMIT) => {
            c"near_limit: an input is within 2 standard deviations of a limit"
        }
        (_, RM_NOTE_UNAVAILABLE) => c"unavailable: the output has no correct standard deviation",
        _ => c"unknown note",
    }
    .as_ptr()
}

/// Static name of a status, including the uncertainty kinds.
#[unsafe(no_mangle)]
#[must_use]
pub extern "C" fn rm_fluid_compressible_u_status_name(status: i32) -> *const c_char {
    match status & 255 {
        RM_COMP_BAD_STD_DEV => c"bad_std_dev".as_ptr(),
        RM_COMP_BAD_CORRELATION => c"bad_correlation".as_ptr(),
        RM_COMP_UNAVAILABLE => c"unavailable".as_ptr(),
        kind => super::rm_comp_status_name(kind),
    }
}

/// Checks the deviations in the order of `inputs`; the error names the first bad one.
///
/// # Errors
/// `BadStdDev` naming the input whose deviation is negative, infinite or NaN.
pub fn validate_std_devs(inputs: &[&'static str], std_devs: &[f64]) -> Result<(), UncertainError> {
    for (&input, &s) in inputs.iter().zip(std_devs) {
        if !(s.is_finite() && s >= 0.0) {
            return Err(UncertainError::BadStdDev { input });
        }
    }
    Ok(())
}

/// Builds the measured number of the core library, naming `input` when the deviation is bad.
///
/// # Errors
/// `BadStdDev` with `input`.
pub fn measured<T: Float>(
    input: &'static str,
    value: T,
    std_dev: T,
) -> Result<Measured<T>, UncertainError> {
    Measured::new(value, std_dev).map_err(|_| UncertainError::BadStdDev { input })
}

/// Translates an uncertain error to a fault: code, field and reason. Plain errors keep their meaning.
#[must_use]
pub fn fault_of_uncertain(e: &UncertainError, inputs: &[&str]) -> Fault {
    match e {
        UncertainError::Plain(p) => fault_of(p, inputs),
        UncertainError::BadStdDev { input } => Fault {
            code: error_code(RM_COMP_BAD_STD_DEV, input, inputs),
            field: "std_dev",
            reason: "std_dev is negative, infinite or NaN",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_COMP_BAD_CORRELATION,
            field: "correlation",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_COMP_UNAVAILABLE,
            field: "",
            reason: u.reason,
        },
        _ => Fault {
            code: RM_COMP_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

/// Writes the converted value to `out` only after a successful evaluation; returns the status.
///
/// # Safety
/// `out` is null or valid for one aligned write.
pub unsafe fn commit<T, V>(
    result: Result<V, Fault>,
    out: *mut T,
    convert: impl FnOnce(V) -> T,
) -> i32 {
    match result {
        Err(fault) => fault.code,
        Ok(_) if out.is_null() => RM_COMP_NULL_POINTER,
        Ok(v) => {
            // SAFETY: the caller guarantees that a non-null `out` is valid for one write.
            unsafe { out.write(convert(v)) };
            0
        }
    }
}

/// An unavailable output in double precision: NaN value and deviation, kind 2.
#[must_use]
pub fn unavailable_out(position: Option<usize>) -> RmMeasuredOut {
    RmMeasuredOut {
        value: f64::NAN,
        std_dev: f64::NAN,
        note: encode_note(RM_NOTE_UNAVAILABLE, position),
    }
}

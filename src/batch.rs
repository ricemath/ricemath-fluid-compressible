//! Batch forms of arithmetic flow relations. Each lane calls its scalar definition.
//!
//! All slices must have the output length. Inputs are checked per lane, gamma first.
//! A lane error does not stop other lanes. No memory is allocated. Work uses stack
//! chunks of at most 64 lanes. Results have the same bits as the scalar functions.
//! Specification: `spec/batch.yaml`; scalar formulas: `spec/isentropic.yaml` and
//! `spec/normal_shock.yaml`.

use crate::{Error, Float};
use core::fmt;

mod kernel;

/// A batch shape error. Lane errors are stored in the output slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input length differs from the output length. Gamma is checked first.
    LengthMismatch {
        /// The input slice name.
        input: &'static str,
        /// The output length required for each input.
        expected: usize,
        /// The length of the input slice.
        actual: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                input,
                expected,
                actual,
            } => write!(f, "{input} length {actual}, expected {expected}"),
        }
    }
}
impl core::error::Error for BatchError {}

/// Returns the kernel used by the batch API.
///
/// # Usage
/// Inspect the batch implementation. This version always returns `"scalar"`.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_fluid_compressible::batch_kernel(), "scalar");
/// ```
///
/// # See also
/// [`isentropic_temperature_ratio_batch`] uses this kernel.
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

fn apply<T: Float>(
    gamma: &[T],
    mach: &[T],
    out: &mut [Result<T, Error>],
    scalar: fn(T, T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    for (input, actual) in [("gamma", gamma.len()), ("mach", mach.len())] {
        if actual != out.len() {
            return Err(BatchError::LengthMismatch {
                input,
                expected: out.len(),
                actual,
            });
        }
    }
    kernel::scalar(gamma, mach, out, scalar);
    Ok(())
}

macro_rules! batch_relation {
    ($batch:ident, $scalar:ident) => {
        #[doc = concat!("Batch form of [`", stringify!($scalar), "`](crate::", stringify!($scalar), ").")]
        ///
        /// # Usage
        ///
        /// `gamma`, `mach`, and `out` must have equal lengths. Empty slices are valid.
        /// Each output is the scalar result for that lane, with the same bits or error.
        ///
        /// # Errors
        ///
        /// Returns [`BatchError::LengthMismatch`] before any write if a length differs.
        /// Each lane stores the errors of the scalar function, including invalid inputs
        /// and nonfinite results. Other lanes still run.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_compressible::{", stringify!($batch), ", ", stringify!($scalar), "};")]
        /// let mut out = [Ok(0.0_f64); 2];
        #[doc = concat!(stringify!($batch), "(&[1.4, 1.4], &[1.0, 2.0], &mut out).unwrap();")]
        #[doc = concat!("assert_eq!(out[1], ", stringify!($scalar), "(1.4, 2.0));")]
        /// ```
        ///
        /// # See also
        #[doc = concat!("[`", stringify!($scalar), "`](crate::", stringify!($scalar), ") is the scalar definition.")]
        pub fn $batch<T: Float>(
            gamma: &[T], mach: &[T], out: &mut [Result<T, Error>],
        ) -> Result<(), BatchError> {
            apply(gamma, mach, out, crate::$scalar)
        }
    };
}

batch_relation!(
    isentropic_temperature_ratio_batch,
    isentropic_temperature_ratio
);
batch_relation!(normal_shock_mach_batch, normal_shock_mach);
batch_relation!(
    normal_shock_pressure_ratio_batch,
    normal_shock_pressure_ratio
);
batch_relation!(normal_shock_density_ratio_batch, normal_shock_density_ratio);
batch_relation!(
    normal_shock_temperature_ratio_batch,
    normal_shock_temperature_ratio
);

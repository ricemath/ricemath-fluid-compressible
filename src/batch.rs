//! Batch forms of arithmetic flow relations. Each lane follows its scalar definition.
//!
//! All slices must have the output length. Inputs are checked per lane, gamma first.
//! A lane error does not stop other lanes. No memory is allocated. Work uses stack
//! chunks of at most 64 lanes. Results have the same bits as the scalar functions.
//! Specification: `spec/batch.yaml`.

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

/// Returns the batch kernel name.
/// # Usage
/// AVX2 needs `simd`, `std`, and CPU support. Otherwise this returns `scalar`.
/// Set `RICEMATH_COMPRESSIBLE_FORCE_SCALAR` to force scalar dispatch for tests.
/// # Examples
/// ```
/// assert!(matches!(ricemath_fluid_compressible::batch_kernel(), "scalar" | "avx2"));
/// ```
/// # See also
/// [`isentropic_temperature_ratio_batch`].
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if crate::x86_64::available() {
        return "avx2";
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
    if crate::aarch64::available() {
        return "neon";
    }
    "scalar"
}

macro_rules! batch_relation {
    ($batch:ident, $scalar:ident, $shock:expr) => {
        #[doc = concat!("Batch form of [`", stringify!($scalar), "`](crate::", stringify!($scalar), ").")]
        /// # Usage
        /// Pass equally sized gamma, Mach and output slices. Empty slices are valid.
        /// Each lane has the scalar bits or error. Other lanes still run after an error.
        /// # Errors
        /// [`BatchError::LengthMismatch`] leaves output unchanged. Lane errors follow
        /// the scalar input rules, gamma first, including nonfinite results.
        /// # Examples
        /// ```
        #[doc = concat!("use ricemath_fluid_compressible::", stringify!($batch), ";")]
        /// let mut out = [Ok(0.0_f64); 1];
        #[doc = concat!(stringify!($batch), "(&[1.4], &[1.0], &mut out).unwrap();")]
        #[doc = concat!("assert_eq!(out, [ricemath_fluid_compressible::", stringify!($scalar), "(1.4_f64, 1.0)]);")]
        /// ```
        /// # See also
        #[doc = concat!("[`", stringify!($scalar), "`](crate::", stringify!($scalar), ").")]
        pub fn $batch<T: Float>(
            gamma: &[T], mach: &[T], out: &mut [Result<T, Error>],
        ) -> Result<(), BatchError> {
            kernel::scalar(gamma, mach, out, crate::$scalar, $shock)
        }
    };
}

batch_relation!(
    isentropic_temperature_ratio_batch,
    isentropic_temperature_ratio,
    false
);
batch_relation!(
    normal_shock_pressure_ratio_batch,
    normal_shock_pressure_ratio,
    true
);

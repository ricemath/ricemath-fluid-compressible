//! Batch forms of arithmetic flow relations. Each lane follows its scalar definition.
//!
//! All slices must have the output length. Inputs are checked per lane, gamma first.
//! A lane error does not stop other lanes. No memory is allocated. Work uses stack
//! chunks of at most 64 lanes. Results have the same bits as the scalar functions.
//! Specification: `spec/batch.yaml`.

use crate::{Error, Float};
use core::fmt;

mod kernel;

#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[path = "simd/x86_64.rs"]
#[expect(
    unsafe_code,
    reason = "AVX2 intrinsics are isolated here and guarded by runtime detection"
)]
mod x86_64;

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
///
/// With `simd`, `std`, and an AVX2 processor, this returns `"avx2"`.
/// Other builds return `"scalar"`. For tests, set `RICEMATH_FORCE_SCALAR`
/// at compile time to force the scalar kernel.
/// # Usage
/// Inspect the implementation.
/// # Examples
/// ```
/// assert!(["scalar", "avx2"].contains(&ricemath_fluid_compressible::batch_kernel()));
/// ```
/// # See also
/// [`isentropic_temperature_ratio_batch`].
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if option_env!("RICEMATH_FORCE_SCALAR").is_none() && std::is_x86_feature_detected!("avx2") {
        return "avx2";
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
            #[cfg(all(feature = "simd", target_arch = "x86_64"))]
            if batch_kernel() == "avx2" {
                return x86_64::batch(gamma, mach, out, $shock, crate::$scalar);
            }
            kernel::scalar(gamma, mach, out, crate::$scalar)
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

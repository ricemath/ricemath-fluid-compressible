//! Rayleigh flow (flow with heat addition and no friction in a duct of constant area): the
//! ratios to the sonic state.
//!
//! Status: implemented. Row `RAYLEIGH-FLOW-RATIOS`, spec `spec/rayleigh.yaml`, tests
//! `tests/rayleigh.rs`.
//!
//! Functions (each signature is the one in the spec). A star is the sonic state of the
//! same flow:
//!
//! ```text
//! pub fn rayleigh_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>           // p/p*
//! pub fn rayleigh_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>        // T/T*
//! pub fn rayleigh_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>            // rho/rho*
//! pub fn rayleigh_velocity_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>           // V/V*
//! pub fn rayleigh_total_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>  // T0/T0*
//! pub fn rayleigh_total_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>     // p0/p0*
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names.
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `mach`: finite and greater than 0
//! for `rho/rho*` (`crate::error::check_positive`: infinite at Mach 0), finite and at least 0
//! for the others (`crate::error::check_non_negative`).
//!
//! Method (design point C7 of `PLAN.md`; keep the operation order: the tolerance factors of
//! the fixture rows were measured for it, `tools/oracle/mirror.py`). With `g = gamma`,
//! `h = (g - 1) * 1/2`, `q = crate::isentropic::half_gamma_minus_one_mach_squared(g, M)`,
//! `w = (M - 1) * (M + 1)`, `r = 1 / (M * M)`:
//!
//! ```text
//! p/p*     = (g + 1) / (1 + g * M * M)
//! T/T*     = t * t,  t = (g + 1) / (1 / M + g * M)          (0 at Mach 0)
//! rho/rho* = (r + g) / (g + 1)
//! V/V*     = (g + 1) / (r + g)                               (0 at Mach 0)
//! T0/T0*   = 2 * (g + 1) * M * M * (1 + q) / (d * d), d = 1 + g * M * M    for M <= 1
//!          = 2 * (g + 1) * (r + h) / ((r + g) * (r + g))                    for M > 1
//! p0/p0*   = exp(x + ln(p)),  x = g / (g - 1) * ln_1p((g - 1) * w / (g + 1)),  p = p/p*
//! ```
//!
//! `exp(x + ln(p))` keeps a finite value where `exp(x)` alone overflows. Each result goes
//! through `crate::error::value`.

use crate::error::{Error, check_gamma, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::isentropic::half_gamma_minus_one_mach_squared;

/// The Rayleigh pressure ratio `p/p* = (gamma + 1) / (1 + gamma M^2)`.
///
/// `gamma` is the ratio of specific heats of a perfect gas (finite, greater than 1) and
/// `mach` the Mach number (finite, at least 0). The ratio is 1 at Mach 1 and `gamma + 1`
/// at Mach 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` for an input outside its domain;
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Example
///
/// ```
/// // At Mach 1 the ratio is 1. At Mach 0 it is gamma + 1.
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh::rayleigh_pressure_ratio(1.4_f64, 1.0).unwrap(),
///     1.0
/// );
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh::rayleigh_pressure_ratio(3.0_f64, 0.0).unwrap(),
///     4.0
/// );
/// ```
pub fn rayleigh_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    value((gamma + T::ONE) / (T::ONE + gamma * mach * mach))
}

/// The Rayleigh temperature ratio `T/T* = t^2`, `t = (gamma + 1) / (1/M + gamma M)`.
///
/// The ratio is 0 at Mach 0 and 1 at Mach 1. Its maximum is `(gamma + 1)^2 / (4 gamma)`,
/// at `M = 1 / sqrt(gamma)`, not at Mach 1. Inputs as [`rayleigh_pressure_ratio`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` for an input outside its domain;
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Example
///
/// ```
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh::rayleigh_temperature_ratio(1.4_f64, 0.0).unwrap(),
///     0.0
/// );
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh::rayleigh_temperature_ratio(1.4_f64, 1.0).unwrap(),
///     1.0
/// );
/// ```
pub fn rayleigh_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let t = (gamma + T::ONE) / (T::ONE / mach + gamma * mach);
    value(t * t)
}

/// The Rayleigh density ratio `rho/rho* = (1/M^2 + gamma) / (gamma + 1)`.
///
/// `mach` must be greater than 0: the ratio is infinite at Mach 0. It is 1 at Mach 1.
/// `1/M^2` stays finite where `M^2` overflows.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"`, or `"mach"` when it is not finite and greater than 0;
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Example
///
/// ```
/// // gamma = 3, M = 1/2: rho/rho* = (1/(1/4) + 3) / 4 = 1.75.
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh::rayleigh_density_ratio(3.0_f64, 0.5).unwrap(),
///     1.75
/// );
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh::rayleigh_density_ratio(1.4_f64, 1.0).unwrap(),
///     1.0
/// );
/// ```
pub fn rayleigh_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_positive("mach", mach)?;
    let r = T::ONE / (mach * mach);
    value((r + gamma) / (gamma + T::ONE))
}

/// The Rayleigh velocity ratio `V/V* = (gamma + 1) / (1/M^2 + gamma)`.
///
/// The ratio is 0 at Mach 0 and 1 at Mach 1. `1/M^2` stays finite where `M^2` overflows.
/// Inputs as [`rayleigh_pressure_ratio`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` for an input outside its domain;
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Example
///
/// ```
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh::rayleigh_velocity_ratio(1.4_f64, 0.0).unwrap(),
///     0.0
/// );
/// // gamma = 3, M = 1/2: V/V* = 4 / (4 + 3) = 4/7.
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh::rayleigh_velocity_ratio(3.0_f64, 0.5).unwrap(),
///     4.0 / 7.0
/// );
/// ```
pub fn rayleigh_velocity_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let r = T::ONE / (mach * mach);
    value((gamma + T::ONE) / (r + gamma))
}

/// The Rayleigh stagnation-temperature ratio `T0/T0*`.
///
/// For `mach <= 1`, `2 (gamma + 1) M^2 (1 + q) / (1 + gamma M^2)^2` with
/// `q = (gamma - 1) M^2 / 2`. For `mach > 1`,
/// `2 (gamma + 1) (r + h) / (r + gamma)^2` with `r = 1/M^2` and `h = (gamma - 1) / 2`.
/// The ratio is 0 at Mach 0 and has its maximum 1 at Mach 1. Inputs as
/// [`rayleigh_pressure_ratio`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` for an input outside its domain;
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Example
///
/// ```
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh::rayleigh_total_temperature_ratio(1.4_f64, 0.0)
///         .unwrap(),
///     0.0
/// );
/// // gamma = 3: at Mach 1 the ratio is 1.
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh::rayleigh_total_temperature_ratio(3.0_f64, 1.0)
///         .unwrap(),
///     1.0
/// );
/// ```
pub fn rayleigh_total_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    if mach <= T::ONE {
        let d = T::ONE + gamma * mach * mach;
        let q = half_gamma_minus_one_mach_squared(gamma, mach);
        value(T::TWO * (gamma + T::ONE) * mach * mach * (T::ONE + q) / (d * d))
    } else {
        let r = T::ONE / (mach * mach);
        let h = (gamma - T::ONE) * T::HALF;
        value(T::TWO * (gamma + T::ONE) * (r + h) / ((r + gamma) * (r + gamma)))
    }
}

/// The Rayleigh stagnation-pressure ratio `p0/p0*`.
///
/// Computed as `exp(x + ln(p))` with `p = p/p*` and
/// `x = gamma / (gamma - 1) * ln_1p((gamma - 1) (M - 1) (M + 1) / (gamma + 1))`.
/// Adding `ln(p)` before the exponential keeps a finite value where `exp(x)` alone
/// overflows. The ratio is 1 at Mach 1. Inputs as [`rayleigh_pressure_ratio`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` for an input outside its domain;
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Example
///
/// ```
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh::rayleigh_total_pressure_ratio(1.4_f64, 1.0).unwrap(),
///     1.0
/// );
/// // gamma = 3, Mach 0: p0/p0* = sqrt(2).
/// let r =
///     ricemath_fluid_compressible::rayleigh::rayleigh_total_pressure_ratio(3.0_f64, 0.0).unwrap();
/// let expect = 2.0_f64.sqrt();
/// assert!((r - expect).abs() <= 16.0 * f64::EPSILON * expect);
/// ```
pub fn rayleigh_total_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let w = (mach - T::ONE) * (mach + T::ONE);
    let p = (gamma + T::ONE) / (T::ONE + gamma * mach * mach);
    let x = gamma / (gamma - T::ONE) * ((gamma - T::ONE) * w / (gamma + T::ONE)).ln_1p();
    value((x + p.ln()).exp())
}

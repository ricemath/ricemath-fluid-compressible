//! Rayleigh flow (flow with heat addition and no friction in a duct of constant area): the
//! ratios to the sonic state.
//!
//! The specification is in `spec/rayleigh.yaml`; the tests are in `tests/rayleigh.rs`.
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

/// Use this to find how the pressure compares with its value at Mach 1 in a duct with heating.
///
/// The Rayleigh pressure ratio `p/p* = (gamma + 1) / (1 + gamma M^2)`.
///
/// `gamma` is the ratio of specific heats of a perfect gas (finite, greater than 1) and
/// `mach` the Mach number (finite, at least 0). The ratio is 1 at Mach 1 and `gamma + 1`
/// at Mach 0.
///
/// # Usage
///
/// Use for static pressure with heat addition. For stagnation pressure, use
/// [`rayleigh_total_pressure_ratio`]. With friction, use [`fanno_pressure_ratio`](crate::fanno_pressure_ratio).
/// `gamma`: no unit, finite, greater than 1. `mach`: no unit, finite, at least 0.
/// The result is `p/p*`: divide two results to get `p2/p1`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` (checked in that order) outside those ranges;
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::rayleigh_pressure_ratio;
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let p = rayleigh_pressure_ratio(1.4_f64, 2.0)?;
///     assert!((p - 4.0 / 11.0).abs() < 1e-15);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`rayleigh_mach_from_pressure_ratio`](crate::rayleigh_mach_from_pressure_ratio): the inverse, `M` from `p/p*`.
/// - [`rayleigh_total_pressure_ratio`]: stagnation, not static, pressure.
///
/// # How it fits
///
/// Use [`crate::rayleigh_inverse::rayleigh_mach_from_pressure_ratio`] to recover the Mach number from this ratio.
///
/// The result compares local pressure with pressure at the sonic reference state. Momentum
/// conservation gives a ratio that falls as squared Mach number grows. The [Rayleigh-flow
/// relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the method. Mach 0 is allowed,
/// and the ratio is one at Mach 1.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/rayleigh.md#rayleigh_pressure_ratio`.
pub fn rayleigh_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    value((gamma + T::ONE) / (T::ONE + gamma * mach * mach))
}

/// Use this to find how the temperature compares with its value at Mach 1 in a duct with heating.
///
/// The Rayleigh temperature ratio `T/T* = t^2`, `t = (gamma + 1) / (1/M + gamma M)`.
///
/// The ratio is 0 at Mach 0 and 1 at Mach 1. Its maximum is `(gamma + 1)^2 / (4 gamma)`,
/// at `M = 1 / sqrt(gamma)`, not at Mach 1. Inputs as [`rayleigh_pressure_ratio`].
///
/// # Usage
///
/// Use for static temperature. For heat added, use [`rayleigh_total_temperature_ratio`].
/// `gamma`: no unit, finite, greater than 1. `mach`: no unit, finite, at least 0.
/// Do not assume that the maximum is at Mach 1: two Mach numbers can give one `T/T*`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` (checked in that order) outside those ranges;
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::rayleigh_temperature_ratio;
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let t = rayleigh_temperature_ratio(1.4_f64, 2.0)?;
///     assert!((t - 64.0 / 121.0).abs() < 1e-15);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`rayleigh_total_temperature_ratio`]: stagnation temperature, the measure of heat added.
/// - [`rayleigh_pressure_ratio`]: `p/p*` of the same state.
///
/// # How it fits
///
/// Use [`rayleigh_total_temperature_ratio`] to compare the related sonic-reference ratio.
///
/// The result compares local temperature with temperature at the sonic reference state. The formula
/// combines pressure and density changes from momentum and mass conservation. The [Rayleigh-flow
/// relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the method. The largest static
/// temperature occurs at Mach one divided by the square root of gamma, so Mach 1 is not its peak.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/rayleigh.md#rayleigh_temperature_ratio`.
pub fn rayleigh_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let t = (gamma + T::ONE) / (T::ONE / mach + gamma * mach);
    value(t * t)
}

/// Use this to find how the density compares with its value at Mach 1 in a duct with heating.
///
/// The Rayleigh density ratio `rho/rho* = (1/M^2 + gamma) / (gamma + 1)`.
///
/// `mach` must be greater than 0: the ratio is infinite at Mach 0. It is 1 at Mach 1.
/// `1/M^2` stays finite where `M^2` overflows.
///
/// # Usage
///
/// Use for static density. It is the reciprocal of [`rayleigh_velocity_ratio`].
/// `gamma`: no unit, finite, greater than 1. `mach`: no unit, finite, greater than 0.
/// Mach 0 is an error here, but not in the other Rayleigh ratios.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` (checked in that order) outside those ranges;
/// [`Error::NoValue`] when the result is not a finite value of the type (very small `mach`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::rayleigh_density_ratio;
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let rho = rayleigh_density_ratio(1.4_f64, 2.0)?;
///     assert!((rho - 11.0 / 16.0).abs() < 1e-15);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`rayleigh_velocity_ratio`]: `V/V*`, the reciprocal.
/// - [`fanno_density_ratio`](crate::fanno_density_ratio): the same ratio with friction, not heat.
///
/// # How it fits
///
/// Use [`rayleigh_velocity_ratio`] to compare the related sonic-reference ratio.
///
/// The result compares local density with density at the sonic reference state. Mass and momentum
/// conservation relate the density to the squared Mach number. The [Rayleigh-flow
/// relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the method. Mach must be
/// positive because the density ratio grows without bound toward Mach 0.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/rayleigh.md#rayleigh_density_ratio`.
pub fn rayleigh_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_positive("mach", mach)?;
    let r = T::ONE / (mach * mach);
    value((r + gamma) / (gamma + T::ONE))
}

/// Use this to find how the gas speed compares with its value at Mach 1 in a duct with heating.
///
/// The Rayleigh velocity ratio `V/V* = (gamma + 1) / (1/M^2 + gamma)`.
///
/// The ratio is 0 at Mach 0 and 1 at Mach 1. `1/M^2` stays finite where `M^2` overflows.
/// Inputs as [`rayleigh_pressure_ratio`].
///
/// # Usage
///
/// Use for flow velocity. It is the reciprocal of [`rayleigh_density_ratio`].
/// `gamma`: no unit, finite, greater than 1. `mach`: no unit, finite, at least 0.
/// `V/V*` is a velocity ratio, not a Mach number ratio.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` (checked in that order) outside those ranges;
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::rayleigh_velocity_ratio;
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let v = rayleigh_velocity_ratio(1.4_f64, 2.0)?;
///     assert!((v - 16.0 / 11.0).abs() < 1e-15);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`rayleigh_density_ratio`]: `rho/rho*`, the reciprocal.
/// - [`fanno_velocity_ratio`](crate::fanno_velocity_ratio): the same ratio with friction, not heat.
///
/// # How it fits
///
/// Use [`rayleigh_density_ratio`] to compare the related sonic-reference ratio.
///
/// The result compares local speed with speed at the sonic reference state. Mass conservation makes
/// it the reciprocal of the density ratio when Mach is positive. The [Rayleigh-flow
/// relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the method. Mach 0 is allowed
/// and gives zero speed ratio.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/rayleigh.md#rayleigh_velocity_ratio`.
pub fn rayleigh_velocity_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let r = T::ONE / (mach * mach);
    value((gamma + T::ONE) / (r + gamma))
}

/// Use this to find how much heat the flow can still take before it reaches Mach 1. It compares the
/// stagnation temperature with its value at Mach 1.
///
/// The Rayleigh stagnation-temperature ratio `T0/T0*`.
///
/// For `mach <= 1`, `2 (gamma + 1) M^2 (1 + q) / (1 + gamma M^2)^2` with
/// `q = (gamma - 1) M^2 / 2`. For `mach > 1`,
/// `2 (gamma + 1) (r + h) / (r + gamma)^2` with `r = 1/M^2` and `h = (gamma - 1) / 2`.
/// The ratio is 0 at Mach 0 and has its maximum 1 at Mach 1. Inputs as
/// [`rayleigh_pressure_ratio`].
///
/// # Usage
///
/// Use to relate heat added to Mach number. For static temperature, use
/// [`rayleigh_temperature_ratio`].
/// `gamma`: no unit, finite, greater than 1. `mach`: no unit, finite, at least 0.
/// Do not pass or expect the isentropic `T0/T`: this ratio is `T0/T0*`, at most 1.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` (checked in that order) outside those ranges;
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::rayleigh_total_temperature_ratio;
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let t0 = rayleigh_total_temperature_ratio(1.4_f64, 2.0)?;
///     assert!((t0 - 96.0 / 121.0).abs() < 1e-15);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`rayleigh_mach_from_total_temperature_ratio`](crate::rayleigh_mach_from_total_temperature_ratio): the inverse, on a chosen branch.
/// - [`rayleigh_temperature_ratio`]: static, not stagnation, temperature.
/// - [`isentropic_temperature_ratio`](crate::isentropic_temperature_ratio): `T0/T` of one state without heat addition.
///
/// # How it fits
///
/// Use [`crate::rayleigh_inverse::rayleigh_mach_from_total_temperature_ratio`] to recover the Mach
/// number from this ratio.
///
/// The result compares local temperature at rest with its value at the sonic reference state. The
/// calculation combines the static temperature ratio with the heating due to bringing the gas to
/// rest. The [Rayleigh-flow relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the
/// method. The ratio peaks at Mach 1, so its inverse needs a chosen branch.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/rayleigh.md#rayleigh_total_temperature_ratio`.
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

/// Use this to find how the stagnation pressure compares with its value at Mach 1 in a duct with heating.
///
/// The Rayleigh stagnation-pressure ratio `p0/p0*`.
///
/// Computed as `exp(x + ln(p))` with `p = p/p*` and
/// `x = gamma / (gamma - 1) * ln_1p((gamma - 1) (M - 1) (M + 1) / (gamma + 1))`.
/// Adding `ln(p)` before the exponential keeps a finite value where `exp(x)` alone
/// overflows. The ratio is 1 at Mach 1. Inputs as [`rayleigh_pressure_ratio`].
///
/// # Usage
///
/// Use for the stagnation-pressure change from heat addition. For static pressure, use
/// [`rayleigh_pressure_ratio`].
/// `gamma`: no unit, finite, greater than 1. `mach`: no unit, finite, at least 0.
/// Do not confuse it with the isentropic `p0/p`. A very large `mach` can overflow.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` (checked in that order) outside those ranges;
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::rayleigh_total_pressure_ratio;
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let p0 = rayleigh_total_pressure_ratio(1.4_f64, 2.0)?;
///     let expected = 4.0 / 11.0 * 1.5_f64.powf(3.5);
///     assert!((p0 - expected).abs() < 1e-14);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`rayleigh_mach_from_total_pressure_ratio`](crate::rayleigh_mach_from_total_pressure_ratio): the inverse, on a chosen branch.
/// - [`rayleigh_pressure_ratio`]: static, not stagnation, pressure.
/// - [`fanno_total_pressure_ratio`](crate::fanno_total_pressure_ratio): the same ratio with friction, not heat.
///
/// # How it fits
///
/// Use [`crate::rayleigh_inverse::rayleigh_mach_from_total_pressure_ratio`] to recover the Mach number from this ratio.
///
/// The result compares local pressure at rest with its value at the sonic reference state. The
/// calculation combines the static pressure ratio with the pressure rise from bringing the gas to
/// rest. The [Rayleigh-flow relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the
/// method. The ratio has its minimum at Mach 1, so its inverse needs a chosen branch.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/rayleigh.md#rayleigh_total_pressure_ratio`.
pub fn rayleigh_total_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let w = (mach - T::ONE) * (mach + T::ONE);
    let p = (gamma + T::ONE) / (T::ONE + gamma * mach * mach);
    let x = gamma / (gamma - T::ONE) * ((gamma - T::ONE) * w / (gamma + T::ONE)).ln_1p();
    value((x + p.ln()).exp())
}

#[rustfmt::skip]
#[path = "generated/rayleigh.rs"]
mod forms;
pub use forms::*;

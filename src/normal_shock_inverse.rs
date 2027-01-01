//! The upstream Mach number of a normal shock from a ratio across it or from the
//! downstream Mach number.
//!
//! The specification is in `spec/normal_shock_inverse.yaml`.
//! Tests: `tests/normal_shock_inverse.rs`.
//!
//! ```text
//! pub fn normal_shock_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! pub fn normal_shock_mach_from_density_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! pub fn normal_shock_mach_from_temperature_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! pub fn normal_shock_mach_from_downstream_mach<T: Float>(gamma: T, mach2: T) -> Result<T, Error>
//! pub fn normal_shock_mach_from_total_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! ```
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `ratio` or `mach2` finite and at
//! least 0 (`crate::error::check_non_negative`). A value that no upstream Mach number at or
//! above 1 gives is [`Error::NoValue`]: a pressure or temperature ratio below 1; a density
//! ratio below 1 or at or above `(gamma + 1) / (gamma - 1)`; `mach2` above 1 or with
//! `mach2^2 <= (gamma - 1) / (2 gamma)`; a total pressure ratio of 0 or above 1.
//! Ratio 1, and `mach2` = 1, are no shock: the Mach number is 1.
//!
//! Method (design points C6 and C9 of `PLAN.md`), `g = gamma`:
//!
//! ```text
//! from p2/p1:     M = sqrt(1 + (g + 1) / (2 * g) * (ratio - 1))
//! from rho2/rho1: M = sqrt(2 * ratio / ((g + 1) - (g - 1) * ratio))
//! from T2/T1:     M = sqrt(x), x the positive root of
//!                 2 g (g - 1) x^2 + b x - 2 (g - 1) = 0 with
//!                 nb = -b = 2 * (g - 1)^2 + (ratio - 1) * (g + 1)^2  (no cancellation),
//!                 x = (nb + sqrt(nb * nb + 16 * g * (g - 1)^2)) / (4 * g * (g - 1))
//! from M2:        M = sqrt((2 + (g - 1) * mach2^2) / (2 * g * mach2^2 - (g - 1)))
//! from p02/p01:   ratio == 1 gives 1; else
//!                 crate::solve::solve_monotone(f, 1, 2, Grow::Up, ratio),
//!                 f(m) = crate::normal_shock::normal_shock_total_pressure_ratio(gamma, m)
//! ```
//!
//! Each result goes through `crate::error::value`.

use crate::error::{Error, check_gamma, check_non_negative, value};
use crate::float::Float;
use crate::normal_shock::normal_shock_total_pressure_ratio;
use crate::solve::{Grow, solve_monotone};

fn inputs<T: Float>(gamma: T, name: &'static str, v: T) -> Result<(), Error> {
    check_gamma(gamma)?;
    check_non_negative(name, v)
}

fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Use this to find how fast the flow was before a straight shock, when you know the pressure jump.
///
/// Upstream Mach number from the static pressure ratio `p2/p1`.
///
/// # Usage
///
/// Use to infer upstream Mach from the static pressure ratio `ratio = p2/p1`;
/// use [`normal_shock_pressure_ratio`](crate::normal_shock_pressure_ratio) for the forward calculation.
/// Both inputs are dimensionless and finite, with specific-heat ratio `gamma > 1`
/// and physical `ratio >= 1`; `ratio = 1` gives Mach 1 (no shock).
/// Do not supply the stagnation pressure ratio or reverse the pressure ratio.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `ratio < 0`,
/// checked in argument order. [`Error::NoValue`] is a ratio below 1, or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_mach_from_pressure_ratio;
/// assert_eq!(normal_shock_mach_from_pressure_ratio(2.0_f64, 5.0).unwrap(), 2.0);
/// ```
///
/// # See also
///
/// - [`normal_shock_pressure_ratio`](crate::normal_shock_pressure_ratio): compute the forward ratio.
/// - [`normal_shock_mach_from_total_pressure_ratio`]: use stagnation pressure loss.
///
/// # How it fits
///
/// Use [`crate::normal_shock::normal_shock_pressure_ratio`] to predict the ratio from a known upstream Mach number.
///
/// The result is the upstream Mach number that gives the measured pressure ratio. The calculation
/// rearranges the pressure jump and takes a square root. The [normal-shock
/// relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the
/// method. The ratio must be at least one, with one giving Mach 1.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/normal_shock_inverse.md#normal_shock_mach_from_pressure_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (105), p. 620 (PDF p. 9); read: the author of the register read it.
pub fn normal_shock_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    inputs(gamma, "ratio", ratio)?;
    if ratio < T::ONE {
        return Err(no_value("a pressure ratio below 1 is not a normal shock"));
    }
    if ratio == T::ONE {
        return value(T::ONE);
    }
    let x = T::ONE + (gamma + T::ONE) / (T::TWO * gamma) * (ratio - T::ONE);
    value(x.sqrt())
}

/// Use this to find how fast the flow was before a straight shock, when you know the density jump.
///
/// Upstream Mach number from the density ratio `rho2/rho1`.
///
/// # Usage
///
/// Use to infer upstream Mach from `ratio = rho2/rho1`; use
/// [`normal_shock_density_ratio`](crate::normal_shock_density_ratio) for the forward calculation.
/// Both inputs are dimensionless and finite, with specific-heat ratio `gamma > 1`
/// and `1 <= ratio < (gamma + 1) / (gamma - 1)`; `ratio = 1` gives Mach 1.
/// The upper limit requires infinite Mach and is excluded; values within rounding
/// of that limit may be indistinguishable from it and are rejected. Prefer `f64`
/// when resolving ratios near the limit.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `ratio < 0`,
/// checked in argument order. [`Error::NoValue`] is a ratio outside `[1, (gamma + 1) / (gamma - 1))`, or a
/// nonfinite result. Values indistinguishable from the upper density limit are also rejected.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_mach_from_density_ratio;
/// assert_eq!(normal_shock_mach_from_density_ratio(2.0_f64, 2.0).unwrap(), 2.0);
/// ```
///
/// # See also
///
/// - [`normal_shock_density_ratio`](crate::normal_shock_density_ratio): compute the forward ratio.
/// - [`normal_shock_mach_from_pressure_ratio`]: use static pressure measurements.
///
/// # How it fits
///
/// Use [`crate::normal_shock::normal_shock_density_ratio`] to predict the ratio from a known upstream Mach number.
///
/// The result is the upstream Mach number that gives the measured density ratio. The calculation
/// rearranges the compression formula and takes a square root. The [normal-shock
/// relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the
/// method. The finite density limit is excluded, and rounding near it can hide a valid finite Mach
/// number.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/normal_shock_inverse.md#normal_shock_mach_from_density_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (94), p. 619 (PDF p. 8), solved for M1; read: the author of the register read it.
pub fn normal_shock_mach_from_density_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    inputs(gamma, "ratio", ratio)?;
    if ratio < T::ONE {
        return Err(no_value("a density ratio below 1 is not a normal shock"));
    }
    if ratio == T::ONE {
        return value(T::ONE);
    }
    let gm1 = gamma - T::ONE;
    let gp1 = gamma + T::ONE;
    // `(g + 1) / (g - 1)` can round above a ratio that is already the limit
    // (`gamma = 1.4`, `ratio = 6`). A small denominator needs a second
    // check to distinguish the rounded limit from a finite inverse.
    let denom = gp1 - gm1 * ratio;
    if denom <= gp1 * T::EPSILON {
        // Resolve a small positive gap through the equivalent gamma limit.
        // If that limit rounds to gamma, the inputs still describe the excluded
        // asymptote. Otherwise use 2 - (g - 1) (r - 1), avoiding the rounded g + 1.
        let rm1 = ratio - T::ONE;
        let gamma_limit = (ratio + T::ONE) / rm1;
        let delta = T::TWO - gm1 * rm1;
        if gamma_limit > gamma && delta > T::ZERO {
            return value((T::TWO * ratio / delta).sqrt());
        }
        return Err(no_value(
            "a density ratio at or above (gamma + 1) / (gamma - 1) is not a normal shock",
        ));
    }
    value((T::TWO * ratio / denom).sqrt())
}

/// Use this to find how fast the flow was before a straight shock, when you know the temperature jump.
///
/// Upstream Mach number from the temperature ratio `T2/T1`.
///
/// # Usage
///
/// Use to infer upstream Mach from `ratio = T2/T1`; use
/// [`normal_shock_temperature_ratio`](crate::normal_shock_temperature_ratio) for the forward calculation.
/// Both inputs are dimensionless and finite, with specific-heat ratio `gamma > 1`
/// and physical `ratio >= 1`; `ratio = 1` gives Mach 1 (no shock).
/// Form the ratio with absolute temperatures, not Celsius or Fahrenheit readings.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `ratio < 0`,
/// checked in argument order. [`Error::NoValue`] is a ratio below 1, or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_mach_from_temperature_ratio;
/// assert_eq!(normal_shock_mach_from_temperature_ratio(2.0_f64, 2.5).unwrap(), 2.0);
/// ```
///
/// # See also
///
/// - [`normal_shock_temperature_ratio`](crate::normal_shock_temperature_ratio): compute the forward ratio.
/// - [`normal_shock_mach_from_density_ratio`]: use density measurements.
///
/// # How it fits
///
/// Use [`crate::normal_shock::normal_shock_temperature_ratio`] to predict the ratio from a known upstream Mach number.
///
/// The result is the upstream Mach number that gives the measured temperature ratio. The
/// calculation solves a quadratic equation, an equation with a squared unknown, for the squared
/// Mach number. The [normal-shock
/// relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the
/// method. The ratio must be at least one and must use absolute temperatures.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/normal_shock_inverse.md#normal_shock_mach_from_temperature_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (95), p. 619 (PDF p. 8), solved for M1; read: the author of the register read it.
pub fn normal_shock_mach_from_temperature_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    inputs(gamma, "ratio", ratio)?;
    if ratio < T::ONE {
        return Err(no_value(
            "a temperature ratio below 1 is not a normal shock",
        ));
    }
    if ratio == T::ONE {
        return value(T::ONE);
    }
    let gm1 = gamma - T::ONE;
    let gp1 = gamma + T::ONE;
    let nb = T::TWO * (gm1 * gm1) + (ratio - T::ONE) * (gp1 * gp1);
    let sixteen = T::TWO * T::TWO * T::TWO * T::TWO;
    let disc = nb * nb + sixteen * gamma * (gm1 * gm1);
    let four = T::TWO * T::TWO;
    let x = (nb + disc.sqrt()) / (four * gamma * gm1);
    value(x.sqrt())
}

/// Use this to find how fast the flow was before a straight shock, when you know its Mach number after the shock.
///
/// Upstream Mach number from the downstream Mach number.
///
/// # Usage
///
/// Use to recover upstream Mach from downstream `mach2`; use
/// [`normal_shock_mach`](crate::normal_shock_mach) when upstream Mach is already known.
/// Both inputs are dimensionless and finite, with specific-heat ratio `gamma > 1`
/// and `sqrt((gamma - 1) / (2 * gamma)) < mach2 <= 1`.
/// `mach2 = 1` gives Mach 1. The lower limit requires infinite upstream Mach and
/// is excluded; do not pass the upstream Mach number here.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach2 < 0`,
/// checked in argument order. [`Error::NoValue`] is a downstream Mach outside `(sqrt((gamma - 1) / (2 gamma)), 1]`,
/// or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_mach_from_downstream_mach;
/// // gamma = 2, mach2 = 0.75: M^2 = 41/20.
/// let m = normal_shock_mach_from_downstream_mach(2.0_f64, 0.75).unwrap();
/// assert!((m * m - 2.05).abs() <= 256.0 * f64::EPSILON * 2.05);
/// ```
///
/// # See also
///
/// - [`normal_shock_mach`](crate::normal_shock_mach): compute downstream Mach.
/// - [`normal_shock_mach_from_pressure_ratio`]: use a static pressure ratio.
///
/// # How it fits
///
/// Use [`crate::normal_shock::normal_shock_mach`] when the upstream Mach number is already known.
///
/// The result is the Mach number before a normal shock. The calculation reverses the
/// downstream-Mach formula using a square root. The [normal-shock
/// relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the
/// method. The downstream Mach number must exceed its infinite-upstream-speed limit and be at most
/// one.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/normal_shock_inverse.md#normal_shock_mach_from_downstream_mach`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (96), p. 619 (PDF p. 8), solved for M1; read: the author of the register read it.
pub fn normal_shock_mach_from_downstream_mach<T: Float>(gamma: T, mach2: T) -> Result<T, Error> {
    inputs(gamma, "mach2", mach2)?;
    let gm1 = gamma - T::ONE;
    if mach2 > T::ONE || mach2 * mach2 <= gm1 / (T::TWO * gamma) {
        return Err(no_value(
            "downstream Mach above 1 or at or below its lower limit is not a normal shock",
        ));
    }
    if mach2 == T::ONE {
        return value(T::ONE);
    }
    let m2 = mach2 * mach2;
    let numer = T::TWO + gm1 * m2;
    let denom = T::TWO * gamma * m2 - gm1;
    value((numer / denom).sqrt())
}

/// Use this to find how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.
///
/// Upstream Mach number from the total pressure ratio `p02/p01`.
///
/// # Usage
///
/// Use to infer upstream Mach from stagnation pressure loss `ratio = p02/p01`;
/// use [`normal_shock_total_pressure_ratio`] for the forward calculation.
/// Both inputs are dimensionless and finite, with specific-heat ratio `gamma > 1`
/// and `0 < ratio <= 1`; `ratio = 1` gives Mach 1 (no shock).
/// Do not pass `p02/p1` or an underflowed zero. Near no shock the inversion is
/// ill-conditioned; prefer `f64` to resolve small stagnation pressure losses.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `ratio < 0`,
/// checked in argument order. [`Error::NoValue`] is a ratio of 0 or above 1, or a ratio no finite Mach number
/// gives, or a nonfinite result. [`Error::NoConvergence`] is the solver step limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_total_pressure_ratio;
/// use ricemath_fluid_compressible::normal_shock_mach_from_total_pressure_ratio;
/// assert_eq!(normal_shock_mach_from_total_pressure_ratio(1.4_f64, 1.0).unwrap(), 1.0);
/// let ratio = normal_shock_total_pressure_ratio(1.4_f64, 2.0).unwrap();
/// let m = normal_shock_mach_from_total_pressure_ratio(1.4, ratio).unwrap();
/// assert!((m - 2.0).abs() <= 256.0 * f64::EPSILON * 2.0);
/// ```
///
/// # See also
///
/// - [`normal_shock_total_pressure_ratio`]: compute the forward ratio.
/// - [`normal_shock_mach_from_pressure_ratio`]: use static pressure rise.
///
/// # How it fits
///
/// Use [`crate::normal_shock::normal_shock_total_pressure_ratio`] to predict the ratio from a known
/// upstream Mach number.
///
/// The result is the upstream Mach number that gives the measured total pressure ratio. The solver
/// narrows an interval whose pressure-loss ratios surround the target. The [Illinois false-position
/// method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. The ratio must be
/// greater than zero and at most one, and one gives Mach 1.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/normal_shock_inverse.md#normal_shock_mach_from_total_pressure_ratio`.
/// - formula: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (99), p. 619 (PDF p. 8), inverted for M1 by the solver; read: the author of the register read it.
pub fn normal_shock_mach_from_total_pressure_ratio<T: Float>(
    gamma: T,
    ratio: T,
) -> Result<T, Error> {
    inputs(gamma, "ratio", ratio)?;
    if ratio == T::ZERO || ratio > T::ONE {
        return Err(no_value(
            "a total pressure ratio of 0 or above 1 is not a normal shock",
        ));
    }
    if ratio == T::ONE {
        return value(T::ONE);
    }
    let mach = solve_monotone(
        |m| normal_shock_total_pressure_ratio(gamma, m),
        T::ONE,
        T::TWO,
        Grow::Up,
        ratio,
    )?;
    value(mach)
}

#[rustfmt::skip]
#[path = "generated/normal_shock_inverse.rs"]
mod forms;
pub use forms::*;

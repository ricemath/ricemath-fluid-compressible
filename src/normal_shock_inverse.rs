//! The upstream Mach number of a normal shock from a ratio across it or from the
//! downstream Mach number.
//!
//! Row `NORMAL-SHOCK-INVERSE`. Spec: `spec/normal_shock_inverse.yaml`.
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

/// Upstream Mach number from the static pressure ratio `p2/p1`.
///
/// `M = sqrt(1 + (gamma + 1) / (2 gamma) * (ratio - 1))`.
/// `gamma` must be finite and greater than 1. `ratio` must be finite and at least 0.
/// A ratio below 1 is not a normal shock. A ratio of 1 is no shock and gives 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"gamma"` or `"ratio"` outside its domain, checked in that
/// order. [`Error::NoValue`] is a ratio below 1, or a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_inverse::normal_shock_mach_from_pressure_ratio;
/// assert_eq!(normal_shock_mach_from_pressure_ratio(2.0_f64, 5.0).unwrap(), 2.0);
/// ```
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

/// Upstream Mach number from the density ratio `rho2/rho1`.
///
/// `M = sqrt(2 * ratio / ((gamma + 1) - (gamma - 1) * ratio))`.
/// `gamma` must be finite and greater than 1. `ratio` must be finite and at least 0.
/// A ratio below 1, or at or above `(gamma + 1) / (gamma - 1)`, is not a normal shock.
/// A ratio of 1 is no shock and gives 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"gamma"` or `"ratio"` outside its domain, checked in that
/// order. [`Error::NoValue`] is a ratio outside `[1, (gamma + 1) / (gamma - 1))`, or a
/// nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_inverse::normal_shock_mach_from_density_ratio;
/// assert_eq!(normal_shock_mach_from_density_ratio(2.0_f64, 2.0).unwrap(), 2.0);
/// ```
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
    // (`gamma = 1.4`, `ratio = 6`). A denominator within the rounding of `g + 1` is that limit.
    let denom = gp1 - gm1 * ratio;
    if denom <= gp1 * T::EPSILON {
        return Err(no_value(
            "a density ratio at or above (gamma + 1) / (gamma - 1) is not a normal shock",
        ));
    }
    value((T::TWO * ratio / denom).sqrt())
}

/// Upstream Mach number from the temperature ratio `T2/T1`.
///
/// `M = sqrt(x)` with `x` the positive root of `2 g (g - 1) x^2 + b x - 2 (g - 1) = 0`,
/// `g = gamma`, `nb = -b = 2 (g - 1)^2 + (ratio - 1) (g + 1)^2` (no cancellation) and
/// `x = (nb + sqrt(nb^2 + 16 g (g - 1)^2)) / (4 g (g - 1))`.
/// `gamma` must be finite and greater than 1. `ratio` must be finite and at least 0.
/// A ratio below 1 is not a normal shock. A ratio of 1 is no shock and gives 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"gamma"` or `"ratio"` outside its domain, checked in that
/// order. [`Error::NoValue`] is a ratio below 1, or a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_inverse::normal_shock_mach_from_temperature_ratio;
/// assert_eq!(normal_shock_mach_from_temperature_ratio(2.0_f64, 2.5).unwrap(), 2.0);
/// ```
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

/// Upstream Mach number from the downstream Mach number.
///
/// `M = sqrt((2 + (gamma - 1) mach2^2) / (2 gamma mach2^2 - (gamma - 1)))`.
/// `gamma` must be finite and greater than 1. `mach2` must be finite and at least 0.
/// `mach2` above 1, or `mach2^2 <= (gamma - 1) / (2 gamma)`, is not a normal shock.
/// `mach2` of 1 is no shock and gives 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"gamma"` or `"mach2"` outside its domain, checked in that
/// order. [`Error::NoValue`] is a downstream Mach outside `(sqrt((gamma - 1) / (2 gamma)), 1]`,
/// or a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_inverse::normal_shock_mach_from_downstream_mach;
/// // gamma = 2, mach2 = 0.75: M^2 = 41/20.
/// let m = normal_shock_mach_from_downstream_mach(2.0_f64, 0.75).unwrap();
/// assert!((m * m - 2.05).abs() < 1e-12);
/// ```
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

/// Upstream Mach number from the total pressure ratio `p02/p01`.
///
/// A ratio of 1 is no shock and gives 1. Any other ratio in `(0, 1)` is the root of
/// [`normal_shock_total_pressure_ratio`](crate::normal_shock::normal_shock_total_pressure_ratio)
/// from the bracket `[1, 2]`, grown upward.
/// `gamma` must be finite and greater than 1. `ratio` must be finite and at least 0.
/// A ratio of 0 or above 1 is not a normal shock.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"gamma"` or `"ratio"` outside its domain, checked in that
/// order. [`Error::NoValue`] is a ratio of 0 or above 1, or a ratio no finite Mach number
/// gives. [`Error::NoConvergence`] is the solver step limit.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::normal_shock::normal_shock_total_pressure_ratio;
/// use ricemath_fluid_compressible::normal_shock_inverse::normal_shock_mach_from_total_pressure_ratio;
/// assert_eq!(normal_shock_mach_from_total_pressure_ratio(1.4_f64, 1.0).unwrap(), 1.0);
/// let ratio = normal_shock_total_pressure_ratio(1.4_f64, 2.0).unwrap();
/// let m = normal_shock_mach_from_total_pressure_ratio(1.4, ratio).unwrap();
/// assert!((m - 2.0).abs() < 1e-12);
/// ```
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

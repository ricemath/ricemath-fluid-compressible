//! The Mach number of isentropic flow from a stagnation ratio or from the area ratio.
//!
//! Row: `ISENTROPIC-INVERSE-SOLVES`. Spec: `spec/isentropic_inverse.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), functions `isentropic_mach_from_*`.
//!
//! With `g = gamma` and `r` the ratio (`T0/T`, `p0/p`, `rho0/rho` or `A/A*`):
//!
//! ```text
//! from T0/T:     M = sqrt((r - 1) * 2 / (g - 1))
//! from p0/p:     M = sqrt(2 / (g - 1) * exp_m1((g - 1) / g * ln(r)))
//! from rho0/rho: M = sqrt(2 / (g - 1) * exp_m1((g - 1) * ln(r)))
//! from A/A*:     r == 1 gives 1 for both regimes; else the private solver on
//!                isentropic_area_ratio, Grow::Down from 0.5 to 1 (subsonic) or
//!                Grow::Up from 1 to 2 (supersonic)
//! ```
//!
//! The forms with `exp_m1` keep their accuracy when `gamma` is near 1: the power form
//! `r^((g - 1) / g) - 1` cancels (design points C6 and C9 of `PLAN.md`). A ratio below 1
//! is not a value of any of these forward functions.

use crate::error::{Error, check_gamma, check_non_negative, value};
use crate::float::Float;
use crate::isentropic::isentropic_area_ratio;
use crate::regime::Regime;
use crate::solve::{Grow, solve_monotone};

/// Checks `gamma`, then `ratio`. A ratio below 1 is [`Error::NoValue`].
fn checked_ratio<T: Float>(gamma: T, ratio: T) -> Result<(), Error> {
    check_gamma(gamma)?;
    check_non_negative("ratio", ratio)?;
    if ratio < T::ONE {
        Err(Error::NoValue {
            reason: "no Mach number gives a ratio below 1",
        })
    } else {
        Ok(())
    }
}

/// The Mach number of isentropic flow from the stagnation temperature ratio `T0/T`.
///
/// `M = sqrt((ratio - 1) * 2 / (gamma - 1))`.
///
/// `gamma` is the ratio of specific heats (finite, greater than 1) and `ratio` is `T0/T`
/// (finite and at least 0). A ratio below 1 is not a stagnation temperature ratio. `gamma`
/// is checked first.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"ratio"` for an input outside its domain;
/// [`Error::NoValue`] when no Mach number gives `ratio`, or the result is not finite.
///
/// # Example
///
/// ```
/// // gamma = 1.5 and T0/T = 2: M = sqrt((2 - 1) * 2 / 0.5) = 2.
/// assert_eq!(
///     ricemath_fluid_compressible::isentropic_inverse::isentropic_mach_from_temperature_ratio(
///         1.5_f64, 2.0
///     ),
///     Ok(2.0)
/// );
/// assert_eq!(
///     ricemath_fluid_compressible::isentropic_inverse::isentropic_mach_from_temperature_ratio(
///         1.4_f64, 1.0
///     ),
///     Ok(0.0)
/// );
/// ```
pub fn isentropic_mach_from_temperature_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    checked_ratio(gamma, ratio)?;
    let q = (ratio - T::ONE) * T::TWO / (gamma - T::ONE);
    value(q.sqrt())
}

/// The Mach number of isentropic flow from the stagnation pressure ratio `p0/p`.
///
/// `M = sqrt(2 / (gamma - 1) * exp_m1((gamma - 1) / gamma * ln(ratio)))`.
///
/// The `exp_m1` form stays accurate when `gamma` is near 1 (the power
/// `ratio^((gamma - 1) / gamma) - 1` cancels). Inputs as
/// [`isentropic_mach_from_temperature_ratio`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"ratio"` for an input outside its domain;
/// [`Error::NoValue`] when no Mach number gives `ratio`, or the result is not finite.
///
/// # Example
///
/// ```
/// // p0/p = 1 is Mach 0 for every gamma.
/// assert_eq!(
///     ricemath_fluid_compressible::isentropic_inverse::isentropic_mach_from_pressure_ratio(
///         1.4_f64, 1.0
///     ),
///     Ok(0.0)
/// );
/// ```
pub fn isentropic_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    checked_ratio(gamma, ratio)?;
    let exponent = (gamma - T::ONE) / gamma * ratio.ln();
    let q = T::TWO / (gamma - T::ONE) * exponent.exp_m1();
    value(q.sqrt())
}

/// The Mach number of isentropic flow from the stagnation density ratio `rho0/rho`.
///
/// `M = sqrt(2 / (gamma - 1) * exp_m1((gamma - 1) * ln(ratio)))`.
///
/// The `exp_m1` form stays accurate when `gamma` is near 1 (the power
/// `ratio^(gamma - 1) - 1` cancels). Inputs as [`isentropic_mach_from_temperature_ratio`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"ratio"` for an input outside its domain;
/// [`Error::NoValue`] when no Mach number gives `ratio`, or the result is not finite.
///
/// # Example
///
/// ```
/// // rho0/rho = 1 is Mach 0 for every gamma.
/// assert_eq!(
///     ricemath_fluid_compressible::isentropic_inverse::isentropic_mach_from_density_ratio(
///         1.4_f64, 1.0
///     ),
///     Ok(0.0)
/// );
/// ```
pub fn isentropic_mach_from_density_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    checked_ratio(gamma, ratio)?;
    let exponent = (gamma - T::ONE) * ratio.ln();
    let q = T::TWO / (gamma - T::ONE) * exponent.exp_m1();
    value(q.sqrt())
}

/// The Mach number of isentropic flow from the area ratio `A/A*`, on the branch `regime`.
///
/// `A/A* = 1` gives Mach 1 for both [`Regime::Subsonic`] and [`Regime::Supersonic`]. Otherwise
/// the root of [`isentropic_area_ratio`] is taken with the private bracketing solver:
/// subsonic grows down from the bracket `0.5 .. 1`, supersonic grows up from `1 .. 2`.
///
/// `gamma` is checked first, then `ratio` (finite and at least 0). A ratio below 1 is not an
/// area ratio (`A/A*` is at least 1). The caller chooses the branch.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"ratio"` for an input outside its domain;
/// [`Error::NoValue`] when no Mach number of the branch gives `ratio`, or the result is not
/// finite; [`Error::NoConvergence`] when the solver reaches its step limit.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::Regime;
/// // A/A* = 1 is Mach 1 on both branches.
/// assert_eq!(
///     ricemath_fluid_compressible::isentropic_inverse::isentropic_mach_from_area_ratio(
///         1.4_f64,
///         1.0,
///         Regime::Subsonic,
///     ),
///     Ok(1.0)
/// );
/// assert_eq!(
///     ricemath_fluid_compressible::isentropic_inverse::isentropic_mach_from_area_ratio(
///         1.4_f64,
///         1.0,
///         Regime::Supersonic,
///     ),
///     Ok(1.0)
/// );
/// ```
pub fn isentropic_mach_from_area_ratio<T: Float>(
    gamma: T,
    ratio: T,
    regime: Regime,
) -> Result<T, Error> {
    checked_ratio(gamma, ratio)?;
    if ratio == T::ONE {
        return Ok(T::ONE);
    }
    let (lo, hi, grow) = match regime {
        Regime::Subsonic => (T::HALF, T::ONE, Grow::Down),
        Regime::Supersonic => (T::ONE, T::TWO, Grow::Up),
    };
    // Doubling the supersonic end (gamma near 1, f32) steps over the root into an
    // area ratio that is no longer finite. That value is above every finite target,
    // so the bracket can still close; a non-finite result is not a root.
    let mach = solve_monotone(
        |mach| match isentropic_area_ratio(gamma, mach) {
            Err(Error::NoValue { .. }) => Ok(T::MAX),
            other => other,
        },
        lo,
        hi,
        grow,
        ratio,
    )?;
    isentropic_area_ratio(gamma, mach)?;
    value(mach)
}

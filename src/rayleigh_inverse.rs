//! The Mach number of Rayleigh flow from a ratio to the sonic state.
//!
//! Status: implemented. Row `RAYLEIGH-FLOW-INVERSE`, spec
//! `spec/rayleigh_inverse.yaml`, tests `tests/rayleigh_inverse.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn rayleigh_mach_from_total_temperature_ratio<T: Float>(gamma: T, ratio: T, regime: Regime) -> Result<T, Error>
//! pub fn rayleigh_mach_from_total_pressure_ratio<T: Float>(gamma: T, ratio: T, regime: Regime) -> Result<T, Error>
//! pub fn rayleigh_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (column `branch`: `subsonic` or `supersonic` where the function has a
//! regime).
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `ratio` finite and at least 0
//! (`crate::error::check_non_negative("ratio", ratio)`). `Error::NoValue` where no Mach
//! number of the branch gives the ratio: `T0/T0*` above 1, or (supersonic) at or below
//! `(g^2 - 1) / g^2`; `p0/p0*` below 1, or (subsonic) above its value at Mach 0; `p/p*` of 0
//! or above `g + 1`.
//!
//! Method (design points C6 and C9 of `PLAN.md`), `g = gamma`:
//!
//! ```text
//! T0/T0*:  ratio == 1 gives 1; with f(m) = crate::rayleigh::rayleigh_total_temperature_ratio(gamma, m),
//!          Regime::Subsonic:   ratio == 0 gives 0; else solve_monotone(f, 0, 1, Grow::No, ratio)
//!          Regime::Supersonic: solve_monotone(f, 1, 2, Grow::Up, ratio)
//! p0/p0*:  ratio == 1 gives 1; with f(m) = crate::rayleigh::rayleigh_total_pressure_ratio(gamma, m),
//!          Regime::Subsonic:   solve_monotone(f, 0, 1, Grow::No, ratio)
//!          Regime::Supersonic: solve_monotone(f, 1, 2, Grow::Up, ratio)
//! p/p*:    M = sqrt(((g + 1) / ratio - 1) / g)
//! ```
//!
//! `solve_monotone` is `crate::solve::solve_monotone`; it gives `Error::NoValue` when the
//! ratio is outside the values of the bracket. Each result goes through
//! `crate::error::value`.

use crate::error::{Error, check_gamma, check_non_negative, value};
use crate::float::Float;
use crate::rayleigh::{rayleigh_total_pressure_ratio, rayleigh_total_temperature_ratio};
use crate::regime::Regime;
use crate::solve::{Grow, solve_monotone};

/// The Mach number from the Rayleigh stagnation-temperature ratio `T0/T0*`.
///
/// Solves `ratio = 2 (gamma + 1) M^2 (1 + (gamma - 1) M^2 / 2) / (1 + gamma M^2)^2`
/// on the chosen branch. `gamma` must be finite and greater than 1, then `ratio`
/// finite and at least 0. The subsonic range is `[0, 1]`; the supersonic range is
/// `((gamma^2 - 1) / gamma^2, 1]`. Both branches give exactly 1 for ratio 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `gamma` or `ratio`, checked in that order;
/// [`Error::NoValue`] for a ratio outside the branch range or a nonfinite result;
/// [`Error::NoConvergence`] if the solver reaches its step limit.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::Regime;
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh_inverse::rayleigh_mach_from_total_temperature_ratio(
///         1.4_f64, 1.0, Regime::Supersonic,
///     ).unwrap(),
///     1.0
/// );
/// ```
pub fn rayleigh_mach_from_total_temperature_ratio<T: Float>(
    gamma: T,
    ratio: T,
    regime: Regime,
) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("ratio", ratio)?;
    if ratio == T::ONE {
        return value(T::ONE);
    }
    let limit = ((gamma - T::ONE) / gamma) * ((gamma + T::ONE) / gamma);
    if ratio > T::ONE || (regime == Regime::Supersonic && ratio <= limit) {
        return Err(Error::NoValue {
            reason: "no Mach number of the branch gives the temperature ratio",
        });
    }
    if regime == Regime::Subsonic && ratio == T::ZERO {
        return value(T::ZERO);
    }
    let f = |mach| rayleigh_total_temperature_ratio(gamma, mach);
    let mach = match regime {
        Regime::Subsonic => solve_monotone(f, T::ZERO, T::ONE, Grow::No, ratio)?,
        Regime::Supersonic => solve_monotone(f, T::ONE, T::TWO, Grow::Up, ratio)?,
    };
    value(mach)
}

/// The Mach number from the Rayleigh stagnation-pressure ratio `p0/p0*`.
///
/// Solves `ratio = p * ((2 + (gamma - 1) M^2) / (gamma + 1))^(gamma / (gamma - 1))`,
/// where `p = (gamma + 1) / (1 + gamma M^2)`,
/// on the chosen branch. `gamma` must be finite and greater than 1, then `ratio`
/// finite and at least 0. The ratio must be at least 1; on the subsonic branch
/// it must not exceed the forward ratio at Mach 0. Ratio 1 gives exactly Mach 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `gamma` or `ratio`, checked in that order;
/// [`Error::NoValue`] for a ratio outside the branch range or a nonfinite result;
/// [`Error::NoConvergence`] if the solver reaches its step limit.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::Regime;
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh_inverse::rayleigh_mach_from_total_pressure_ratio(
///         1.4_f64, 1.0, Regime::Subsonic,
///     ).unwrap(),
///     1.0
/// );
/// ```
pub fn rayleigh_mach_from_total_pressure_ratio<T: Float>(
    gamma: T,
    ratio: T,
    regime: Regime,
) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("ratio", ratio)?;
    if ratio == T::ONE {
        return value(T::ONE);
    }
    if ratio < T::ONE {
        return Err(Error::NoValue {
            reason: "the total pressure ratio must be at least 1",
        });
    }
    let f = |mach| rayleigh_total_pressure_ratio(gamma, mach);
    let mach = match regime {
        Regime::Subsonic => solve_monotone(f, T::ZERO, T::ONE, Grow::No, ratio)?,
        Regime::Supersonic => solve_monotone(f, T::ONE, T::TWO, Grow::Up, ratio)?,
    };
    value(mach)
}

/// The Mach number from the Rayleigh pressure ratio `p/p*`.
///
/// Computes `M = sqrt(((gamma + 1) / ratio - 1) / gamma)`. `gamma` must be finite
/// and greater than 1, then `ratio` finite and at least 0. A finite Mach number
/// exists only for `0 < ratio <= gamma + 1`; the upper endpoint gives Mach 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `gamma` or `ratio`, checked in that order;
/// [`Error::NoValue`] for a ratio outside the range or a nonfinite result.
///
/// # Example
///
/// ```
/// assert_eq!(
///     ricemath_fluid_compressible::rayleigh_inverse::rayleigh_mach_from_pressure_ratio(
///         1.4_f64, 2.4,
///     ).unwrap(),
///     0.0
/// );
/// ```
pub fn rayleigh_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("ratio", ratio)?;
    if ratio == T::ZERO || ratio > gamma + T::ONE {
        return Err(Error::NoValue {
            reason: "no finite Mach number gives the pressure ratio",
        });
    }
    value((((gamma + T::ONE) / ratio - T::ONE) / gamma).sqrt())
}

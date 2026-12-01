//! The Mach number of Fanno flow from the friction parameter or from a ratio to the sonic
//! state.
//!
//! Row `FANNO-FLOW-INVERSE`; spec: `spec/fanno_inverse.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn fanno_mach_from_friction_parameter<T: Float>(gamma: T, value: T, regime: Regime) -> Result<T, Error>
//! pub fn fanno_mach_from_total_pressure_ratio<T: Float>(gamma: T, ratio: T, regime: Regime) -> Result<T, Error>
//! pub fn fanno_mach_from_temperature_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! pub fn fanno_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (column `branch`: `subsonic` or `supersonic` where the function has a
//! regime).
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `value` or `ratio` finite and at
//! least 0 (`crate::error::check_non_negative`). `Error::NoValue` where no Mach number of
//! the branch gives the value: a supersonic friction parameter at or above
//! `lim = (g + 1) / (2 g) * ln((g + 1) / (g - 1)) - 1 / g`; a total pressure ratio below 1;
//! a temperature ratio of 0 or above `(g + 1) / 2`; a pressure ratio of 0.
//!
//! Method (design points C6 and C9 of `PLAN.md`), `g = gamma`, `c = (g + 1) * 1/2`:
//!
//! ```text
//! friction:  value == 0 gives 1; with f(m) = crate::fanno::fanno_friction_parameter(gamma, m),
//!            Regime::Subsonic:   crate::solve::solve_monotone(f, 0.5, 1, Grow::Down, value)
//!            Regime::Supersonic: value >= lim: NoValue; else solve_monotone(f, 1, 2, Grow::Up, value)
//! p0/p0*:    ratio == 1 gives 1; with f(m) = crate::isentropic::isentropic_area_ratio(gamma, m),
//!            Subsonic: solve_monotone(f, 0.5, 1, Grow::Down, ratio); Supersonic: (f, 1, 2, Grow::Up)
//! T/T*:      M = sqrt((c / ratio - 1) * 2 / (g - 1))
//! p/p*:      M = sqrt(2 * c / (ratio * ratio * (1 + sqrt(1 + 2 * (g - 1) * c / (ratio * ratio)))))
//! ```
//!
//! Each result goes through `crate::error::value`.

use crate::error::{Error, check_gamma, check_non_negative, value as checked_value};
use crate::fanno::fanno_friction_parameter;
use crate::float::Float;
use crate::isentropic::isentropic_area_ratio;
use crate::regime::Regime;
use crate::solve::{Grow, solve_monotone};

/// The Mach number solving `4 f L* / D = value` on the chosen branch.
///
/// The forward relation is bracketed below or above Mach one. Inputs must be
/// finite, with `gamma > 1` and `value >= 0`; zero gives Mach one on both branches.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, [`Error::NoValue`] for
/// a supersonic value at or above `(gamma + 1)/(2 gamma) ln((gamma + 1)/(gamma - 1))
/// - 1/gamma` or a nonfinite result, and [`Error::NoConvergence`] if refinement fails.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::fanno_inverse::fanno_mach_from_friction_parameter;
/// use ricemath_fluid_compressible::Regime;
/// assert_eq!(fanno_mach_from_friction_parameter(1.4_f64, 0.0, Regime::Subsonic), Ok(1.0));
/// ```
pub fn fanno_mach_from_friction_parameter<T: Float>(
    gamma: T,
    value: T,
    regime: Regime,
) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("value", value)?;
    if value == T::ZERO {
        return checked_value(T::ONE);
    }
    let f = |mach| fanno_friction_parameter(gamma, mach);
    let mach = match regime {
        Regime::Subsonic => solve_monotone(f, T::HALF, T::ONE, Grow::Down, value)?,
        Regime::Supersonic => {
            let limit = (gamma + T::ONE) / (T::TWO * gamma)
                * ((gamma + T::ONE) / (gamma - T::ONE)).ln()
                - T::ONE / gamma;
            if value >= limit {
                return Err(no_value());
            }
            solve_monotone(f, T::ONE, T::TWO, Grow::Up, value)?
        }
    };
    checked_value(mach)
}

/// The Mach number solving `p0/p0* = A/A* = ratio` on the chosen branch.
///
/// The isentropic area ratio is bracketed below or above Mach one. Inputs must
/// be finite, with `gamma > 1` and `ratio >= 0`; one gives Mach one on both branches.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, [`Error::NoValue`] for
/// `ratio < 1` or a nonfinite result, and [`Error::NoConvergence`] if refinement fails.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::fanno_inverse::fanno_mach_from_total_pressure_ratio;
/// use ricemath_fluid_compressible::Regime;
/// assert_eq!(fanno_mach_from_total_pressure_ratio(1.4_f64, 1.0, Regime::Supersonic), Ok(1.0));
/// ```
pub fn fanno_mach_from_total_pressure_ratio<T: Float>(
    gamma: T,
    ratio: T,
    regime: Regime,
) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("ratio", ratio)?;
    if ratio < T::ONE {
        return Err(no_value());
    }
    if ratio == T::ONE {
        return checked_value(T::ONE);
    }
    // An overflowing upper bracket is above every finite target. Keeping it as
    // infinity lets bisection reach the finite root instead of rejecting it.
    let f = |mach| match isentropic_area_ratio(gamma, mach) {
        Err(Error::NoValue { .. }) => Ok(T::from_f64(f64::INFINITY)),
        result => result,
    };
    let mach = match regime {
        Regime::Subsonic => solve_monotone(f, T::HALF, T::ONE, Grow::Down, ratio)?,
        Regime::Supersonic => solve_monotone(f, T::ONE, T::TWO, Grow::Up, ratio)?,
    };
    checked_value(mach)
}

/// The Mach number from `T/T* = ratio`: `sqrt((c/ratio - 1) 2/(gamma - 1))`,
/// where `c = (gamma + 1)/2`.
///
/// Inputs must be finite, with `gamma > 1` and `ratio >= 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`]
/// for `ratio == 0`, `ratio > c`, or a nonfinite result.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::fanno_inverse::fanno_mach_from_temperature_ratio;
/// assert_eq!(fanno_mach_from_temperature_ratio(3.0_f64, 1.0), Ok(1.0));
/// ```
pub fn fanno_mach_from_temperature_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("ratio", ratio)?;
    let c = (gamma + T::ONE) * T::HALF;
    // Compare against the exact upper limit without rounding gamma + 1 up.
    if ratio == T::ZERO || (ratio > T::ONE && (ratio - T::ONE) * T::TWO > gamma - T::ONE) {
        return Err(no_value());
    }
    checked_value(((c / ratio - T::ONE) * T::TWO / (gamma - T::ONE)).sqrt())
}

/// The Mach number from `p/p* = ratio`:
/// `sqrt(2 c / (ratio^2 (1 + sqrt(1 + 2 (gamma - 1) c / ratio^2))))`,
/// where `c = (gamma + 1)/2`. This rationalized form avoids `ratio^4`.
///
/// Inputs must be finite, with `gamma > 1` and `ratio >= 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`]
/// for `ratio == 0` or a nonfinite result.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::fanno_inverse::fanno_mach_from_pressure_ratio;
/// assert_eq!(fanno_mach_from_pressure_ratio(3.0_f64, 1.0), Ok(1.0));
/// ```
pub fn fanno_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("ratio", ratio)?;
    if ratio == T::ZERO {
        return Err(no_value());
    }
    let c = (gamma + T::ONE) * T::HALF;
    let squared = ratio * ratio;
    checked_value(
        (T::TWO * c
            / (squared * (T::ONE + (T::ONE + T::TWO * (gamma - T::ONE) * c / squared).sqrt())))
        .sqrt(),
    )
}

fn no_value() -> Error {
    Error::NoValue {
        reason: "no finite Mach number of the branch gives the value",
    }
}

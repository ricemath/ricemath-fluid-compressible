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

/// Use this to find the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.
///
/// The Mach number solving `4 f L* / D = value` on the chosen branch.
///
/// The forward relation is bracketed below or above Mach one. Inputs must be
/// finite, with `gamma > 1` and `value >= 0`; zero gives Mach one on both branches.
///
/// # Usage
///
/// Use to get the Mach number from the Fanno friction parameter `4 f L* / D`.
/// With a known state ratio, use a `fanno_mach_from_*_ratio` function.
/// Inputs (no unit): `gamma` finite and > 1; `value` finite and >= 0; supersonic values have an upper limit (see Errors).
/// `f32` and `f64` work; prefer `f64` when you need more than `f32` precision.
/// Mistakes: using a Darcy factor as `f` (the Darcy factor is `4 f`); the wrong branch.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"value"`: `value` is not finite or is negative.
/// - [`Error::NoValue`]: supersonic `value` at or above `(gamma + 1)/(2 gamma) ln((gamma + 1)/(gamma - 1)) - 1/gamma`, or the result is not finite.
/// - [`Error::NoConvergence`]: the solver reaches its step limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::Regime;
/// use ricemath_fluid_compressible::fanno_friction_parameter;
/// use ricemath_fluid_compressible::fanno_mach_from_friction_parameter;
/// // Round trip for air at Mach 2.
/// let value = fanno_friction_parameter(1.4_f64, 2.0).unwrap();
/// let r = fanno_mach_from_friction_parameter(1.4_f64, value, Regime::Supersonic).unwrap();
/// assert!((r - 2.0).abs() < 1e-12);
/// assert_eq!(fanno_mach_from_friction_parameter(1.4_f64, 0.0, Regime::Subsonic), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`fanno_friction_parameter`]: the forward function.
/// - [`fanno_mach_from_total_pressure_ratio`]: the Mach number from `p0/p0*`.
///
/// # How it fits
///
/// Use [`fanno_friction_parameter`](crate::fanno::fanno_friction_parameter) for the forward calculation.
///
/// The result is the Mach number that gives the supplied Fanno friction parameter. The solver narrows an interval on the chosen side of Mach 1. The [Illinois false-position method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. Zero gives Mach 1, and the supersonic branch excludes its finite upper limit.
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

/// Use this to find the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.
///
/// The Mach number solving `p0/p0* = A/A* = ratio` on the chosen branch.
///
/// The isentropic area ratio is bracketed below or above Mach one. Inputs must
/// be finite, with `gamma > 1` and `ratio >= 0`; one gives Mach one on both branches.
///
/// # Usage
///
/// Use to get the Mach number from the Fanno total pressure ratio `p0/p0*`.
/// With a static pressure ratio, use [`fanno_mach_from_pressure_ratio`].
/// Inputs (no unit): `gamma` finite and > 1; `ratio` finite and >= 1 for a value.
/// `f32` and `f64` work; prefer `f64` when you need more than `f32` precision.
/// Mistakes: passing `p0*/p0` (inverted, below 1); choosing the wrong branch.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"ratio"`: `ratio` is not finite or is negative.
/// - [`Error::NoValue`]: `ratio` is below 1, or the result is not finite.
/// - [`Error::NoConvergence`]: the solver reaches its step limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::Regime;
/// use ricemath_fluid_compressible::fanno_mach_from_total_pressure_ratio;
/// let r = fanno_mach_from_total_pressure_ratio(1.4_f64, 1.6875, Regime::Supersonic).unwrap();
/// assert!((r - 2.0).abs() < 1e-13);
/// assert_eq!(fanno_mach_from_total_pressure_ratio(1.4_f64, 1.0, Regime::Subsonic), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`fanno_total_pressure_ratio`](crate::fanno_total_pressure_ratio): the forward function.
/// - [`isentropic_mach_from_area_ratio`](crate::isentropic_mach_from_area_ratio): the same equation, read as `A/A*`.
/// - [`fanno_mach_from_pressure_ratio`]: from the static ratio `p/p*`.
///
/// # How it fits
///
/// Use [`fanno_total_pressure_ratio`](crate::fanno::fanno_total_pressure_ratio) for the forward calculation.
///
/// The result is the Mach number that gives the supplied Fanno total pressure ratio. The solver uses the same area-ratio formula as the isentropic inverse. The [Illinois false-position method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. A ratio of one gives Mach 1 on both branches, and smaller ratios have no solution.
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

/// Use this to find the Mach number when you know the temperature compared with its value at Mach 1.
///
/// The Mach number from `T/T* = ratio`: `sqrt((c/ratio - 1) 2/(gamma - 1))`,
/// where `c = (gamma + 1)/2`.
///
/// Inputs must be finite, with `gamma > 1` and `ratio >= 0`.
///
/// # Usage
///
/// Use to get the Mach number from the Fanno temperature ratio `T/T*`.
/// With a pressure ratio, use [`fanno_mach_from_pressure_ratio`].
/// Inputs (no unit): `gamma` finite and > 1; `ratio` > 0 and at most `(gamma + 1)/2` for a value.
/// `f32` and `f64` work; prefer `f64` when you need more than `f32` precision.
/// Mistake: pass `T/T*`, not a temperature in K or the ratio `T0/T`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"ratio"`: `ratio` is not finite or is negative.
/// - [`Error::NoValue`]: `ratio` is 0 or above `(gamma + 1)/2`, or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::fanno_mach_from_temperature_ratio;
/// let r = fanno_mach_from_temperature_ratio(1.4_f64, 2.0 / 3.0).unwrap();
/// assert!((r - 2.0).abs() < 1e-13);
/// assert_eq!(fanno_mach_from_temperature_ratio(3.0_f64, 1.0), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`fanno_temperature_ratio`](crate::fanno_temperature_ratio): the forward function.
/// - [`fanno_mach_from_pressure_ratio`]: from `p/p*`.
/// - [`isentropic_mach_from_temperature_ratio`](crate::isentropic_mach_from_temperature_ratio): from `T0/T` of isentropic flow.
///
/// # How it fits
///
/// Use [`fanno_temperature_ratio`](crate::fanno::fanno_temperature_ratio) for the forward calculation.
///
/// The result is the Mach number that gives the supplied Fanno temperature ratio. The calculation reverses the temperature formula with a square root. The [Fanno-flow relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. The ratio must be positive and less than half of gamma plus one.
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

/// Use this to find the Mach number when you know the pressure compared with its value at Mach 1.
///
/// The Mach number from `p/p* = ratio`:
/// `sqrt(2 c / (ratio^2 (1 + sqrt(1 + 2 (gamma - 1) c / ratio^2))))`,
/// where `c = (gamma + 1)/2`. This rationalized form avoids `ratio^4`.
///
/// Inputs must be finite, with `gamma > 1` and `ratio >= 0`.
///
/// # Usage
///
/// Use to get the Mach number from the Fanno static pressure ratio `p/p*`.
/// With a total pressure ratio, use [`fanno_mach_from_total_pressure_ratio`].
/// Inputs (no unit): `gamma` finite and > 1; `ratio` finite and > 0 for a value.
/// `f32` and `f64` work; prefer `f64` when you need more than `f32` precision.
/// Mistake: pass `p/p*`, not a pressure in Pa or a total pressure ratio.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"ratio"`: `ratio` is not finite or is negative.
/// - [`Error::NoValue`]: `ratio` is 0, or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::fanno_mach_from_pressure_ratio;
/// let r = fanno_mach_from_pressure_ratio(1.4_f64, (2.0_f64 / 3.0).sqrt() / 2.0).unwrap();
/// assert!((r - 2.0).abs() < 1e-13);
/// assert_eq!(fanno_mach_from_pressure_ratio(3.0_f64, 1.0), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`fanno_pressure_ratio`](crate::fanno_pressure_ratio): the forward function.
/// - [`fanno_mach_from_total_pressure_ratio`]: from `p0/p0*`, with a branch choice.
/// - [`fanno_mach_from_temperature_ratio`]: from `T/T*`.
///
/// # How it fits
///
/// Use [`fanno_pressure_ratio`](crate::fanno::fanno_pressure_ratio) for the forward calculation.
///
/// The result is the Mach number that gives the supplied Fanno pressure ratio. The calculation rearranges the pressure formula and uses a square root without subtracting nearly equal terms. The [Fanno-flow relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. The ratio must be positive, and a ratio of one gives Mach 1.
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

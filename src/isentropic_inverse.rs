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
use crate::uncertain::{Propagated, UncertainError, finish, ratio_inverse_forms};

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

/// Use this to find the Mach number when you know the ratio of tank temperature to local
/// temperature. You need it when you measure two temperatures and want the speed.
///
/// The Mach number of isentropic flow from the stagnation temperature ratio `T0/T`.
///
/// `M = sqrt((ratio - 1) * 2 / (gamma - 1))`.
///
/// `gamma` is the ratio of specific heats (finite, greater than 1) and `ratio` is `T0/T`
/// (finite and at least 0). A ratio below 1 is not a stagnation temperature ratio. `gamma`
/// is checked first.
///
/// # Usage
///
/// Use to get the Mach number from `T0/T`.
/// From a pressure ratio, use [`isentropic_mach_from_pressure_ratio`].
/// Inputs (no unit): `gamma` finite and > 1; `ratio` finite and >= 1 for a value.
/// `f32` and `f64` work; prefer `f64` when you need more than `f32` precision.
/// Mistake: passing `T/T0` (below 1) in place of `T0/T`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"ratio"`: `ratio` is not finite or is negative.
/// - [`Error::NoValue`]: `ratio` is below 1, or no Mach number gives it, or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::isentropic_mach_from_temperature_ratio;
/// let r = isentropic_mach_from_temperature_ratio(1.4_f64, 1.8).unwrap();
/// assert!((r - 2.0).abs() < 1e-13);
/// assert_eq!(isentropic_mach_from_temperature_ratio(1.4_f64, 1.0), Ok(0.0));
/// ```
///
/// # See also
///
/// - [`isentropic_temperature_ratio`](crate::isentropic_temperature_ratio): the forward function.
/// - [`isentropic_mach_from_pressure_ratio`]: from `p0/p`.
/// - [`isentropic_mach_from_density_ratio`]: from `rho0/rho`.
///
/// # How it fits
///
/// Use [`crate::isentropic::isentropic_temperature_ratio`] for the forward calculation or to check
/// the recovered Mach number.
///
/// The result is the speed divided by the local speed of sound. The calculation removes the unit
/// offset from the temperature ratio and takes a square root. The [isentropic-flow
/// relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. A ratio of one
/// gives Mach 0, and a ratio below one has no solution.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/isentropic_inverse.md#isentropic_mach_from_temperature_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (43), p. 616 (PDF p. 5), solved for M; read: the author of the register read it.
pub fn isentropic_mach_from_temperature_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    checked_ratio(gamma, ratio)?;
    let q = (ratio - T::ONE) * T::TWO / (gamma - T::ONE);
    value(q.sqrt())
}

/// Use this to find the Mach number when you know the ratio of tank pressure to local pressure. You
/// need it when you measure two pressures and want the speed.
///
/// The Mach number of isentropic flow from the stagnation pressure ratio `p0/p`.
///
/// `M = sqrt(2 / (gamma - 1) * exp_m1((gamma - 1) / gamma * ln(ratio)))`.
///
/// The `exp_m1` form stays accurate when `gamma` is near 1 (the power
/// `ratio^((gamma - 1) / gamma) - 1` cancels). Inputs as
/// [`isentropic_mach_from_temperature_ratio`].
///
/// # Usage
///
/// Use to get the Mach number from `p0/p`.
/// For a pitot probe behind a shock, see [`normal_shock_pitot_ratio`](crate::normal_shock_pitot_ratio).
/// Inputs (no unit): `gamma` finite and > 1; `ratio` finite and >= 1 for a value.
/// `f32` and `f64` work; prefer `f64` when you need more than `f32` precision.
/// Mistake: passing `p/p0` (below 1), or a ratio of gauge pressures.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"ratio"`: `ratio` is not finite or is negative.
/// - [`Error::NoValue`]: `ratio` is below 1, or no Mach number gives it, or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::isentropic_mach_from_pressure_ratio;
/// let r = isentropic_mach_from_pressure_ratio(1.4_f64, 1.8_f64.powf(3.5)).unwrap();
/// assert!((r - 2.0).abs() < 1e-13);
/// assert_eq!(isentropic_mach_from_pressure_ratio(1.4_f64, 1.0), Ok(0.0));
/// ```
///
/// # See also
///
/// - [`isentropic_pressure_ratio`](crate::isentropic_pressure_ratio): the forward function.
/// - [`isentropic_mach_from_temperature_ratio`]: from `T0/T`.
/// - [`isentropic_mach_from_density_ratio`]: from `rho0/rho`.
///
/// # How it fits
///
/// Use [`crate::isentropic::isentropic_pressure_ratio`] to calculate the ratio from a known Mach number.
///
/// The result is the Mach number that produces the given pressure ratio. The calculation undoes the
/// power law with a logarithm and an exponential. The [isentropic-flow
/// relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. It evaluates
/// the exponential minus one directly to keep small differences when gamma is near one.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/isentropic_inverse.md#isentropic_mach_from_pressure_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (44), p. 616 (PDF p. 5), solved for M; read: the author of the register read it.
pub fn isentropic_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    checked_ratio(gamma, ratio)?;
    let exponent = (gamma - T::ONE) / gamma * ratio.ln();
    let q = T::TWO / (gamma - T::ONE) * exponent.exp_m1();
    value(q.sqrt())
}

/// Use this to find the Mach number when you know the ratio of tank density to local density.
///
/// The Mach number of isentropic flow from the stagnation density ratio `rho0/rho`.
///
/// `M = sqrt(2 / (gamma - 1) * exp_m1((gamma - 1) * ln(ratio)))`.
///
/// The `exp_m1` form stays accurate when `gamma` is near 1 (the power
/// `ratio^(gamma - 1) - 1` cancels). Inputs as [`isentropic_mach_from_temperature_ratio`].
///
/// # Usage
///
/// Use to get the Mach number from `rho0/rho`.
/// From a pressure ratio, use [`isentropic_mach_from_pressure_ratio`].
/// Inputs (no unit): `gamma` finite and > 1; `ratio` finite and >= 1 for a value.
/// `f32` and `f64` work; prefer `f64` when you need more than `f32` precision.
/// Mistake: passing `rho/rho0` (below 1) in place of `rho0/rho`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"ratio"`: `ratio` is not finite or is negative.
/// - [`Error::NoValue`]: `ratio` is below 1, or no Mach number gives it, or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::isentropic_mach_from_density_ratio;
/// let r = isentropic_mach_from_density_ratio(1.4_f64, 1.8_f64.powf(2.5)).unwrap();
/// assert!((r - 2.0).abs() < 1e-13);
/// assert_eq!(isentropic_mach_from_density_ratio(1.4_f64, 1.0), Ok(0.0));
/// ```
///
/// # See also
///
/// - [`isentropic_density_ratio`](crate::isentropic_density_ratio): the forward function.
/// - [`isentropic_mach_from_pressure_ratio`]: from `p0/p`.
/// - [`isentropic_mach_from_temperature_ratio`]: from `T0/T`.
///
/// # How it fits
///
/// Use [`crate::isentropic::isentropic_density_ratio`] to calculate the ratio from a known Mach number.
///
/// The result is the Mach number that produces the given density ratio. The calculation undoes the
/// power law with a logarithm and an exponential. The [isentropic-flow
/// relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. It evaluates
/// the exponential minus one directly to keep small differences when gamma is near one.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/isentropic_inverse.md#isentropic_mach_from_density_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (45), p. 616 (PDF p. 5), solved for M; read: the author of the register read it.
pub fn isentropic_mach_from_density_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    checked_ratio(gamma, ratio)?;
    let exponent = (gamma - T::ONE) * ratio.ln();
    let q = T::TWO / (gamma - T::ONE) * exponent.exp_m1();
    value(q.sqrt())
}

/// Use this to find the Mach number at a place in a nozzle when you know its area compared with the
/// throat. One area ratio fits two Mach numbers, so you choose one.
///
/// The Mach number of isentropic flow from the area ratio `A/A*`, on the branch `regime`.
///
/// `A/A* = 1` gives Mach 1 for both [`Regime::Subsonic`] and [`Regime::Supersonic`]. Otherwise
/// the root of [`isentropic_area_ratio`] is taken with the private bracketing solver:
/// subsonic grows down from the bracket `0.5 .. 1`, supersonic grows up from `1 .. 2`.
///
/// `gamma` is checked first, then `ratio` (finite and at least 0). A ratio below 1 is not an
/// area ratio (`A/A*` is at least 1). The caller chooses the branch.
///
/// # Usage
///
/// Use to get the Mach number from the area ratio `A/A*`.
/// With `p0/p` known, use [`isentropic_mach_from_pressure_ratio`]: it needs no branch.
/// Inputs (no unit): `gamma` finite and > 1; `ratio` finite and >= 1 for a value.
/// `f32` and `f64` work; prefer `f64` when you need more than `f32` precision.
/// Mistakes: passing `A*/A` (below 1); choosing the wrong [`Regime`] branch.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"ratio"`: `ratio` is not finite or is negative.
/// - [`Error::NoValue`]: `ratio` is below 1, or no Mach number of the branch gives it, or the result is not finite.
/// - [`Error::NoConvergence`]: the solver reaches its step limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::Regime;
/// use ricemath_fluid_compressible::isentropic_mach_from_area_ratio;
/// let r = isentropic_mach_from_area_ratio(1.4_f64, 1.6875, Regime::Supersonic).unwrap();
/// assert!((r - 2.0).abs() < 1e-13);
/// assert_eq!(isentropic_mach_from_area_ratio(1.4_f64, 1.0, Regime::Subsonic), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`isentropic_area_ratio`]: the forward function.
/// - [`isentropic_mach_from_pressure_ratio`]: from `p0/p`, with one answer.
/// - [`fanno_mach_from_total_pressure_ratio`](crate::fanno_mach_from_total_pressure_ratio): the same equation for Fanno `p0/p0*`.
///
/// # How it fits
///
/// Use [`crate::isentropic::isentropic_area_ratio`] to compute an area ratio before choosing a
/// branch for this inverse call.
///
/// The result is the Mach number on the chosen side of Mach 1. The solver keeps two Mach numbers
/// whose area ratios surround the target, then narrows that interval. The [Illinois false-position
/// method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. The branches meet at a
/// ratio of one, where small ratio errors can cause larger Mach errors.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/isentropic_inverse.md#isentropic_mach_from_area_ratio`.
/// - formula: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (80), p. 618 (PDF p. 7), inverted for M by the solver; read: the author of the register read it.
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

fn temperature_inverse_propagate<T: Float>(
    _kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let mach = isentropic_mach_from_temperature_ratio(values[0], values[1])?;
    let (g, m) = (values[0].to_f64(), mach.to_f64());
    // M = sqrt(q), q = (r - 1) 2 / (g - 1)
    let grad = [-m / (2.0 * (g - 1.0)), 1.0 / (m * (g - 1.0))];
    finish(
        mach,
        grad,
        values,
        std_devs,
        correlation,
        ["gamma", "ratio"],
        [Some((1.0, true)), Some((1.0, false))],
    )
}

ratio_inverse_forms!(
    0,
    isentropic_mach_from_temperature_ratio_u,
    isentropic_mach_from_temperature_ratio_propagate,
    isentropic_mach_from_temperature_ratio,
    "the Mach number of the temperature ratio T0/T",
    temperature_inverse_propagate,
    "1.8"
);

fn pressure_inverse_propagate<T: Float>(
    _kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let mach = isentropic_mach_from_pressure_ratio(values[0], values[1])?;
    let (g, r, m) = (values[0].to_f64(), values[1].to_f64(), mach.to_f64());
    // M^2 = q = 2 / (g - 1) (E - 1), E = r^((g - 1) / g), so dE/dr = E / (g r) and dE/dg = E L / g^2 with L = ln r
    let lr = values[1].ln();
    let big_e = ((values[0] - T::ONE) / values[0] * lr).exp();
    let (e, l) = (big_e.to_f64(), lr.to_f64());
    let grad_r = e / (g * r * m);
    let dq_dg = -2.0 / ((g - 1.0) * (g - 1.0)) * (e - 1.0) + 2.0 / (g - 1.0) * e * l / (g * g);
    let grad = [dq_dg / (2.0 * m), grad_r];
    finish(
        mach,
        grad,
        values,
        std_devs,
        correlation,
        ["gamma", "ratio"],
        [Some((1.0, true)), Some((1.0, false))],
    )
}

ratio_inverse_forms!(
    0,
    isentropic_mach_from_pressure_ratio_u,
    isentropic_mach_from_pressure_ratio_propagate,
    isentropic_mach_from_pressure_ratio,
    "the Mach number of the pressure ratio p0/p",
    pressure_inverse_propagate,
    "1.8"
);

#[rustfmt::skip]
#[path = "generated/isentropic_inverse.rs"]
mod forms;
pub use forms::*;

//! Prandtl-Meyer flow: the Prandtl-Meyer function, its inverse, the expansion fan and the
//! Mach angle.
//!
//! Implemented with the stable forms below and tested in `tests/prandtl_meyer.rs`.
//!
//! Public functions (the spec file holds the formula, the
//! input rules, the citations and the routes). Angles are in radians:
//!
//! ```text
//! pub fn prandtl_meyer_angle<T: Float>(gamma: T, mach: T) -> Result<T, Error>        // nu(M)
//! pub fn prandtl_meyer_max_angle<T: Float>(gamma: T) -> Result<T, Error>             // nu at M -> infinity
//! pub fn prandtl_meyer_mach<T: Float>(gamma: T, nu: T) -> Result<T, Error>           // M from nu
//! pub fn expansion_fan_mach<T: Float>(gamma: T, mach: T, turn: T) -> Result<T, Error> // M after a turn
//! pub fn mach_angle<T: Float>(mach: T) -> Result<T, Error>                           // asin(1 / M)
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (`mach_angle` has no `gamma`: the column is `-`; `prandtl_meyer_max_angle`
//! has only `gamma`).
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), `mach` finite and at least 1
//! (`crate::error::check_at_least_one`), `nu` and `turn` finite and at least 0
//! (`crate::error::check_non_negative`). `prandtl_meyer_mach` gives `Error::NoValue` for
//! `nu >= prandtl_meyer_max_angle(gamma)`; `expansion_fan_mach` the same for
//! `prandtl_meyer_angle(gamma, mach) + turn`.
//!
//! Method (design points C6 and C7 of `PLAN.md`; keep the operation order: the tolerance
//! factors of the fixture rows were measured for it, `tools/oracle/mirror.py`). With
//! `k = (gamma + 1) / (gamma - 1)` and `x = sqrt((M - 1) * (M + 1))`:
//!
//! ```text
//! nu(M), x <= 1/2: the series  sum over n >= 0 of (-1)^n (1 - k^-(n+1)) x^(2n+3) / (2n+3),
//!                  k^-(n+1) by repeated multiplication with 1 / k, x^(2n+3) by repeated
//!                  multiplication with x * x, until |term| <= EPSILON * |sum| (at most 80 terms)
//! nu(M), x > 1/2:  sqrt(k) * atan(x / sqrt(k)) - atan(x)
//! nu_max           = T::FRAC_PI_2 * (sqrt(k) - 1)
//! M from nu:       nu == 0 gives 1; else crate::solve::solve_monotone(nu(.), 1, 2, Grow::Up, nu)
//! expansion:       prandtl_meyer_mach(gamma, nu(M) + turn)
//! mach_angle:      atan2(1, sqrt((M - 1) * (M + 1))) for M <= 2, asin(1 / M) above
//! ```
//!
//! The series is the integral of `t^2 (1 - 1/k) / ((1 + t^2 / k) (1 + t^2))` from 0 to `x`
//! expanded in `t^2`. Near Mach 1 the two `atan` terms cancel: the direct form fails the
//! fixture rows of `M = 1 + 2^-20`. Each result goes through `crate::error::value`.

use crate::error::{Error, check_at_least_one, check_gamma, check_non_negative, value};
use crate::float::Float;
use crate::solve::{Grow, solve_monotone};

/// Use this to find how far a flow has turned from Mach 1 to reach a given Mach number in an
/// expansion. You need it to compute the speed after a corner.
///
/// Returns the Prandtl-Meyer angle in radians:
/// `sqrt(k) atan(x / sqrt(k)) - atan(x)`, with `k = (gamma + 1) / (gamma - 1)`
/// and `x = sqrt((mach - 1) * (mach + 1))`. A series avoids cancellation near Mach 1.
/// Inputs must be finite, with `gamma > 1` and `mach >= 1`.
///
/// # Usage
///
/// Use for `nu(M)`. To go from an angle to `M`, use [`prandtl_meyer_mach`].
/// `gamma`: no unit, finite, greater than 1. `mach`: no unit, finite, at least 1.
/// The result is in radians, not degrees. Subsonic `mach` is an error, not 0.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` (checked in that order) outside those ranges;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{prandtl_meyer_angle, prandtl_meyer_mach};
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let nu = prandtl_meyer_angle(1.4_f64, 2.0)?;
///     assert!((prandtl_meyer_mach(1.4, nu)? - 2.0).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`prandtl_meyer_mach`]: the inverse, `M` from `nu`.
/// - [`prandtl_meyer_max_angle`]: the limit of `nu` at infinite Mach number.
/// - [`expansion_fan_mach`]: the Mach number after a turn.
///
/// # How it fits
///
/// Use [`prandtl_meyer_mach`] to recover the Mach number from this angle.
///
/// The result measures how far a supersonic flow has expanded from Mach 1. The formula adds the
/// small turns needed to accelerate the gas without a shock. The [Prandtl-Meyer
/// relation](https://en.wikipedia.org/wiki/Prandtl%E2%80%93Meyer_function) supplies the method. A
/// series of powers avoids subtracting nearly equal terms near Mach 1.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/prandtl_meyer.md#prandtl_meyer_angle`.
pub fn prandtl_meyer_angle<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let k = (gamma + T::ONE) / (gamma - T::ONE);
    let x = ((mach - T::ONE) * (mach + T::ONE)).sqrt();
    let nu = if x <= T::HALF {
        let inv_k = T::ONE / k;
        let mut k_power = inv_k;
        let x_squared = x * x;
        let mut x_power = x_squared * x;
        let mut sum = T::ZERO;
        for n in 0..80 {
            let term = (T::ONE - k_power) * x_power / T::from_f64(f64::from(2 * n + 3));
            sum = sum + term;
            if term.abs() <= T::EPSILON * sum.abs() {
                break;
            }
            k_power = k_power * inv_k;
            x_power = -x_power * x_squared;
        }
        sum
    } else {
        let root_k = k.sqrt();
        root_k * (x / root_k).atan() - x.atan()
    };
    value(nu)
}

/// Use this to find the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.
///
/// Returns the limiting Prandtl-Meyer angle as Mach tends to infinity, in radians:
/// `pi / 2 * (sqrt((gamma + 1) / (gamma - 1)) - 1)`.
/// `gamma` must be finite and greater than 1.
///
/// # Usage
///
/// Use to check that an angle is attainable before [`prandtl_meyer_mach`].
/// `gamma`: no unit, finite, greater than 1. The result is in radians, not degrees.
/// It is a limit: no finite Mach number gives it, and the inverse rejects it.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` if `gamma` is not finite and greater than 1;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{prandtl_meyer_angle, prandtl_meyer_max_angle};
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let max = prandtl_meyer_max_angle(1.4_f64)?;
///     assert!(prandtl_meyer_angle(1.4, 10.0)? < max);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`prandtl_meyer_angle`]: `nu` at a finite Mach number.
/// - [`prandtl_meyer_mach`]: the Mach number of an angle below this limit.
///
/// # How it fits
///
/// Compare an angle with this limit before calling [`prandtl_meyer_mach`].
///
/// The result is the limiting expansion angle as the Mach number grows without bound. The formula
/// evaluates the infinite-speed limit of the expansion relation. The [Prandtl-Meyer
/// relation](https://en.wikipedia.org/wiki/Prandtl%E2%80%93Meyer_function) supplies the method.
/// Only gamma is needed, and the inverse relation excludes this limiting angle.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/prandtl_meyer.md#prandtl_meyer_max_angle`.
pub fn prandtl_meyer_max_angle<T: Float>(gamma: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    let k = (gamma + T::ONE) / (gamma - T::ONE);
    value(T::FRAC_PI_2 * (k.sqrt() - T::ONE))
}

/// Use this to find the Mach number that goes with a given Prandtl-Meyer angle.
///
/// Returns the Mach number whose Prandtl-Meyer angle is `nu` radians, by solving
/// `prandtl_meyer_angle(gamma, mach) = nu` on `mach >= 1`.
/// Inputs must be finite, with `gamma > 1` and `nu >= 0`.
///
/// # Usage
///
/// Use when you know `nu`. For a Mach number and a turn, use [`expansion_fan_mach`].
/// `gamma`: no unit, finite, greater than 1. `nu`: radians, finite, at least 0,
/// below [`prandtl_meyer_max_angle`]. Do not pass degrees: convert with `to_radians`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"nu"` (checked in that order) outside its domain;
/// [`Error::NoValue`] if `nu` is at or above the limiting angle, or there is no finite root;
/// [`Error::NoConvergence`] if the solver reaches its iteration limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{prandtl_meyer_angle, prandtl_meyer_mach};
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let nu = 20.0_f64.to_radians();
///     let mach = prandtl_meyer_mach(1.4, nu)?;
///     assert!((prandtl_meyer_angle(1.4, mach)? - nu).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`prandtl_meyer_angle`]: the forward function, `nu` from `M`.
/// - [`expansion_fan_mach`]: adds a turn to the angle of an upstream Mach number.
/// - [`prandtl_meyer_max_angle`]: the upper limit of `nu`.
///
/// # How it fits
///
/// Use [`prandtl_meyer_max_angle`] to find the excluded upper bound for the input angle.
///
/// The result is the Mach number whose expansion angle matches the input. The solver narrows a Mach
/// interval whose expansion angles surround the target. The [Illinois false-position
/// method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. Zero gives Mach 1, and
/// the angle must stay below the infinite-speed limit.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/prandtl_meyer.md#prandtl_meyer_mach`.
pub fn prandtl_meyer_mach<T: Float>(gamma: T, nu: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("nu", nu)?;
    if nu >= prandtl_meyer_max_angle(gamma)? {
        return Err(Error::NoValue {
            reason: "the angle is at or above the Prandtl-Meyer maximum",
        });
    }
    if nu == T::ZERO {
        return value(T::ONE);
    }
    value(solve_monotone(
        |mach| prandtl_meyer_angle(gamma, mach),
        T::ONE,
        T::TWO,
        Grow::Up,
        nu,
    )?)
}

/// Use this to find the Mach number after a flow turns around a convex corner. You need it to find
/// the speed after the corner.
///
/// Returns the Mach number after an expansion of `turn` radians, solving
/// `nu(mach_after) = nu(mach) + turn`.
/// Inputs must be finite, with `gamma > 1`, `mach >= 1` and `turn >= 0`.
///
/// # Usage
///
/// Use for the flow after an expansion (convex) turn. For compression by a shock, use
/// [`oblique_shock_downstream_mach`](crate::oblique_shock_downstream_mach).
/// `gamma`: finite, greater than 1. `mach`: upstream, finite, at least 1.
/// `turn`: radians (not degrees), finite, at least 0. A negative turn is an error.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"`, `"mach"` or `"turn"` (checked in that order) outside its domain;
/// [`Error::NoValue`] if `nu(mach) + turn` reaches the limiting angle, or there is no finite root;
/// [`Error::NoConvergence`] if the solver reaches its iteration limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{expansion_fan_mach, prandtl_meyer_angle};
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let turn = 10.0_f64.to_radians();
///     let after = expansion_fan_mach(1.4, 2.0, turn)?;
///     let gain = prandtl_meyer_angle(1.4, after)? - prandtl_meyer_angle(1.4, 2.0)?;
///     assert!((gain - turn).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`prandtl_meyer_mach`]: the Mach number from the total angle `nu`.
/// - [`prandtl_meyer_angle`]: `nu` of the upstream or downstream flow.
/// - [`mach_angle`]: the angle of a Mach wave to the local flow.
///
/// # How it fits
///
/// Use [`prandtl_meyer_angle`] to inspect the incoming expansion angle before adding a turn.
///
/// The result is the Mach number after the flow turns around a convex corner. The calculation adds
/// the turn to the incoming expansion angle, then solves for the new Mach number. The
/// [Prandtl-Meyer relation](https://en.wikipedia.org/wiki/Prandtl%E2%80%93Meyer_function) supplies
/// the method. The combined angle must remain below the infinite-speed limit.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/prandtl_meyer.md#expansion_fan_mach`.
pub fn expansion_fan_mach<T: Float>(gamma: T, mach: T, turn: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    check_non_negative("turn", turn)?;
    value(prandtl_meyer_mach(
        gamma,
        prandtl_meyer_angle(gamma, mach)? + turn,
    )?)
}

/// Use this to find the angle of the faint wave that a supersonic flow makes. You need it to see
/// how far a disturbance reaches.
///
/// Returns the Mach angle `asin(1 / mach)` in radians, using
/// `atan2(1, sqrt((mach - 1) * (mach + 1)))` for `mach <= 2`.
/// `mach` must be finite and at least 1.
///
/// # Usage
///
/// Use for the angle of a Mach wave to the local flow. For a shock of finite strength, use
/// [`oblique_shock_wave_angle`](crate::oblique_shock_wave_angle).
/// `mach`: no unit, finite, at least 1. This function takes no `gamma`.
/// The result is in radians, not degrees. Subsonic flow has no Mach wave: it is an error.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"mach"` if `mach` is not finite and at least 1;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::mach_angle;
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let mu = mach_angle(2.0_f64)?;
///     assert!((mu - core::f64::consts::FRAC_PI_6).abs() < 1e-15);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`prandtl_meyer_angle`]: the turning angle from Mach 1, not a wave angle.
/// - [`oblique_shock_wave_angle`](crate::oblique_shock_wave_angle): the wave angle of a shock.
///
/// # How it fits
///
/// This is the lower wave-angle limit used by [`crate::oblique_wave::oblique_shock_wave_angle`] on the weak branch.
///
/// The result is the angle of a very weak disturbance relative to the supersonic flow. The
/// calculation finds the angle whose sine is the reciprocal of the Mach number. The [Mach-wave
/// geometry](https://en.wikipedia.org/wiki/Mach_wave) supplies the method. Mach must be at least
/// one, and a form based on both angle coordinates retains accuracy near Mach 1.
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/prandtl_meyer.md#mach_angle`.
pub fn mach_angle<T: Float>(mach: T) -> Result<T, Error> {
    check_at_least_one("mach", mach)?;
    value(if mach <= T::TWO {
        T::ONE.atan2(((mach - T::ONE) * (mach + T::ONE)).sqrt())
    } else {
        (T::ONE / mach).asin()
    })
}

#[rustfmt::skip]
#[path = "generated/prandtl_meyer.rs"]
mod forms;
pub use forms::*;

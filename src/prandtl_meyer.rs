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

/// Returns the Prandtl-Meyer angle in radians:
/// `sqrt(k) atan(x / sqrt(k)) - atan(x)`, with `k = (gamma + 1) / (gamma - 1)`
/// and `x = sqrt((mach - 1) * (mach + 1))`. A series avoids cancellation near Mach 1.
/// Inputs must be finite, with `gamma > 1` and `mach >= 1`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, checked in argument order,
/// or [`Error::NoValue`] if the result is not finite.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::prandtl_meyer::prandtl_meyer_angle;
/// assert_eq!(prandtl_meyer_angle(1.4_f64, 1.0), Ok(0.0));
/// ```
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

/// Returns the limiting Prandtl-Meyer angle as Mach tends to infinity, in radians:
/// `pi / 2 * (sqrt((gamma + 1) / (gamma - 1)) - 1)`.
/// `gamma` must be finite and greater than 1.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `gamma`, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::prandtl_meyer::prandtl_meyer_max_angle;
/// let nu = prandtl_meyer_max_angle(1.4_f64).unwrap();
/// assert!((nu - 2.276853163690696).abs() < 1e-14);
/// ```
pub fn prandtl_meyer_max_angle<T: Float>(gamma: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    let k = (gamma + T::ONE) / (gamma - T::ONE);
    value(T::FRAC_PI_2 * (k.sqrt() - T::ONE))
}

/// Returns the Mach number whose Prandtl-Meyer angle is `nu` radians, by solving
/// `prandtl_meyer_angle(gamma, mach) = nu` on `mach >= 1`.
/// Inputs must be finite, with `gamma > 1` and `nu >= 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs in argument order,
/// [`Error::NoValue`] for `nu` at or above the limiting angle or no finite root,
/// and [`Error::NoConvergence`] if the solver reaches its iteration limit.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::prandtl_meyer::prandtl_meyer_mach;
/// assert_eq!(prandtl_meyer_mach(1.4_f64, 0.0), Ok(1.0));
/// ```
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

/// Returns the Mach number after an expansion of `turn` radians, solving
/// `nu(mach_after) = nu(mach) + turn`.
/// Inputs must be finite, with `gamma > 1`, `mach >= 1` and `turn >= 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs in argument order,
/// [`Error::NoValue`] when the total angle reaches the maximum or has no finite root,
/// and [`Error::NoConvergence`] if the inverse solver reaches its iteration limit.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::prandtl_meyer::expansion_fan_mach;
/// assert_eq!(expansion_fan_mach(1.4_f64, 1.0, 0.0), Ok(1.0));
/// ```
pub fn expansion_fan_mach<T: Float>(gamma: T, mach: T, turn: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    check_non_negative("turn", turn)?;
    value(prandtl_meyer_mach(
        gamma,
        prandtl_meyer_angle(gamma, mach)? + turn,
    )?)
}

/// Returns the Mach angle `asin(1 / mach)` in radians, using
/// `atan2(1, sqrt((mach - 1) * (mach + 1)))` for `mach <= 2`.
/// `mach` must be finite and at least 1.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `mach`, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::prandtl_meyer::mach_angle;
/// assert_eq!(mach_angle(1.0_f64), Ok(core::f64::consts::FRAC_PI_2));
/// ```
pub fn mach_angle<T: Float>(mach: T) -> Result<T, Error> {
    check_at_least_one("mach", mach)?;
    value(if mach <= T::TWO {
        T::ONE.atan2(((mach - T::ONE) * (mach + T::ONE)).sqrt())
    } else {
        (T::ONE / mach).asin()
    })
}

//! The wave angle of an attached oblique shock from the deflection, on the weak or the strong
//! branch.
//!
//! The specification is in `spec/oblique_wave_angle.yaml`.
//! Replay and property tests: `tests/oblique_wave.rs`.
//!
//! The wave angle is the root in `beta` of the theta-beta-M relation. The weak branch lies
//! between the Mach angle and the wave angle of the maximum deflection; the strong branch
//! lies between that wave angle and `pi / 2`.
//!
//! Method (design points C6 and C8 of `PLAN.md`), with
//! `f(b) = Ok(crate::oblique::deflection_of(gamma, mach, b))`:
//!
//! ```text
//! theta == 0: Weak -> the Mach angle mu (atan2(1, sqrt((M - 1) * (M + 1))) for M <= 2,
//!                     asin(1 / M) above), Strong -> T::FRAC_PI_2
//! else:       bm = crate::oblique::oblique_shock_max_deflection_wave_angle(gamma, mach)?
//!             tm = deflection_of(gamma, mach, bm)
//!             theta > tm: Error::NoValue (the shock is detached)
//!             Weak:   crate::solve::solve_monotone(f, mu, bm, Grow::No, theta)
//!             Strong: crate::solve::solve_monotone(f, bm, T::FRAC_PI_2, Grow::No, theta)
//! ```
//!
//! The deflection `tm` of the bracket end is the value that the solver compares, so a
//! deflection at the maximum is inside both brackets. Near the maximum deflection the two
//! branches meet and the wave angle is ill-conditioned: the fixture scale of each row holds
//! the condition (`PLAN.md` design point C9). The result goes through `crate::error::value`.

use crate::error::{Error, check_at_least_one, check_gamma, check_non_negative, value};
use crate::float::Float;
use crate::regime::ShockBranch;
use crate::solve::{Grow, solve_monotone};

/// Mach angle `asin(1 / M)`: `atan2(1, sqrt((M - 1) * (M + 1)))` for `M <= 2`.
fn mach_angle<T: Float>(mach: T) -> T {
    if mach <= T::TWO {
        T::ONE.atan2(((mach - T::ONE) * (mach + T::ONE)).sqrt())
    } else {
        (T::ONE / mach).asin()
    }
}

/// Use this to find the angle of the shock that a wedge makes, when you know the wedge turn. One
/// turn fits two shocks, a weak one and a strong one, so you choose one.
///
/// Wave angle of an attached oblique shock for a deflection `theta`, in radians.
///
/// # Usage
///
/// Use to find the wave angle for a prescribed flow deflection; use
/// [`oblique_shock_deflection`](crate::oblique_shock_deflection) when the wave angle is known.
/// Specific-heat ratio `gamma > 1` and upstream `mach >= 1` are dimensionless;
/// `theta >= 0` and the result are radians. All numeric inputs must be finite.
/// Choose [`ShockBranch::Weak`] or [`ShockBranch::Strong`]; `theta` must not exceed
/// the maximum attached deflection. At zero turning, weak gives the Mach angle
/// and strong gives `pi/2`. Do not pass degrees; near maximum turning prefer `f64`
/// because the two branches meet and the wave angle is ill-conditioned.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"`, `"mach"` or `"theta"` when an input is outside its
/// domain. [`Error::NoValue`] when `theta` is above the maximum deflection (the shock is
/// detached) or the result is not finite. [`Error::NoConvergence`] when the solver reaches
/// its step limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::ShockBranch;
/// use ricemath_fluid_compressible::oblique_shock_wave_angle;
/// // Air at Mach 2 and no deflection: the weak angle is the Mach angle, pi / 6.
/// let weak = oblique_shock_wave_angle(1.4_f64, 2.0, 0.0, ShockBranch::Weak).unwrap();
/// assert!((weak - core::f64::consts::FRAC_PI_6).abs() <= 4.0 * f64::EPSILON);
/// let strong = oblique_shock_wave_angle(1.4_f64, 2.0, 0.0, ShockBranch::Strong).unwrap();
/// assert_eq!(strong, core::f64::consts::FRAC_PI_2);
/// ```
///
/// # See also
///
/// - [`oblique_shock_deflection`](crate::oblique_shock_deflection): compute turning from the wave angle.
/// - [`oblique_shock_max_deflection`](crate::oblique_shock_max_deflection): find the attached turning limit.
/// - [`oblique_shock_max_deflection_wave_angle`](crate::oblique_shock_max_deflection_wave_angle): locate where the branches meet.
///
/// # How it fits
///
/// Call [`crate::oblique::oblique_shock_max_deflection`] to check the attached-shock limit before choosing a turn.
///
/// The result is the weak or strong wave angle that produces the chosen turn. The solver narrows an
/// interval on one side of the maximum-turn wave angle. The [Illinois false-position
/// method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. A turn above the
/// attached-shock limit has no solution, and accuracy is sensitive to the input near that limit.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/oblique_wave.md#oblique_shock_wave_angle`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (138), p. 621 (PDF p. 10) and Eq. (150a-b), p. 622 (PDF p. 11); read: the author of the register read it.
pub fn oblique_shock_wave_angle<T: Float>(
    gamma: T,
    mach: T,
    theta: T,
    branch: ShockBranch,
) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    check_non_negative("theta", theta)?;
    if theta == T::ZERO {
        return value(match branch {
            ShockBranch::Weak => mach_angle(mach),
            ShockBranch::Strong => T::FRAC_PI_2,
        });
    }
    let beta_max = crate::oblique::oblique_shock_max_deflection_wave_angle(gamma, mach)?;
    let theta_max = crate::oblique::deflection_of(gamma, mach, beta_max);
    if theta > theta_max {
        return Err(Error::NoValue {
            reason: "deflection is above the maximum deflection",
        });
    }
    let deflect = |beta: T| Ok(crate::oblique::deflection_of(gamma, mach, beta));
    let beta = match branch {
        ShockBranch::Weak => solve_monotone(deflect, mach_angle(mach), beta_max, Grow::No, theta)?,
        ShockBranch::Strong => solve_monotone(deflect, beta_max, T::FRAC_PI_2, Grow::No, theta)?,
    };
    value(beta)
}

#[rustfmt::skip]
#[path = "generated/oblique_wave.rs"]
mod forms;
pub use forms::*;

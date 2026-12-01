//! The wave angle of an attached oblique shock from the deflection, on the weak or the strong
//! branch.
//!
//! Row `OBLIQUE-SHOCK-WAVE-ANGLE`. Spec: `spec/oblique_wave_angle.yaml`.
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

/// Wave angle of an attached oblique shock for a deflection `theta`, in radians.
///
/// On the weak branch the angle is the root of the theta-beta-M relation between the Mach
/// angle and the wave angle of the maximum deflection. On the strong branch it is the root
/// between that wave angle and `pi / 2`. Both roots come from `solve_monotone` with
/// `Grow::No`. A zero deflection is the Mach angle (`atan2(1, sqrt((M - 1) (M + 1)))` for
/// `M <= 2`, otherwise `asin(1 / M)`) on the weak branch and `pi / 2` on the strong branch.
///
/// `gamma` is finite and greater than 1, `mach` is finite and at least 1, and `theta` is
/// finite and at least 0. `branch` selects the answer. At the maximum deflection both
/// branches give the same wave angle.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"`, `"mach"` or `"theta"` when an input is outside its
/// domain. [`Error::NoValue`] when `theta` is above the maximum deflection (the shock is
/// detached) or the result is not finite. [`Error::NoConvergence`] when the solver reaches
/// its step limit.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::ShockBranch;
/// use ricemath_fluid_compressible::oblique_wave::oblique_shock_wave_angle;
/// // Air at Mach 2 and no deflection: the weak angle is the Mach angle, pi / 6.
/// let weak = oblique_shock_wave_angle(1.4_f64, 2.0, 0.0, ShockBranch::Weak).unwrap();
/// assert!((weak - core::f64::consts::FRAC_PI_6).abs() <= 4.0 * f64::EPSILON);
/// let strong = oblique_shock_wave_angle(1.4_f64, 2.0, 0.0, ShockBranch::Strong).unwrap();
/// assert_eq!(strong, core::f64::consts::FRAC_PI_2);
/// ```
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

//! The conical shock of a sharp cone at zero incidence (the Taylor-Maccoll equation).
//!
//! Citation: G. I. Taylor and J. W. Maccoll, "The air pressure on a cone moving at high
//! speeds", Proceedings of the Royal Society A, 1933 (locator: missing; read: none).
//!
//! With `V` the velocity divided by the limit velocity, `theta` the polar angle from the
//! cone axis, `a = (gamma - 1) / 2` and `c = a (1 - Vr² - Vt²)`:
//!
//! ```text
//! dVr/dtheta = Vt
//! dVt/dtheta = (Vt² Vr - c (2 Vr + Vt cot(theta))) / (c - Vt²)
//! ```
//!
//! The oblique-shock relations give the start values on the shock. Fixed-step fourth-order
//! Runge-Kutta goes from the shock toward the axis until `Vt = 0`: the cone surface.

use crate::error::{Error, check_at_least_one, check_gamma, check_wave_angle, value};
use crate::float::Float;
use crate::regime::ShockBranch;
use crate::{
    isentropic_pressure_ratio, normal_shock_pressure_ratio, oblique_shock_deflection,
    oblique_shock_downstream_mach,
};

/// The flow of a cone with an attached conical shock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConeFlow<T> {
    /// Half angle of the cone, in radians.
    pub cone_angle: T,
    /// Mach number on the cone surface.
    pub surface_mach: T,
    /// Static pressure on the cone divided by the free-stream static pressure.
    pub surface_pressure_ratio: T,
}

fn slope<T: Float>(a: T, theta: T, vr: T, vt: T) -> (T, T) {
    let c = a * (T::ONE - vr * vr - vt * vt);
    let cot = theta.cos() / theta.sin();
    (
        vt,
        (vt * vt * vr - c * (T::TWO * vr + vt * cot)) / (c - vt * vt),
    )
}

// One Runge-Kutta step from `theta` to `theta - h`.
fn step<T: Float>(a: T, theta: T, vr: T, vt: T, h: T) -> (T, T) {
    let d = -h;
    let mid = theta + T::HALF * d;
    let k1 = slope(a, theta, vr, vt);
    let k2 = slope(a, mid, vr + T::HALF * d * k1.0, vt + T::HALF * d * k1.1);
    let k3 = slope(a, mid, vr + T::HALF * d * k2.0, vt + T::HALF * d * k2.1);
    let k4 = slope(a, theta + d, vr + d * k3.0, vt + d * k3.1);
    let sixth = d / T::from_f64(6.0);
    (
        vr + sixth * (k1.0 + T::TWO * (k2.0 + k3.0) + k4.0),
        vt + sixth * (k1.1 + T::TWO * (k2.1 + k3.1) + k4.1),
    )
}

// (cone angle, surface Mach, Mach behind the shock), or `None` when no surface is found.
fn march<T: Float>(gamma: T, mach: T, beta: T) -> Result<Option<(T, T, T)>, Error> {
    let deflection = oblique_shock_deflection(gamma, mach, beta)?;
    let behind = oblique_shock_downstream_mach(gamma, mach, beta)?;
    let a = T::HALF * (gamma - T::ONE);
    let speed = (T::ONE / (T::ONE + T::ONE / (a * behind * behind))).sqrt();
    let steps: u16 = if T::MANTISSA_DIGITS > 24 { 4000 } else { 500 };
    let h = beta / T::from_f64(f64::from(steps));
    let mut theta = beta;
    let mut vr = speed * (beta - deflection).cos();
    let mut vt = -speed * (beta - deflection).sin();
    if vt >= T::ZERO {
        return Ok(None);
    }
    for _ in 1..steps {
        let next = step(a, theta, vr, vt, h);
        if next.1 >= T::ZERO {
            let (mut low, mut high) = (T::ZERO, h);
            for _ in 0..T::MANTISSA_DIGITS {
                let mid = T::HALF * (low + high);
                if step(a, theta, vr, vt, mid).1 < T::ZERO {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            let surface = step(a, theta, vr, vt, high).0;
            let squared = surface * surface;
            let mc = (squared / (a * (T::ONE - squared))).sqrt();
            return Ok(Some((theta - high, mc, behind)));
        }
        theta = theta - h;
        (vr, vt) = next;
    }
    Ok(None)
}

/// Use this to find the cone shape and surface flow that fit a known shock angle around a sharp
/// cone pointed into the flow.
///
/// Cone angle and surface state of the conical shock with wave angle `beta`
/// (Taylor-Maccoll).
///
/// # Usage
///
/// Use for a sharp cone at zero incidence when the shock angle is known. `gamma > 1` and
/// `mach >= 1` have no unit. `beta` is in radians, from the Mach angle to `pi/2`.
/// Tested for cone angles of some degrees and more; the accuracy falls for very thin cones.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. [`Error::NoValue`] when `beta`
/// is below the Mach angle or no cone surface is found.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::conical::conical_shock_flow_taylor_maccoll;
/// let flow = conical_shock_flow_taylor_maccoll(1.4_f64, 2.0, 0.7).unwrap();
/// assert!(flow.cone_angle > 0.0 && flow.cone_angle < 0.7);
/// ```
///
/// # See also
///
/// - [`conical_shock_wave_angle_taylor_maccoll`]: the wave angle from the cone angle.
///
/// # How it fits
///
/// Use [`conical_shock_wave_angle_taylor_maccoll`] when the cone half angle is known instead of the wave angle.
///
/// The result describes the cone surface where the gas stops moving toward the cone axis. The
/// calculation follows changes in velocity from the shock toward the axis, a process called
/// integration. The [fourth-order Runge-Kutta
/// method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods) supplies the method. It uses
/// 4000 steps for f64 or 500 for f32, and accuracy falls for very thin cones.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/conical.md#conical_shock_flow_taylor_maccoll`.
/// - formula: G. I. Taylor, The air pressure on a cone moving at high speeds (1933); locator missing; read: nobody read it; the work is named only.
/// - Gap: the Taylor-Maccoll paper was not read; steps not written.
pub fn conical_shock_flow_taylor_maccoll<T: Float>(
    gamma: T,
    mach: T,
    beta: T,
) -> Result<ConeFlow<T>, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    check_wave_angle(beta)?;
    let Some((cone_angle, surface_mach, behind)) = march(gamma, mach, beta)? else {
        return Err(Error::NoValue {
            reason: "no cone surface for this wave angle",
        });
    };
    let jump = normal_shock_pressure_ratio(gamma, (mach * beta.sin()).max(T::ONE))?;
    let rise =
        isentropic_pressure_ratio(gamma, behind)? / isentropic_pressure_ratio(gamma, surface_mach)?;
    Ok(ConeFlow {
        cone_angle: value(cone_angle)?,
        surface_mach: value(surface_mach)?,
        surface_pressure_ratio: value(jump * rise)?,
    })
}

fn angle_or_zero<T: Float>(gamma: T, mach: T, beta: T) -> Result<T, Error> {
    match march(gamma, mach, beta) {
        Ok(found) => Ok(found.map_or(T::ZERO, |f| f.0)),
        // Rounding at the Mach angle: no shock, so no cone.
        Err(Error::NoValue { .. }) => Ok(T::ZERO),
        Err(e) => Err(e),
    }
}

fn mach_wave<T: Float>(mach: T) -> T {
    (T::ONE / mach).asin()
}

// (wave angle, cone angle) at the largest cone angle, by golden-section search.
pub(crate) fn peak<T: Float>(gamma: T, mach: T) -> Result<(T, T), Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let ratio = T::from_f64(0.618_033_988_749_894_9);
    let (mut low, mut high) = (mach_wave(mach), T::FRAC_PI_2);
    for _ in 0..40 {
        let left = high - ratio * (high - low);
        let right = low + ratio * (high - low);
        if angle_or_zero(gamma, mach, left)? < angle_or_zero(gamma, mach, right)? {
            low = left;
        } else {
            high = right;
        }
    }
    let beta = T::HALF * (low + high);
    Ok((beta, angle_or_zero(gamma, mach, beta)?))
}

/// Use this to find the widest sharp cone whose shock can remain attached at the given speed.
///
/// Largest half angle of a cone with an attached shock, in radians (Taylor-Maccoll).
///
/// # Usage
///
/// Use to see whether the shock of a cone stays attached. `gamma > 1` and `mach > 1` have
/// no unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. [`Error::NoValue`] when no cone
/// is found (Mach 1).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::conical::conical_shock_max_cone_angle_taylor_maccoll;
/// let max = conical_shock_max_cone_angle_taylor_maccoll(1.4_f64, 2.0).unwrap();
/// assert!(max > 0.6 && max < 0.8);
/// ```
///
/// # See also
///
/// - [`conical_shock_wave_angle_taylor_maccoll`]: the wave angle of a thinner cone.
///
/// # How it fits
///
/// This search repeatedly evaluates [`conical_shock_flow_taylor_maccoll`] to locate the peak.
///
/// The result is the largest cone half angle found among attached shock solutions. The search
/// repeatedly removes the part of a wave-angle interval that cannot contain the peak. The
/// [golden-section search](https://en.wikipedia.org/wiki/Golden-section_search) supplies the
/// method. It runs 40 search steps and inherits the loss of accuracy for very thin cones.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/conical.md#conical_shock_max_cone_angle_taylor_maccoll`.
/// - formula: G. I. Taylor, The air pressure on a cone moving at high speeds (1933); locator missing; read: nobody read it; the work is named only.
/// - Gap: the Taylor-Maccoll paper was not read; steps not written.
pub fn conical_shock_max_cone_angle_taylor_maccoll<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error> {
    let angle = peak(gamma, mach)?.1;
    if angle > T::ZERO {
        value(angle)
    } else {
        Err(Error::NoValue {
            reason: "no attached conical shock",
        })
    }
}

/// Use this to find the shock angle around a sharp cone when you know the cone half angle.
///
/// Wave angle of the conical shock of a cone with half angle `cone_angle`, in radians
/// (Taylor-Maccoll).
///
/// # Usage
///
/// Use for a sharp cone at zero incidence. `gamma > 1` and `mach > 1` have no unit.
/// `cone_angle` is in radians, greater than 0 and at most the maximum cone angle. `branch`
/// selects the weak (usual) or the strong shock. Do not use degrees.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. [`Error::NoValue`] when the
/// cone angle is above the maximum (detached shock).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::ShockBranch;
/// use ricemath_fluid_compressible::conical::conical_shock_wave_angle_taylor_maccoll;
/// let beta = conical_shock_wave_angle_taylor_maccoll(1.4_f64, 2.0, 0.2, ShockBranch::Weak);
/// assert!(beta.unwrap() > 0.52);
/// ```
///
/// # See also
///
/// - [`conical_shock_flow_taylor_maccoll`]: the surface state at this wave angle.
///
/// # How it fits
///
/// Call [`conical_shock_max_cone_angle_taylor_maccoll`] to check the attached-cone limit.
///
/// The result is the weak or strong shock angle that fits the cone surface. The search halves an
/// interval of wave angles and tests which side gives the required cone angle. The [bisection
/// method](https://en.wikipedia.org/wiki/Bisection_method) supplies the method. The cone angle must
/// be positive and no greater than the computed attached maximum.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/conical.md#conical_shock_wave_angle_taylor_maccoll`.
/// - formula: G. I. Taylor, The air pressure on a cone moving at high speeds (1933); locator missing; read: nobody read it; the work is named only.
/// - Gap: the Taylor-Maccoll paper was not read; steps not written.
pub fn conical_shock_wave_angle_taylor_maccoll<T: Float>(
    gamma: T,
    mach: T,
    cone_angle: T,
    branch: ShockBranch,
) -> Result<T, Error> {
    let (top, max) = peak(gamma, mach)?;
    if !(cone_angle.is_finite() && cone_angle > T::ZERO) {
        return Err(Error::InvalidInput {
            name: "theta",
            reason: "must be finite and greater than 0",
        });
    }
    if cone_angle > max {
        return Err(Error::NoValue {
            reason: "cone angle is above the maximum for an attached shock",
        });
    }
    // `below` has a cone angle under the target, `above` has one at or over it.
    let mut below = match branch {
        ShockBranch::Weak => mach_wave(mach),
        ShockBranch::Strong => T::FRAC_PI_2,
    };
    let mut above = top;
    for _ in 0..T::MANTISSA_DIGITS {
        let mid = T::HALF * (below + above);
        if angle_or_zero(gamma, mach, mid)? < cone_angle {
            below = mid;
        } else {
            above = mid;
        }
    }
    value(above)
}

#[rustfmt::skip]
#[path = "generated/conical.rs"]
mod forms;
pub use forms::*;

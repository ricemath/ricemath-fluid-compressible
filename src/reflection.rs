//! Reflected shocks: regular reflection of an oblique shock from a plane wall, and
//! reflection of a moving normal shock from an end wall.
//!
//! Citations: the two-shock theory of J. von Neumann (1943), and the reflected-shock
//! relation of shock-tube theory (locators: missing; read: none).

use crate::error::{Error, check_at_least_one, check_gamma, value};
use crate::float::Float;
use crate::regime::ShockBranch;
use crate::{
    normal_shock_pressure_ratio, oblique_shock_deflection, oblique_shock_downstream_mach,
    oblique_shock_wave_angle,
};

/// The state of a regular reflection. Region 1 is upstream, region 2 lies between the two
/// shocks and region 3 is behind the reflected shock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegularReflection<T> {
    /// Flow deflection at each of the two shocks, in radians.
    pub deflection: T,
    /// Mach number in region 2.
    pub intermediate_mach: T,
    /// Wave angle of the reflected shock relative to the flow of region 2, in radians.
    pub reflected_wave_angle: T,
    /// Angle between the reflected shock and the wall, in radians.
    pub wall_angle: T,
    /// Mach number in region 3.
    pub downstream_mach: T,
    /// Static pressure ratio `p3/p1`.
    pub pressure_ratio: T,
}

/// Use this to find the flow state after a slanted shock hits a flat wall and a second shock turns
/// the flow back along the wall.
///
/// Regular reflection of an oblique shock with wave angle `incident_beta` from a wall that
/// is parallel to the free stream.
///
/// # Usage
///
/// Use when an incident shock meets a plane wall. `gamma > 1` and `mach >= 1` have no unit;
/// `incident_beta` is in radians, from the Mach angle to `pi/2`. `branch` selects the
/// reflected shock (usually weak). Mach reflection is not modelled.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. [`Error::NoValue`] when there
/// is no incident shock, the flow of region 2 is subsonic, or the wall needs more turning
/// than an attached shock gives (no regular reflection).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::ShockBranch;
/// use ricemath_fluid_compressible::reflection::oblique_shock_regular_reflection;
/// let r = oblique_shock_regular_reflection(1.4_f64, 3.0, 0.5, ShockBranch::Weak).unwrap();
/// assert!(r.downstream_mach > 1.0 && r.pressure_ratio > 1.0);
/// ```
///
/// # See also
///
/// - [`end_wall_reflected_shock_pressure_ratio`]: reflection of a moving normal shock.
///
/// # How it fits
///
/// This call uses [`crate::oblique_wave::oblique_shock_wave_angle`] to find the reflected shock angle.
///
/// The returned state describes two shocks that return the gas to a direction parallel to the wall.
/// The calculation finds the first turn, then asks a second shock to undo it. The [oblique-shock
/// relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. It excludes subsonic
/// intermediate flow and does not model a reflection with a third shock front, called Mach
/// reflection.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/reflection.md#oblique_shock_regular_reflection`.
pub fn oblique_shock_regular_reflection<T: Float>(
    gamma: T,
    mach: T,
    incident_beta: T,
    branch: ShockBranch,
) -> Result<RegularReflection<T>, Error> {
    let deflection = oblique_shock_deflection(gamma, mach, incident_beta)?;
    let mach2 = oblique_shock_downstream_mach(gamma, mach, incident_beta)?;
    if mach2 < T::ONE {
        return Err(Error::NoValue {
            reason: "the flow behind the incident shock is subsonic",
        });
    }
    let beta2 = oblique_shock_wave_angle(gamma, mach2, deflection.max(T::ZERO), branch)?;
    let first = normal_shock_pressure_ratio(gamma, (mach * incident_beta.sin()).max(T::ONE))?;
    let second = normal_shock_pressure_ratio(gamma, (mach2 * beta2.sin()).max(T::ONE))?;
    Ok(RegularReflection {
        deflection,
        intermediate_mach: mach2,
        reflected_wave_angle: beta2,
        wall_angle: beta2 - deflection,
        downstream_mach: oblique_shock_downstream_mach(gamma, mach2, beta2)?,
        pressure_ratio: value(first * second)?,
    })
}

/// Use this to find how much a moving shock raises the pressure again when it reflects from the closed end of a tube.
///
/// Pressure ratio `p5/p2` across a normal shock that reflects from a closed end.
///
/// With `r = p2/p1` of the incident shock:
/// `p5/p2 = ((3 gamma - 1) r - (gamma - 1)) / ((gamma - 1) r + gamma + 1)`.
///
/// # Usage
///
/// Use for the end wall of a shock tube. `gamma > 1` has no unit. `incident_mach >= 1` is
/// the Mach number of the incident shock relative to the gas at rest before it.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. [`Error::NoValue`] when the
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::reflection::end_wall_reflected_shock_pressure_ratio;
/// let p = end_wall_reflected_shock_pressure_ratio(1.4_f64, 1.0).unwrap();
/// assert!((p - 1.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`oblique_shock_regular_reflection`]: steady reflection from a side wall.
///
/// # How it fits
///
/// Use [`crate::normal_shock::normal_shock_pressure_ratio`] for the incident pressure rise that feeds this calculation.
///
/// The result compares the final end-wall pressure with pressure just behind the incident shock.
/// The calculation substitutes the incident pressure rise into the reflected-shock formula. The
/// [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions)
/// supplies the method. An incident Mach number of one gives a ratio of one.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/reflection.md#end_wall_reflected_shock_pressure_ratio`.
/// - Gap: derivation of the reflected-shock relation not written; no source read.
pub fn end_wall_reflected_shock_pressure_ratio<T: Float>(
    gamma: T,
    incident_mach: T,
) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", incident_mach)?;
    let r = normal_shock_pressure_ratio(gamma, incident_mach)?;
    let gm1 = gamma - T::ONE;
    value(((T::from_f64(3.0) * gamma - T::ONE) * r - gm1) / (gm1 * r + gamma + T::ONE))
}

#[rustfmt::skip]
#[path = "generated/reflection.rs"]
mod forms;
pub use forms::*;

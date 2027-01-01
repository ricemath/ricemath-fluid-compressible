//! Points of the shock polar, in the velocity plane and in the pressure-deflection plane.
//!
//! The polar is given point by point with the wave angle `beta` as the parameter, so no
//! buffer and no allocation are needed.
//!
//! Citation: A. Busemann, the shock polar construction (locator: missing; read: none). The
//! formulas are the oblique-shock relations.

use crate::error::{Error, value};
use crate::float::Float;
use crate::{normal_shock_density_ratio, normal_shock_pressure_ratio, oblique_shock_deflection};

/// Use this to find the two parts of the speed behind a slanted shock so you can draw how the flow changes direction.
///
/// Velocity behind the shock, `(u, v)`, divided by the free-stream speed.
///
/// `u` is along the free stream and `v` is normal to it, toward the side of the deflection.
///
/// # Usage
///
/// Use to draw the hodograph shock polar: take `beta` from the Mach angle to `pi/2`.
/// `gamma > 1` and `mach >= 1` have no unit; `beta` is in radians.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. [`Error::NoValue`] when `beta`
/// is below the Mach angle.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::shock_polar::shock_polar_velocity;
/// let (u, v) = shock_polar_velocity(1.4_f64, 2.0, core::f64::consts::FRAC_PI_2).unwrap();
/// assert!((u - 0.375).abs() < 1e-15 && v.abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`shock_polar_pressure`]: the same point as deflection and pressure.
///
/// # How it fits
///
/// Use [`shock_polar_pressure`] to describe the same shock by its pressure and turn.
///
/// The two results locate a point on a plot of possible downstream velocities, called a shock
/// polar. The calculation uses compression to find the speed lost across the front. The
/// [oblique-shock relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. The
/// wave angle must be at least the Mach angle.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/shock_polar.md#shock_polar_velocity`.
pub fn shock_polar_velocity<T: Float>(gamma: T, mach: T, beta: T) -> Result<(T, T), Error> {
    // Checks all inputs and the Mach angle.
    oblique_shock_deflection(gamma, mach, beta)?;
    let s = beta.sin();
    let c = beta.cos();
    let loss = T::ONE - T::ONE / normal_shock_density_ratio(gamma, (mach * s).max(T::ONE))?;
    Ok((value(T::ONE - loss * s * s)?, value(loss * s * c)?))
}

/// Use this to find the turn and pressure rise behind a slanted shock so you can draw the possible downstream states.
///
/// Deflection (radians) and static pressure ratio `p2/p1` behind the shock.
///
/// # Usage
///
/// Use to draw the pressure-deflection polar, for example to study shock reflections.
/// `gamma > 1` and `mach >= 1` have no unit; `beta` is in radians, from the Mach angle to
/// `pi/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. [`Error::NoValue`] when `beta`
/// is below the Mach angle.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::shock_polar::shock_polar_pressure;
/// let (theta, p) = shock_polar_pressure(1.4_f64, 2.0, core::f64::consts::FRAC_PI_2).unwrap();
/// assert!(theta.abs() < 1e-15 && (p - 4.5).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`shock_polar_velocity`]: the same point as a velocity.
///
/// # How it fits
///
/// Use [`shock_polar_velocity`] to plot the same shock in terms of velocity.
///
/// The results locate a point on a plot of pressure against turning angle, called a shock polar.
/// The calculation applies the pressure jump to the speed crossing the slanted front. The
/// [oblique-shock relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. All
/// wave angles must remain between the Mach angle and a right angle.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/shock_polar.md#shock_polar_pressure`.
pub fn shock_polar_pressure<T: Float>(gamma: T, mach: T, beta: T) -> Result<(T, T), Error> {
    let theta = oblique_shock_deflection(gamma, mach, beta)?;
    let p = normal_shock_pressure_ratio(gamma, (mach * beta.sin()).max(T::ONE))?;
    Ok((theta, p))
}

#[rustfmt::skip]
#[path = "generated/shock_polar.rs"]
mod forms;
pub use forms::*;

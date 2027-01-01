//! The oblique shock: the deflection from the wave angle (the theta-beta-M relation), the
//! downstream Mach number, the maximum deflection and the sonic point.
//!
//! The specification is in `spec/oblique_shock.yaml`.
//! Replay and property tests: `tests/oblique.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). Angles are in radians:
//!
//! ```text
//! pub fn oblique_shock_deflection<T: Float>(gamma: T, mach: T, beta: T) -> Result<T, Error>
//! pub fn oblique_shock_downstream_mach<T: Float>(gamma: T, mach: T, beta: T) -> Result<T, Error>
//! pub fn oblique_shock_max_deflection<T: Float>(gamma: T, mach: T) -> Result<T, Error>
//! pub fn oblique_shock_max_deflection_wave_angle<T: Float>(gamma: T, mach: T) -> Result<T, Error>
//! pub fn oblique_shock_sonic_wave_angle<T: Float>(gamma: T, mach: T) -> Result<T, Error>
//! pub fn oblique_shock_sonic_deflection<T: Float>(gamma: T, mach: T) -> Result<T, Error>
//! pub(crate) fn deflection_of<T: Float>(gamma: T, mach: T, beta: T) -> T
//! ```
//!
//! `deflection_of` is the formula of the deflection with no input check and no `NoValue`
//! rule (negative below the Mach angle). The row `OBLIQUE-SHOCK-WAVE-ANGLE` calls it.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (`a1` is the Mach number, `a2` the wave angle).
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), `mach` finite and at least 1
//! (`crate::error::check_at_least_one`), `beta` by `crate::error::check_wave_angle`
//! (finite, greater than 0, at most `T::FRAC_PI_2`). A wave angle with `M sin(beta) < 1`
//! (below the Mach angle: no shock) is `Error::NoValue` for the deflection and the
//! downstream Mach number.
//!
//! Method (design point C8 of `PLAN.md`; keep the operation order: the tolerance factors of
//! the fixture rows were measured for it, `tools/oracle/mirror.py`). With `g = gamma`,
//! `s = sin(beta)`, `c = cos(beta)`:
//!
//! ```text
//! deflection_of = atan2(2 * c * ((M * s - 1) * (M * s + 1)),
//!                       s * (M * M * (g + (c - s) * (c + s)) + 2))
//! downstream:  mn = M * s, rn = 1 / (mn * mn),
//!              delta = atan2(s * ((g - 1) + 2 * rn), c * (g + 1))      // beta - theta, no cancellation
//!              M2 = sqrt((2 * rn + (g - 1)) / (2 * g - (g - 1) * rn)) / sin(delta)
//! ```
//!
//! The maximum deflection and the sonic point, with `x = M * M`, `w = (M - 1) * (M + 1)`:
//!
//! ```text
//! maximum: root = sqrt((g + 1) * (((g + 1) * x + 8 * (g - 1)) * x + 16)),  a = (3 * g - 1) * x + 4
//! sonic:   root = sqrt((g + 1) * (((g + 1) * x - 2 * (3 - g)) * x + g + 9)), a = (3 * g - 1) * x + (3 - g)
//! frac = 2 * ((g - 1) * x + 2) / (a + root)
//! om   = w * frac / x                    // cos^2(beta), with no cancellation near Mach 1
//! s2   = 1 - om                          // sin^2(beta)
//! beta = atan2(sqrt(s2), sqrt(om))
//! ms1  = w * (1 - frac)                  // M^2 sin^2(beta) - 1
//! theta = atan2(2 * sqrt(om) * ms1, sqrt(s2) * (x * ((g - 1) + 2 * om) + 2))
//! ```
//!
//! At Mach 1 these give `beta = pi / 2` and `theta = 0` exactly. The form
//! `asin(sqrt(sin^2(beta)))` of the textbook loses half of the digits near Mach 1 and fails
//! the fixture rows of `M = 1 + 2^-20`. Each result goes through `crate::error::value`.

use crate::error::{Error, check_at_least_one, check_gamma, check_wave_angle, value};
use crate::float::Float;

/// The theta-beta-M deflection without domain checks.
pub(crate) fn deflection_of<T: Float>(gamma: T, mach: T, beta: T) -> T {
    let s = beta.sin();
    let c = beta.cos();
    let mn = mach * s;
    (T::TWO * c * ((mn - T::ONE) * (mn + T::ONE)))
        .atan2(s * (mach * mach * (gamma + (c - s) * (c + s)) + T::TWO))
}

fn check_shock<T: Float>(gamma: T, mach: T, beta: T) -> Result<(), Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    check_wave_angle(beta)?;
    if mach * beta.sin() < T::ONE {
        return Err(Error::NoValue {
            reason: "wave angle is below the Mach angle",
        });
    }
    Ok(())
}

// Return (wave angle, deflection) using cos^2(beta) without subtraction near Mach 1.
fn critical_point<T: Float>(gamma: T, mach: T, sonic: bool) -> Result<(T, T), Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let x = mach * mach;
    let w = (mach - T::ONE) * (mach + T::ONE);
    let gm1 = gamma - T::ONE;
    let gp1 = gamma + T::ONE;
    let three = T::from_f64(3.0);
    let four = T::from_f64(4.0);
    let (c1, c0, ca) = if sonic {
        (
            -T::TWO * (three - gamma),
            gamma + T::from_f64(9.0),
            three - gamma,
        )
    } else {
        (T::from_f64(8.0) * gm1, T::from_f64(16.0), four)
    };
    let mut root = (gp1 * ((gp1 * x + c1) * x + c0)).sqrt();
    let a = (three * gamma - T::ONE) * x + ca;
    if !root.is_finite() {
        // x * x overflowed: factor x out of the root and use r = 1 / x.
        let r = T::ONE / x;
        root = x * (gp1 * ((gp1 + c1 * r) + c0 * r * r)).sqrt();
    }
    let frac = T::TWO * (gm1 * x + T::TWO) / (a + root);
    let om = w * frac / x;
    let s2 = T::ONE - om;
    let beta = s2.sqrt().atan2(om.sqrt());
    let ms1 = w * (T::ONE - frac);
    let theta = (T::TWO * om.sqrt() * ms1).atan2(s2.sqrt() * (x * (gm1 + T::TWO * om) + T::TWO));
    Ok((beta, theta))
}

/// Use this to find how far a slanted shock turns the flow, when you know the angle of the shock.
/// You need it to find the wedge angle behind a shock.
///
/// Flow deflection `atan2(2 cos(beta) (M² sin²(beta) - 1),
/// sin(beta) (M² (gamma + cos(2 beta)) + 2))`, in radians.
///
/// # Usage
///
/// Use to find flow turning from a known wave angle `beta`; use
/// [`oblique_shock_wave_angle`](crate::oblique_shock_wave_angle) when the turning angle is known instead.
/// Specific-heat ratio `gamma > 1` and upstream `mach >= 1` are dimensionless;
/// all inputs must be finite. `beta` and the result are radians, with `0 < beta <= pi/2`
/// and `mach * sin(beta) >= 1` for an attached shock.
/// Do not pass degrees or confuse the wave angle with the deflection angle.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach < 1`;
/// also for `beta <= 0` or `beta > pi/2`. [`Error::NoValue`] when
/// `mach * sin(beta) < 1` (below the Mach angle) or the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::oblique_shock_deflection;
/// assert_eq!(oblique_shock_deflection(1.4_f64, 1.0, core::f64::consts::FRAC_PI_2), Ok(0.0));
/// ```
///
/// # See also
///
/// - [`oblique_shock_wave_angle`](crate::oblique_shock_wave_angle): invert for a selected branch.
/// - [`oblique_shock_max_deflection`]: find the attached turning limit.
/// - [`oblique_shock_downstream_mach`]: compute downstream Mach.
///
/// # How it fits
///
/// Use [`crate::oblique_wave::oblique_shock_wave_angle`] when the required turn is known and the wave angle is unknown.
///
/// The result is the angle through which a slanted shock turns the flow. The formula uses the part
/// of the incoming speed that crosses the shock face. The [oblique-shock
/// relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. A wave angle below
/// the Mach angle cannot produce a shock.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/oblique.md#oblique_shock_deflection`.
pub fn oblique_shock_deflection<T: Float>(gamma: T, mach: T, beta: T) -> Result<T, Error> {
    check_shock(gamma, mach, beta)?;
    value(deflection_of(gamma, mach, beta))
}

/// Use this to find how fast the gas moves behind a slanted shock, when you know the angle of the shock.
///
/// Downstream Mach number `sqrt((2 rn + gamma - 1) / (2 gamma - (gamma - 1) rn))
/// / sin(beta - theta)`, where `rn = 1 / (M sin(beta))²`.
///
/// # Usage
///
/// Use for downstream Mach from a known wave angle `beta`; use
/// [`normal_shock_mach`](crate::normal_shock_mach) for a normal shock.
/// Specific-heat ratio `gamma > 1` and upstream `mach >= 1` are dimensionless;
/// all inputs must be finite. `beta` is radians, with `0 < beta <= pi/2`
/// and `mach * sin(beta) >= 1`; the result is dimensionless.
/// Do not pass degrees or substitute the flow deflection for `beta`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach < 1`;
/// also for `beta <= 0` or `beta > pi/2`. [`Error::NoValue`] when
/// `mach * sin(beta) < 1` (below the Mach angle) or the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::oblique_shock_downstream_mach;
/// let m = oblique_shock_downstream_mach(1.4_f64, 1.0, core::f64::consts::FRAC_PI_2).unwrap();
/// assert!((m - 1.0).abs() < 4.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`normal_shock_mach`](crate::normal_shock_mach): normal-shock downstream Mach.
/// - [`oblique_shock_deflection`]: compute flow turning.
/// - [`oblique_shock_sonic_wave_angle`]: locate downstream Mach 1.
///
/// # How it fits
///
/// Call [`oblique_shock_deflection`] with the same inputs to obtain the new flow direction.
///
/// The result is the Mach number after the slanted shock. The calculation applies a normal shock to
/// the speed crossing the front, then accounts for the new flow direction. The [oblique-shock
/// relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. The wave angle must
/// be at least the Mach angle, and angles use radians.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/oblique.md#oblique_shock_downstream_mach`.
pub fn oblique_shock_downstream_mach<T: Float>(gamma: T, mach: T, beta: T) -> Result<T, Error> {
    check_shock(gamma, mach, beta)?;
    let s = beta.sin();
    let c = beta.cos();
    let mn = mach * s;
    let rn = T::ONE / (mn * mn);
    let gm1 = gamma - T::ONE;
    let delta = (s * (gm1 + T::TWO * rn)).atan2(c * (gamma + T::ONE));
    value(((T::TWO * rn + gm1) / (T::TWO * gamma - gm1 * rn)).sqrt() / delta.sin())
}

/// Use this to find the largest turn that an attached slanted shock can make at a given Mach
/// number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off
/// the wedge).
///
/// Maximum attached shock deflection, in radians.
///
/// # Usage
///
/// Use to check the largest turning angle an attached shock can support; use
/// [`oblique_shock_sonic_deflection`] for the turning angle where downstream Mach is 1.
/// Specific-heat ratio `gamma > 1` and upstream `mach >= 1` are dimensionless
/// and finite; the result is radians. At Mach 1 the result is zero.
/// Do not confuse this deflection with its wave angle; larger turning detaches the shock.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// At a Mach number so large that `mach^4` overflows the type (f32 near Mach 2^32 and above), the
/// result uses the form with `1 / mach^2`, so it is finite and correct instead of 0 or `pi/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach < 1`.
/// [`Error::NoValue`] when the computed result is nonfinite, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::oblique_shock_max_deflection;
/// assert_eq!(oblique_shock_max_deflection(1.4_f64, 1.0), Ok(0.0));
/// ```
///
/// # See also
///
/// - [`oblique_shock_max_deflection_wave_angle`]: wave angle at this maximum.
/// - [`oblique_shock_sonic_deflection`]: turning at downstream Mach 1.
///
/// # How it fits
///
/// Use [`oblique_shock_max_deflection_wave_angle`] to locate the wave angle at this limit.
///
/// The result is the largest turn that an attached slanted shock can produce. The formula finds the
/// peak of the turning-angle relation. The [oblique-shock
/// relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. The calculation
/// avoids subtracting nearly equal values near upstream Mach 1.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/oblique.md#oblique_shock_max_deflection`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (168) with Eq. (138), p. 624 and p. 621 (PDF p. 13, 10); approximation Eq. (170); read: the author of the register read it.
pub fn oblique_shock_max_deflection<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    value(critical_point(gamma, mach, false)?.1)
}

/// Use this to find the angle of the shock when the turn is the largest one possible.
///
/// Wave angle at maximum attached shock deflection, in radians.
///
/// # Usage
///
/// Use for the wave angle where the weak and strong shock branches meet; use
/// [`oblique_shock_max_deflection`] for the corresponding flow deflection.
/// Specific-heat ratio `gamma > 1` and upstream `mach >= 1` are dimensionless
/// and finite; the result is radians. At Mach 1 the result is `pi/2`.
/// Do not use this wave angle as the maximum flow deflection.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// At a Mach number so large that `mach^4` overflows the type (f32 near Mach 2^32 and above), the
/// result uses the form with `1 / mach^2`, so it is finite and correct instead of 0 or `pi/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach < 1`.
/// [`Error::NoValue`] when the computed result is nonfinite, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::oblique_shock_max_deflection_wave_angle;
/// let beta = oblique_shock_max_deflection_wave_angle(1.4_f64, 1.0).unwrap();
/// assert!((beta - core::f64::consts::FRAC_PI_2).abs() < 4.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`oblique_shock_max_deflection`]: turning at this wave angle.
/// - [`oblique_shock_sonic_wave_angle`]: wave angle at downstream Mach 1.
///
/// # How it fits
///
/// Use [`oblique_shock_max_deflection`] for the turning angle at this wave angle.
///
/// The result is the wave angle at the largest attached turn. The formula finds where increasing
/// the wave angle stops increasing the turn. The [oblique-shock
/// relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. The calculation
/// avoids subtracting nearly equal values near upstream Mach 1.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/oblique.md#oblique_shock_max_deflection_wave_angle`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (168), p. 624 (PDF p. 13); read: the author of the register read it.
pub fn oblique_shock_max_deflection_wave_angle<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    value(critical_point(gamma, mach, false)?.0)
}

/// Use this to find the shock angle at which the flow behind the shock is exactly at Mach 1. A
/// steeper shock gives subsonic flow behind it.
///
/// Wave angle where the downstream Mach number is 1, in radians.
///
/// # Usage
///
/// Use for the wave angle where downstream Mach is 1; use
/// [`oblique_shock_max_deflection_wave_angle`] for the angle at maximum turning.
/// Specific-heat ratio `gamma > 1` and upstream `mach >= 1` are dimensionless
/// and finite; the result is radians. At Mach 1 the result is `pi/2`.
/// Do not confuse the sonic wave angle with the sonic flow deflection.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// At a Mach number so large that `mach^4` overflows the type (f32 near Mach 2^32 and above), the
/// result uses the form with `1 / mach^2`, so it is finite and correct instead of 0 or `pi/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach < 1`.
/// [`Error::NoValue`] when the computed result is nonfinite, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::oblique_shock_sonic_wave_angle;
/// let beta = oblique_shock_sonic_wave_angle(1.4_f64, 1.0).unwrap();
/// assert!((beta - core::f64::consts::FRAC_PI_2).abs() < 4.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`oblique_shock_sonic_deflection`]: turning at the sonic point.
/// - [`oblique_shock_downstream_mach`]: evaluate downstream Mach at any valid wave angle.
///
/// # How it fits
///
/// Use [`oblique_shock_sonic_deflection`] for the corresponding turn.
///
/// The result is the wave angle that leaves the downstream flow at the speed of sound. The formula
/// imposes downstream Mach 1 on the slanted-shock relations. The [oblique-shock
/// relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. The calculation
/// avoids subtracting nearly equal values near upstream Mach 1.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/oblique.md#oblique_shock_sonic_wave_angle`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (167), p. 624 (PDF p. 13); read: the author of the register read it.
pub fn oblique_shock_sonic_wave_angle<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    value(critical_point(gamma, mach, true)?.0)
}

/// Use this to find the turn at which the flow behind a slanted shock is exactly at Mach 1.
///
/// Deflection where the downstream Mach number is 1, in radians.
///
/// # Usage
///
/// Use for flow turning where downstream Mach is 1; use
/// [`oblique_shock_max_deflection`] for the largest attached-shock turning angle.
/// Specific-heat ratio `gamma > 1` and upstream `mach >= 1` are dimensionless
/// and finite; the result is radians. At Mach 1 the result is zero.
/// Do not confuse this turning angle with the sonic wave angle.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// At a Mach number so large that `mach^4` overflows the type (f32 near Mach 2^32 and above), the
/// result uses the form with `1 / mach^2`, so it is finite and correct instead of 0 or `pi/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach < 1`.
/// [`Error::NoValue`] when the computed result is nonfinite, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::oblique_shock_sonic_deflection;
/// assert_eq!(oblique_shock_sonic_deflection(1.4_f64, 1.0), Ok(0.0));
/// ```
///
/// # See also
///
/// - [`oblique_shock_sonic_wave_angle`]: wave angle at the sonic point.
/// - [`oblique_shock_max_deflection`]: maximum attached turning.
///
/// # How it fits
///
/// Use [`oblique_shock_sonic_wave_angle`] for the matching wave angle.
///
/// The result is the turn that leaves the downstream flow at the speed of sound. The calculation
/// finds the sonic wave angle and evaluates the turning relation there. The [oblique-shock
/// relation](https://en.wikipedia.org/wiki/Oblique_shock) supplies the method. The calculation
/// avoids subtracting nearly equal values near upstream Mach 1.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/oblique.md#oblique_shock_sonic_deflection`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (167) with Eq. (138), p. 624 and p. 621 (PDF p. 13, 10); read: the author of the register read it.
pub fn oblique_shock_sonic_deflection<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    value(critical_point(gamma, mach, true)?.1)
}

#[rustfmt::skip]
#[path = "generated/oblique.rs"]
mod forms;
pub use forms::*;

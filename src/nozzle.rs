//! Perfect-gas nozzle flow: mass flow and choking, the operating regime from the back
//! pressure, the shock position and the thrust coefficient.
//!
//! The gas is perfect with ratio of specific heats `k` and gas constant `r` in J/(kg K). `p0`
//! and `t0` are the stagnation pressure (Pa) and temperature (K), the throat area is `A*` in
//! m^2. The relations follow from mass flow = density * speed * area with the isentropic
//! relations of [`crate::isentropic`] and the normal-shock relations of
//! [`crate::normal_shock`]; no second copy of those relations is written here.
//!
//! These are the perfect-gas nozzle relations only. The crate `ricemath-combustion` gives
//! rocket performance from the chemistry of the gas.
//!
//! The derivative of the discharge mass flow with respect to the back pressure is continuous
//! (zero) at the choking limit, because the flow function has its maximum there; the second
//! derivative has a jump. A `_u` form with a back-pressure input is not given: the back
//! pressure is exact in [`discharge_mass_flow_u`].

pub use crate::uncertain_rest::{
    characteristic_velocity_u, choked_flow_parameter_u, critical_pressure_ratio_u,
    mass_flow_parameter_u, mass_flow_u, nozzle_pressure_ratios_u, nozzle_shock_location_u,
    specific_impulse_u, throat_area_for_mass_flow_u, thrust_coefficient_u,
};

use crate::error::{Error, check_gamma, check_positive, value};
use crate::float::Float;
use crate::isentropic::{isentropic_area_ratio, isentropic_pressure_ratio};
use crate::isentropic_inverse::isentropic_mach_from_area_ratio;
use crate::normal_shock_inverse::normal_shock_mach_from_total_pressure_ratio;
use crate::regime::Regime;
use crate::solve::{Grow, solve_monotone};
use crate::uncertain::{Measured, Uncertain, UncertainError, finish};

/// The standard acceleration of gravity in m/s^2 (exact by definition).
const G0: f64 = 9.806_65;

/// The operating regime of a convergent-divergent nozzle (see [`nozzle_regime`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NozzleRegime {
    /// The back pressure is above `r1`: the throat is not choked.
    Subsonic,
    /// Choked throat and a normal shock inside the divergent part.
    ShockInside,
    /// Supersonic exit with shocks outside the nozzle (back pressure above the design value).
    Overexpanded,
    /// The back pressure equals the design pressure (within 1e-9 relative).
    Design,
    /// The back pressure is below the design pressure: expansion waves outside.
    Underexpanded,
}

fn check_k_r<T: Float>(k: T, r: T) -> Result<(), Error> {
    check_gamma(k)?;
    check_positive("r", r)
}

/// `mdot sqrt(R T0)/(A p0)` at Mach `mach`; the inputs are checked.
fn flow_param<T: Float>(k: T, mach: T) -> T {
    let q = (k - T::ONE) * T::HALF * mach * mach;
    let e = -(k + T::ONE) / (T::TWO * (k - T::ONE));
    k.sqrt() * mach * (e * q.ln_1p()).exp()
}

/// Use this to get the dimensionless mass flow `mdot sqrt(R T0)/(A p0)` at a Mach number.
///
/// `sqrt(k) M (1 + (k - 1)/2 M^2)^(-(k + 1)/(2 (k - 1)))`.
///
/// # Usage
///
/// Inputs (no unit): `mach` finite and >= 0; `k` finite and > 1. The result peaks at Mach 1.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `k` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"mach"`: `mach` is not finite or is negative.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::mass_flow_parameter;
/// let f = mass_flow_parameter(1.0_f64, 1.4).unwrap();
/// assert!((f - 0.6847314563772704).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`choked_flow_parameter`]: the value at Mach 1.
/// - [`mass_flow`]: the mass flow in kg/s.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/nozzle.md#mass_flow_parameter`.
pub fn mass_flow_parameter<T: Float>(mach: T, k: T) -> Result<T, Error> {
    check_gamma(k)?;
    crate::error::check_non_negative("mach", mach)?;
    value(flow_param(k, mach))
}

/// Use this to get the dimensionless mass flow of a choked throat.
///
/// `sqrt(k) (2/(k + 1))^((k + 1)/(2 (k - 1)))`, the value of [`mass_flow_parameter`] at Mach 1.
///
/// # Usage
///
/// Input (no unit): `k` finite and > 1.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `k` is not finite or not greater than 1.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::choked_flow_parameter;
/// let f = choked_flow_parameter(1.4_f64).unwrap();
/// assert!((f - 0.6847314563772704).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`mass_flow_parameter`]: at any Mach number.
/// - [`choked_mass_flow`]: the mass flow in kg/s.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/nozzle.md#choked_flow_parameter`.
pub fn choked_flow_parameter<T: Float>(k: T) -> Result<T, Error> {
    check_gamma(k)?;
    value(flow_param(k, T::ONE))
}

/// Use this to get the mass flow through an area at a given Mach number.
///
/// `A p0 mass_flow_parameter(M, k) / sqrt(R T0)`, in kg/s.
///
/// # Usage
///
/// Inputs: `area` in m^2 (> 0), `mach` (>= 0), `p0` in Pa (> 0), `t0` in K (> 0), `k` (> 1), `r`
/// in J/(kg K) (> 0). Tolerance of the documented checks: 1e-11 relative.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"area"`, `"mach"`, `"p0"`, `"t0"`, `"gamma"`, `"r"` for the argument
///   that is not finite or outside its range, in the order of the arguments.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::mass_flow;
/// let m = mass_flow(0.001_f64, 1.0, 1e6, 300.0, 1.4, 287.05).unwrap();
/// assert!((m - 2.333355315510635).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`choked_mass_flow`]: the case of Mach 1.
/// - [`throat_area_for_mass_flow`]: the inverse for the area.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/nozzle.md#mass_flow`.
pub fn mass_flow<T: Float>(area: T, mach: T, p0: T, t0: T, k: T, r: T) -> Result<T, Error> {
    check_positive("area", area)?;
    crate::error::check_non_negative("mach", mach)?;
    check_positive("p0", p0)?;
    check_positive("t0", t0)?;
    check_k_r(k, r)?;
    value(area * p0 * flow_param(k, mach) / (r * t0).sqrt())
}

/// Use this to get the mass flow of a choked throat.
///
/// `A* p0 sqrt(k) (2/(k + 1))^((k + 1)/(2 (k - 1))) / sqrt(R T0)`, in kg/s.
///
/// # Usage
///
/// Inputs: `throat_area` in m^2 (> 0), `p0` in Pa (> 0), `t0` in K (> 0), `k` (> 1), `r` in
/// J/(kg K) (> 0).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"area"`, `"p0"`, `"t0"`, `"gamma"`, `"r"`.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::choked_mass_flow;
/// let m = choked_mass_flow(0.001_f64, 1e6, 300.0, 1.4, 287.05).unwrap();
/// assert!((m - 2.333355315510635).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`choked_mass_flow_u`]: with uncertainty.
/// - [`throat_area_for_mass_flow`]: the inverse for the area.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/nozzle.md#choked_mass_flow`.
pub fn choked_mass_flow<T: Float>(throat_area: T, p0: T, t0: T, k: T, r: T) -> Result<T, Error> {
    mass_flow(throat_area, T::ONE, p0, t0, k, r)
}

/// Use this to get the throat area that passes a given choked mass flow.
///
/// `mdot sqrt(R T0) / (p0 choked_flow_parameter(k))`, in m^2.
///
/// # Usage
///
/// Inputs: `mdot` in kg/s (> 0), `p0` in Pa (> 0), `t0` in K (> 0), `k` (> 1), `r` in J/(kg K) (> 0).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"mdot"`, `"p0"`, `"t0"`, `"gamma"`, `"r"`.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::throat_area_for_mass_flow;
/// let a = throat_area_for_mass_flow(2.333355315510635_f64, 1e6, 300.0, 1.4, 287.05).unwrap();
/// assert!((a - 0.001).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`choked_mass_flow`]: the inverse.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/nozzle.md#throat_area_for_mass_flow`.
pub fn throat_area_for_mass_flow<T: Float>(mdot: T, p0: T, t0: T, k: T, r: T) -> Result<T, Error> {
    check_positive("mdot", mdot)?;
    check_positive("p0", p0)?;
    check_positive("t0", t0)?;
    check_k_r(k, r)?;
    value(mdot * (r * t0).sqrt() / (p0 * flow_param(k, T::ONE)))
}

/// Use this to get the pressure ratio `p*/p0` at which a nozzle chokes.
///
/// `(2/(k + 1))^(k/(k - 1))`.
///
/// # Usage
///
/// Input (no unit): `k` finite and > 1. For air (k = 1.4) the result is 0.5283.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `k` is not finite or not greater than 1.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::critical_pressure_ratio;
/// let c = critical_pressure_ratio(1.4_f64).unwrap();
/// assert!((c - 0.5282817877171742).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`discharge_mass_flow`]: uses it as the choking limit.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/nozzle.md#critical_pressure_ratio`.
pub fn critical_pressure_ratio<T: Float>(k: T) -> Result<T, Error> {
    check_gamma(k)?;
    // 2/(k+1) = 1 - (k-1)/(k+1): ln_1p keeps the small difference, so the large exponent
    // k/(k-1) does not amplify a rounding of the base.
    let d = k - T::ONE;
    value(((k / d) * (-(d / (k + T::ONE))).ln_1p()).exp())
}

/// Use this to get the mass flow of a convergent nozzle or an orifice from the back pressure.
///
/// Choked (Mach 1 at the exit) when `back_pressure/p0` is at most [`critical_pressure_ratio`];
/// else the exit Mach number is `sqrt(2/(k - 1) ((pb/p0)^(-(k - 1)/k) - 1))`. The result is
/// multiplied by `discharge_coefficient` (1 for the ideal nozzle; the crate gives no table of
/// coefficients). Returns `(mdot in kg/s, choked)`.
///
/// # Usage
///
/// Inputs: `area` in m^2, `p0` and `back_pressure` in Pa (`0 < back_pressure <= p0`), `t0` in K,
/// `k` (> 1), `r` in J/(kg K), `discharge_coefficient` (> 0).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"area"`, `"p0"`, `"t0"`, `"back_pressure"` (not positive or above
///   `p0`), `"gamma"`, `"r"`, `"discharge_coefficient"`.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::discharge_mass_flow;
/// let (m, choked) = discharge_mass_flow(0.001_f64, 1e6, 300.0, 0.8e6, 1.4, 287.05, 1.0).unwrap();
/// assert!(!choked && (m - 1.910561223890074).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`discharge_mass_flow_u`]: with uncertainty.
/// - [`choked_mass_flow`]: the choked value.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/nozzle.md#discharge_mass_flow`.
/// - Gap: no source read for the method; numeric solution or derivation not written.
pub fn discharge_mass_flow<T: Float>(
    area: T,
    p0: T,
    t0: T,
    back_pressure: T,
    k: T,
    r: T,
    discharge_coefficient: T,
) -> Result<(T, bool), Error> {
    check_positive("area", area)?;
    check_positive("p0", p0)?;
    check_positive("t0", t0)?;
    check_positive("back_pressure", back_pressure)?;
    if back_pressure > p0 {
        return Err(Error::InvalidInput {
            name: "back_pressure",
            reason: "must be at most p0",
        });
    }
    check_k_r(k, r)?;
    check_positive("discharge_coefficient", discharge_coefficient)?;
    let x = back_pressure / p0;
    let choked = x <= critical_pressure_ratio(k)?;
    let mach = if choked {
        T::ONE
    } else {
        let e = -(k - T::ONE) / k;
        (T::TWO / (k - T::ONE) * (e * x.ln()).exp_m1()).sqrt()
    };
    let m = mass_flow(area, mach, p0, t0, k, r)? * discharge_coefficient;
    Ok((value(m)?, choked))
}

/// The p/p0 of the isentropic flow at a Mach number.
fn static_ratio<T: Float>(k: T, mach: T) -> Result<T, Error> {
    Ok(T::ONE / isentropic_pressure_ratio(k, mach)?)
}

/// Use this to get the three characteristic exit pressure ratios `p/p0` of a
/// convergent-divergent nozzle.
///
/// With `area_ratio` = exit area / throat area, returns `(r1, r2, r3)`: `r1` the subsonic
/// solution of the area relation (choked throat, subsonic exit), `r3` the supersonic solution
/// (design point) and `r2 = r3 (1 + 2k/(k + 1) (M3^2 - 1))`, the back pressure for a normal shock
/// in the exit plane.
///
/// # Usage
///
/// Inputs (no unit): `area_ratio` finite and >= 1; `k` finite and > 1. At area ratio 1 the three
/// values are the critical pressure ratio.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"area_ratio"`, `"gamma"`.
/// - [`Error::NoValue`] / [`Error::NoConvergence`]: from the inverse area relation.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::nozzle_pressure_ratios;
/// let (r1, r2, r3) = nozzle_pressure_ratios(2.0_f64, 1.4).unwrap();
/// assert!((r1 - 0.9371625024322058).abs() < 1e-10);
/// assert!((r2 - 0.5134007279957166).abs() < 1e-10);
/// assert!((r3 - 0.09393264573284497).abs() < 1e-10);
/// ```
///
/// # See also
///
/// - [`nozzle_regime`]: classifies a back pressure with them.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/nozzle.md#nozzle_pressure_ratios`.
/// - Gap: no source read for the method; numeric solution or derivation not written.
pub fn nozzle_pressure_ratios<T: Float>(area_ratio: T, k: T) -> Result<(T, T, T), Error> {
    check_area_ratio(area_ratio)?;
    check_gamma(k)?;
    let m1 = isentropic_mach_from_area_ratio(k, area_ratio, Regime::Subsonic)?;
    let m3 = isentropic_mach_from_area_ratio(k, area_ratio, Regime::Supersonic)?;
    let r1 = static_ratio(k, m1)?;
    let r3 = static_ratio(k, m3)?;
    let r2 = r3 * (T::ONE + T::TWO * k / (k + T::ONE) * (m3 * m3 - T::ONE));
    Ok((value(r1)?, value(r2)?, value(r3)?))
}

fn check_area_ratio<T: Float>(area_ratio: T) -> Result<(), Error> {
    if area_ratio.is_finite() && area_ratio >= T::ONE {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "area_ratio",
            reason: "must be finite and at least 1",
        })
    }
}

fn check_back_ratio<T: Float>(x: T) -> Result<(), Error> {
    if x.is_finite() && x > T::ZERO && x <= T::ONE {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "back_pressure_ratio",
            reason: "must be finite, greater than 0 and at most 1",
        })
    }
}

/// Use this to find how a convergent-divergent nozzle runs at a given back pressure.
///
/// With `(r1, r2, r3)` of [`nozzle_pressure_ratios`] and `ratio = pb/p0`: `ratio > r1`:
/// [`NozzleRegime::Subsonic`]; `r1 >= ratio > r2`: `ShockInside`; `r2 >= ratio > r3`:
/// `Overexpanded`; `ratio` equal to `r3` within 1e-9 relative: `Design`; below: `Underexpanded`.
/// (The type is `NozzleRegime`, not `Regime`: the crate `Regime` is the branch choice of the
/// inverse functions and is not changed.)
///
/// # Usage
///
/// Inputs (no unit): `area_ratio` >= 1; `back_pressure_ratio` in (0, 1]; `k` > 1.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"area_ratio"`, `"back_pressure_ratio"`, `"gamma"`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::{nozzle_regime, NozzleRegime};
/// assert_eq!(nozzle_regime(2.0_f64, 0.7, 1.4).unwrap(), NozzleRegime::ShockInside);
/// ```
///
/// # See also
///
/// - [`nozzle_pressure_ratios`]: the limits.
/// - [`nozzle_shock_location`]: for `ShockInside`.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/nozzle.md#nozzle_regime`.
/// - Gap: no source read for the method; numeric solution or derivation not written.
pub fn nozzle_regime<T: Float>(
    area_ratio: T,
    back_pressure_ratio: T,
    k: T,
) -> Result<NozzleRegime, Error> {
    check_area_ratio(area_ratio)?;
    check_back_ratio(back_pressure_ratio)?;
    check_gamma(k)?;
    let (r1, r2, r3) = nozzle_pressure_ratios(area_ratio, k)?;
    let x = back_pressure_ratio;
    Ok(if x > r1 {
        NozzleRegime::Subsonic
    } else if x > r2 {
        NozzleRegime::ShockInside
    } else if (x - r3).abs() <= T::from_f64(1e-9) * r3 {
        NozzleRegime::Design
    } else if x > r3 {
        NozzleRegime::Overexpanded
    } else {
        NozzleRegime::Underexpanded
    })
}

/// Use this to find the normal shock inside the divergent part of a choked nozzle.
///
/// Returns `(shock_mach, shock_area_ratio, exit_mach, total_pressure_ratio)` for the regime
/// `ShockInside`. The exit Mach number `Me` is the subsonic root of
/// `F(Me)/(p/p0)(Me) = F* / (area_ratio * back_pressure_ratio)` with `F` the
/// [`mass_flow_parameter`]; the total pressure ratio across the shock is
/// `F* / (area_ratio F(Me))`; the shock Mach number is the inverse of the total-pressure-ratio
/// function of the normal shock; the shock area ratio is `A/A*` at that Mach number.
///
/// # Usage
///
/// Inputs (no unit): `area_ratio` >= 1; `back_pressure_ratio` in (0, 1]; `k` > 1. Tolerance of
/// the documented checks: 1e-11 relative (1e-8 within 1e-6 of a regime limit).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"area_ratio"`, `"back_pressure_ratio"`, `"gamma"`.
/// - [`Error::NoValue`]: the regime is not `ShockInside`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::nozzle_shock_location;
/// let (ms, _as, me, pt) = nozzle_shock_location(2.0_f64, 0.7, 1.4).unwrap();
/// assert!((ms - 1.8627125267658449).abs() < 1e-9 && (me - 0.40668808709386084).abs() < 1e-9);
/// assert!((pt - 0.7844503589976806).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`nozzle_regime`]: tells whether the shock is inside.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/nozzle.md#nozzle_shock_location`.
/// - Gap: no source read for the method; numeric solution or derivation not written.
pub fn nozzle_shock_location<T: Float>(
    area_ratio: T,
    back_pressure_ratio: T,
    k: T,
) -> Result<(T, T, T, T), Error> {
    if nozzle_regime(area_ratio, back_pressure_ratio, k)? != NozzleRegime::ShockInside {
        return Err(Error::NoValue {
            reason: "the nozzle regime is not ShockInside",
        });
    }
    let fstar = flow_param(k, T::ONE);
    let target = fstar / (area_ratio * back_pressure_ratio);
    let me = solve_monotone(
        |m| Ok(flow_param(k, m) / static_ratio(k, m)?),
        T::HALF,
        T::ONE,
        Grow::Down,
        target,
    )?;
    let pt = (fstar / (area_ratio * flow_param(k, me))).min(T::ONE);
    let ms = normal_shock_mach_from_total_pressure_ratio(k, pt)?;
    let a_s = isentropic_area_ratio(k, ms)?;
    Ok((value(ms)?, value(a_s)?, value(me)?, value(pt)?))
}

/// Use this to get the thrust coefficient `C_F = F/(p0 A*)` of a nozzle with the supersonic
/// design solution.
///
/// `F* Me sqrt(k) (1 + (k - 1)/2 Me^2)^(-1/2) + (pe/p0 - pa/p0) area_ratio`, with `Me` and `pe/p0`
/// of the supersonic solution of the area relation. Valid for the regimes `Design` and
/// `Underexpanded`, and for `Overexpanded` without flow separation (the function does not check
/// for separation).
///
/// # Usage
///
/// Inputs (no unit): `area_ratio` >= 1; `ambient_pressure_ratio` = `pa/p0` >= 0 (0 is vacuum);
/// `k` > 1.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"area_ratio"`, `"ambient_pressure_ratio"`, `"gamma"`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::thrust_coefficient;
/// let c = thrust_coefficient(2.0_f64, 0.0, 1.4).unwrap();
/// assert!((c - 1.4576000969485472).abs() < 1e-10);
/// ```
///
/// # See also
///
/// - [`thrust`]: the force.
/// - [`specific_impulse`]: from the coefficient.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/nozzle.md#thrust_coefficient`.
/// - Gap: no source read for the method; numeric solution or derivation not written.
pub fn thrust_coefficient<T: Float>(
    area_ratio: T,
    ambient_pressure_ratio: T,
    k: T,
) -> Result<T, Error> {
    check_area_ratio(area_ratio)?;
    crate::error::check_non_negative("ambient_pressure_ratio", ambient_pressure_ratio)?;
    check_gamma(k)?;
    let me = isentropic_mach_from_area_ratio(k, area_ratio, Regime::Supersonic)?;
    let pe = static_ratio(k, me)?;
    let q = (k - T::ONE) * T::HALF * me * me;
    let momentum = flow_param(k, T::ONE) * me * k.sqrt() / (T::ONE + q).sqrt();
    value(momentum + (pe - ambient_pressure_ratio) * area_ratio)
}

/// Use this to get the thrust in newtons.
///
/// `C_F p0 A*`.
///
/// # Usage
///
/// Inputs: `throat_area` in m^2 (> 0), `p0` in Pa (> 0), `coefficient` (finite; see
/// [`thrust_coefficient`]).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"area"`, `"p0"`, `"coefficient"`.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::thrust;
/// assert_eq!(thrust(0.001_f64, 1e6, 1.5).unwrap(), 1500.0);
/// ```
///
/// # See also
///
/// - [`thrust_u`]: with uncertainty.
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/nozzle.md#thrust`.
pub fn thrust<T: Float>(throat_area: T, p0: T, coefficient: T) -> Result<T, Error> {
    check_positive("area", throat_area)?;
    check_positive("p0", p0)?;
    if !coefficient.is_finite() {
        return Err(Error::InvalidInput {
            name: "coefficient",
            reason: "must be finite",
        });
    }
    value(coefficient * p0 * throat_area)
}

/// Use this to get the characteristic velocity `c*` in m/s.
///
/// `sqrt(R T0) / choked_flow_parameter(k)`.
///
/// # Usage
///
/// Inputs: `t0` in K (> 0), `k` (> 1), `r` in J/(kg K) (> 0).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"t0"`, `"gamma"`, `"r"`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::characteristic_velocity;
/// let c = characteristic_velocity(3000.0_f64, 1.2, 400.0).unwrap();
/// assert!((c - 1689.1171380665114).abs() < 1e-8);
/// ```
///
/// # See also
///
/// - [`specific_impulse`]: uses it.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/nozzle.md#characteristic_velocity`.
pub fn characteristic_velocity<T: Float>(t0: T, k: T, r: T) -> Result<T, Error> {
    check_positive("t0", t0)?;
    check_k_r(k, r)?;
    value((r * t0).sqrt() / flow_param(k, T::ONE))
}

/// Use this to get the specific impulse in seconds.
///
/// `C_F c* / g0` with `g0 = 9.80665 m/s^2` (exact by definition). These are perfect-gas relations;
/// for chemistry use the crate `ricemath-combustion`.
///
/// # Usage
///
/// Inputs: `thrust_coefficient` (finite), `characteristic_velocity` in m/s (> 0).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"thrust_coefficient"`, `"characteristic_velocity"`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::specific_impulse;
/// let i = specific_impulse(1.5_f64, 1500.0).unwrap();
/// assert!((i - 1.5 * 1500.0 / 9.80665).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`thrust_coefficient`], [`characteristic_velocity`]: the inputs.
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/nozzle.md#specific_impulse`.
pub fn specific_impulse<T: Float>(
    thrust_coefficient: T,
    characteristic_velocity: T,
) -> Result<T, Error> {
    if !thrust_coefficient.is_finite() {
        return Err(Error::InvalidInput {
            name: "thrust_coefficient",
            reason: "must be finite",
        });
    }
    check_positive("characteristic_velocity", characteristic_velocity)?;
    value(thrust_coefficient * characteristic_velocity / T::from_f64(G0))
}

fn finish_u<T: Float, const N: usize>(
    value: T,
    grad: [f64; N],
    inputs: [Measured<T>; N],
    names: [&'static str; N],
) -> Result<Uncertain<T>, UncertainError> {
    let v = inputs.map(|m| m.value());
    let s = inputs.map(|m| m.std_dev());
    Ok(finish(value, grad, v, s, None, names, [Some((0.0, true)); N])?.output)
}

/// The uncertain form of [`choked_mass_flow`], with a discharge coefficient `cd`: the mass flow
/// `cd * choked_mass_flow` with standard deviations of area, `p0`, `t0`, `cd` and `r`.
///
/// `(u/mdot)^2 = (uA/A)^2 + (up0/p0)^2 + (uT0/(2 T0))^2 + (ucd/cd)^2 + (uR/(2R))^2`; `k` is exact.
///
/// # Usage
///
/// As [`choked_mass_flow`]; `cd` > 0. Correlations are not given (inputs are independent).
///
/// # Errors
///
/// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::choked_mass_flow_u;
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, u: f64| Measured::new(v, u).unwrap();
/// let r = choked_mass_flow_u(m(0.001, 1e-5), m(1e6, 1e4), m(300.0, 3.0), m(1.0, 0.01), 1.4, m(287.05, 0.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`choked_mass_flow`]: the plain form.
///
/// # References
///
/// - Same method as `choked_mass_flow`.
pub fn choked_mass_flow_u<T: Float>(
    throat_area: Measured<T>,
    p0: Measured<T>,
    t0: Measured<T>,
    discharge_coefficient: Measured<T>,
    k: T,
    r: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    check_positive("discharge_coefficient", discharge_coefficient.value())?;
    let (a, p, t, cd, rv) = (
        throat_area.value(),
        p0.value(),
        t0.value(),
        discharge_coefficient.value(),
        r.value(),
    );
    let m = choked_mass_flow(a, p, t, k, rv)? * cd;
    let md = value(m)?.to_f64();
    let grad = [
        md / a.to_f64(),
        md / p.to_f64(),
        -md / (2.0 * t.to_f64()),
        md / cd.to_f64(),
        -md / (2.0 * rv.to_f64()),
    ];
    finish_u(
        value(m)?,
        grad,
        [throat_area, p0, t0, discharge_coefficient, r],
        ["area", "p0", "t0", "discharge_coefficient", "r"],
    )
}

/// The uncertain form of [`discharge_mass_flow`] (the mass flow only): inputs area, `p0`, `t0`,
/// discharge coefficient and `r` with standard deviations; `back_pressure` and `k` are exact.
///
/// Choked: as [`choked_mass_flow_u`]. Subsonic: the derivative of `F(x)`, `x = pb/p0`, with
/// `F = sqrt(2k/(k - 1)) sqrt(x^(2/k) - x^((k + 1)/k))`; then `d/dp0 = cd A (F - x F')/sqrt(R T0)`.
/// At the choking limit `F'(x) = 0`, so the first derivative with respect to the back pressure is
/// continuous; the second derivative has a jump.
///
/// # Usage
///
/// As [`discharge_mass_flow`].
///
/// # Errors
///
/// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::discharge_mass_flow_u;
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, u: f64| Measured::new(v, u).unwrap();
/// let r = discharge_mass_flow_u(m(0.001, 1e-5), m(1e6, 1e4), m(300.0, 3.0), 0.8e6, 1.4, m(287.05, 0.0), m(1.0, 0.01)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`discharge_mass_flow`]: the plain form.
///
/// # References
///
/// - Same method as `discharge_mass_flow`.
/// - Gap: no source read for the method; numeric solution or derivation not written.
pub fn discharge_mass_flow_u<T: Float>(
    area: Measured<T>,
    p0: Measured<T>,
    t0: Measured<T>,
    back_pressure: T,
    k: T,
    r: Measured<T>,
    discharge_coefficient: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (a, p, t, rv, cd) = (
        area.value(),
        p0.value(),
        t0.value(),
        r.value(),
        discharge_coefficient.value(),
    );
    let (m, choked) = discharge_mass_flow(a, p, t, back_pressure, k, rv, cd)?;
    let md = m.to_f64();
    let (a64, p64, t64, r64, c64) = (a.to_f64(), p.to_f64(), t.to_f64(), rv.to_f64(), cd.to_f64());
    let pre = c64 * a64 / Float::sqrt(r64 * t64);
    let (df_dp0, _) = if choked {
        (pre * flow_param(k.to_f64(), 1.0), 0.0)
    } else {
        let (k64, x) = (k.to_f64(), back_pressure.to_f64() / p64);
        let c = Float::sqrt(2.0 * k64 / (k64 - 1.0));
        let (u, v) = (
            Float::exp(2.0 / k64 * Float::ln(x)),
            Float::exp((k64 + 1.0) / k64 * Float::ln(x)),
        );
        let f = c * Float::sqrt(u - v);
        let fp = c * (2.0 / k64 * u / x - (k64 + 1.0) / k64 * v / x) / (2.0 * Float::sqrt(u - v));
        (pre * (f - x * fp), pre * fp)
    };
    let grad = [
        md / a64,
        df_dp0,
        -md / (2.0 * t64),
        -md / (2.0 * r64),
        md / c64,
    ];
    finish_u(
        m,
        grad,
        [area, p0, t0, r, discharge_coefficient],
        ["area", "p0", "t0", "r", "discharge_coefficient"],
    )
}

/// The uncertain form of [`thrust`]: `C_F p0 A*` with standard deviations of all three inputs.
///
/// # Usage
///
/// As [`thrust`]. The relative variance is the sum of the three squared relative deviations.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::nozzle::thrust_u;
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = |v: f64, u: f64| Measured::new(v, u).unwrap();
/// let r = thrust_u(m(0.001, 1e-5), m(1e6, 1e4), m(1.5, 0.0)).unwrap();
/// assert!((r.std_dev - 1500.0 * 2f64.sqrt() * 0.01).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`thrust`]: the plain form.
///
/// # References
///
/// - Same method as `thrust`.
pub fn thrust_u<T: Float>(
    throat_area: Measured<T>,
    p0: Measured<T>,
    coefficient: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (a, p, c) = (throat_area.value(), p0.value(), coefficient.value());
    let f = thrust(a, p, c)?;
    let (a64, p64, c64) = (a.to_f64(), p.to_f64(), c.to_f64());
    finish_u(
        f,
        [p64 * c64, a64 * c64, a64 * p64],
        [throat_area, p0, coefficient],
        ["area", "p0", "coefficient"],
    )
}

#[rustfmt::skip]
#[path = "generated/nozzle.rs"]
mod forms;
pub use forms::*;

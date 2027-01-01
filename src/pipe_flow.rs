//! Compressible gas flow through a long pipe of constant diameter with wall friction: the
//! isothermal flow and the adiabatic flow (Fanno flow), with the pressures given and the mass
//! flux asked, or the reverse.
//!
//! The specification is in `spec/pipe_flow.yaml`; the tests are in
//! `tests/pipe_flow.rs`, reference values from `tools/oracle/gen_pipe_flow.py`.
//!
//! Public functions:
//!
//! ```text
//! pub fn isothermal_choke_pressure_ratio<T: Float>(loss: T) -> Result<T, Error>
//! pub fn isothermal_mass_flux<T: Float>(p1, p2, temperature, gas_constant, friction_factor, length, diameter) -> Result<IsothermalFlow<T>, Error>
//! pub fn isothermal_outlet_pressure<T: Float>(p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter) -> Result<T, Error>
//! pub fn isothermal_inlet_pressure<T: Float>(p2, mass_flux, temperature, gas_constant, friction_factor, length, diameter) -> Result<T, Error>
//! pub fn adiabatic_mass_flux<T: Float>(gamma, p1, t1, p2, gas_constant, loss) -> Result<AdiabaticFlow<T>, Error>
//! pub fn volumetric_flow_at_reference<T: Float>(mass_flow, gas_constant, reference_pressure, reference_temperature) -> Result<T, Error>
//! ```
//!
//! Units (SI): pressure in Pa, temperature in K, gas constant `R` in J/(kg K), length and
//! diameter in m, mass flux `G` in kg/(m^2 s), mass flow in kg/s. The friction factor `f` is
//! the **Darcy** factor (4 times the Fanning factor). The friction parameter of
//! [`fanno_friction_parameter`] is `4 f_Fanning L* / D`,
//! which equals `f_Darcy L* / D`. The loss number is `N = f L / D`; a loss coefficient `K` of
//! fittings can be added to it by the caller (pass an equivalent `f` or `L`).
//!
//! # Method
//!
//! Isothermal flow of an ideal gas at temperature `T`, from the momentum balance
//! `dp + rho u du + f rho u^2 dx / (2 D) = 0` with `rho = p / (R T)`:
//!
//! ```text
//! G^2 = (p1^2 - p2^2) / (R T (N + 2 ln(p1 / p2)))
//! ```
//!
//! For a given `p1` the flux has its maximum where `dG/dp2 = 0`, that is `u2 = sqrt(R T)`, or
//! `p2* = G sqrt(R T)` (Mach number `1 / sqrt(k)`). With `r = p1 / p2*` the ratio solves
//! `N + 2 ln r = r^2 - 1` (bisection in `s = r - 1`, `s (s + 2) - 2 ln(1 + s) = N`, bracket
//! `[0, sqrt(N)]`). Below `p2*` the flow stays at the maximum `G = p2* / sqrt(R T)`.
//!
//! Adiabatic flow: with `F` the friction parameter and `P` the pressure ratio `p/p*` of the
//! Fanno flow, state 1 at Mach `M1` and state 2 at Mach `M2` satisfy `N = F(M1) - F(M2)` and
//! `p2 / p1 = P(M2) / P(M1)`. The Mach number `M1` is found by bisection in `(0, Mc]`, where
//! `F(Mc) = N` is the choked inlet Mach number; then `G = p1 M1 sqrt(k / (R T1))` and
//! `T2 / T1 = T(M2) / T(M1)` with the temperature ratio of the crate. Only the subsonic
//! branch is solved.
//!
//! # Left out
//!
//! Height change, real gas behaviour (compressibility factor, variable `k`), entrance and exit
//! losses and fittings (add them to `N`), heat exchange other than the two limits, supersonic
//! adiabatic flow, and correlated `_propagate` forms. Independent `_u` forms are re-exported
//! below. The work needs no
//! caller memory: each solve is a bisection with fixed variables.

pub use crate::uncertain_rest::{
    adiabatic_mass_flux_u, isothermal_choke_pressure_ratio_u, isothermal_inlet_pressure_u,
    isothermal_mass_flux_u, isothermal_outlet_pressure_u, volumetric_flow_at_reference_u,
};

use crate::error::{Error, check_gamma, check_non_negative, check_positive, value};
use crate::fanno::fanno_friction_parameter;
use crate::fanno::{fanno_pressure_ratio, fanno_temperature_ratio};
use crate::fanno_inverse::fanno_mach_from_friction_parameter;
use crate::float::Float;
use crate::regime::Regime;

/// The result of an isothermal pipe calculation from `p1` and `p2`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IsothermalFlow<T> {
    /// The mass flux `G` in kg/(m^2 s).
    pub mass_flux: T,
    /// The outlet pressure of the flow in Pa: `p2`, or `p2*` when the flow is choked.
    pub outlet_pressure: T,
    /// True when `p2` is below `p2*`: the flow stays at its maximum for this `p1`.
    pub choked: bool,
}

/// The result of an adiabatic pipe calculation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdiabaticFlow<T> {
    /// The mass flux `G` in kg/(m^2 s).
    pub mass_flux: T,
    /// The Mach number at the inlet (state 1).
    pub mach1: T,
    /// The Mach number at the outlet (1 when choked).
    pub mach2: T,
    /// The static temperature at the outlet in K.
    pub temperature2: T,
    /// The outlet pressure in Pa: `p2`, or the choked outlet pressure when `choked`.
    pub outlet_pressure: T,
    /// True when `p2` is at or below the pressure at which `M2 = 1`.
    pub choked: bool,
}

/// Bisection of a function whose sign differs at the two ends; `lo_negative` is the sign at
/// `lo`. The ends are not evaluated.
fn bisect<T: Float, F: Fn(T) -> Result<T, Error>>(
    f: F,
    mut lo: T,
    mut hi: T,
    lo_negative: bool,
) -> Result<T, Error> {
    for _ in 0..400 {
        let mid = lo + (hi - lo) * T::HALF;
        if mid <= lo || mid >= hi {
            break;
        }
        if (f(mid)? < T::ZERO) == lo_negative {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(lo + (hi - lo) * T::HALF)
}

/// The loss number `N = f L / D` after the input checks.
fn loss_number<T: Float>(friction_factor: T, length: T, diameter: T) -> Result<T, Error> {
    check_positive("friction_factor", friction_factor)?;
    check_positive("length", length)?;
    check_positive("diameter", diameter)?;
    value(friction_factor * length / diameter)
}

/// `s = r - 1` of the choke ratio for the loss number `n >= 0`.
fn choke_s<T: Float>(n: T) -> T {
    if n == T::ZERO {
        return T::ZERO;
    }
    let f = |s: T| Ok(s * (s + T::TWO) - T::TWO * s.ln_1p() - n);
    // The closure cannot fail, so the result is always Ok.
    bisect(f, T::ZERO, n.sqrt(), true).unwrap_or(T::ZERO)
}

/// Use this to find the pressure ratio `p1 / p2*` at which isothermal pipe flow chokes.
///
/// Solves `N + 2 ln r = r^2 - 1` for `r = p1 / p2*`, where `N = f L / D` is the loss number
/// (the Darcy friction factor `f` times the length over the diameter, no unit). `N = 0` gives
/// 1. Input: `loss` finite and at least 0.
///
/// # Usage
///
/// Use it to see how far the pressure can fall along the pipe before the flow stops rising.
/// `loss` has no unit; add the loss coefficient `K` of fittings to `f L / D`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"loss"`: `loss` is not finite or is negative.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipe_flow::isothermal_choke_pressure_ratio;
/// assert_eq!(isothermal_choke_pressure_ratio(0.0_f64), Ok(1.0));
/// let r = isothermal_choke_pressure_ratio(40.0_f64).unwrap();
/// assert!((r * r - 1.0 - 2.0 * r.ln() - 40.0).abs() < 1e-10);
/// ```
///
/// # See also
///
/// - [`isothermal_mass_flux`]: the flux and the `choked` flag that use this ratio.
/// - [`isothermal_outlet_pressure`]: the outlet pressure for a given flux.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/pipe_flow.md#isothermal_choke_pressure_ratio`.
pub fn isothermal_choke_pressure_ratio<T: Float>(loss: T) -> Result<T, Error> {
    check_non_negative("loss", loss)?;
    value(T::ONE + choke_s(loss))
}

/// Checks the arguments shared by the isothermal functions.
fn check_iso<T: Float>(temperature: T, gas_constant: T) -> Result<(), Error> {
    check_positive("temperature", temperature)?;
    check_positive("gas_constant", gas_constant)
}

/// Use this to find the mass flux of gas in a long pipe at constant temperature from the two end pressures.
///
/// Ideal gas, Darcy friction factor `f` (4 times the Fanning factor), pipe length `L` and inner
/// diameter `D`. `G^2 = (p1^2 - p2^2) / (R T (f L / D + 2 ln(p1 / p2)))`. When `p2` is below
/// `p2* = p1 / r` (see [`isothermal_choke_pressure_ratio`]) the flow is choked: the flux stays
/// at its maximum `p2* / sqrt(R T)`, `choked` is true and `outlet_pressure` is `p2*`.
///
/// # Usage
///
/// Units: `p1`, `p2` in Pa (`0 < p2 <= p1`), `temperature` in K, `gas_constant` in J/(kg K),
/// `friction_factor` (Darcy, no unit), `length` and `diameter` in m; all must be finite and
/// greater than 0. The flux is in kg/(m^2 s). Height, real gas, entrance and fittings are not
/// included; add a loss coefficient `K` to `f L / D` by raising `friction_factor` or `length`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] with the name of the argument that is not finite and greater than 0,
///   or `"p2"` when `p2 > p1`.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipe_flow::isothermal_mass_flux;
/// // Air at 300 K, 5 bar to 4.5 bar in 100 m of 50 mm pipe, Darcy f = 0.02.
/// let r = isothermal_mass_flux(5.0e5_f64, 4.5e5, 300.0, 287.05, 0.02, 100.0, 0.05).unwrap();
/// assert!(!r.choked);
/// assert!((r.mass_flux - 117.12).abs() < 0.05);
/// ```
///
/// # See also
///
/// - [`isothermal_outlet_pressure`] and [`isothermal_inlet_pressure`]: the inverse questions.
/// - [`adiabatic_mass_flux`]: the same pipe without heat exchange.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/pipe_flow.md#isothermal_mass_flux`.
pub fn isothermal_mass_flux<T: Float>(
    p1: T,
    p2: T,
    temperature: T,
    gas_constant: T,
    friction_factor: T,
    length: T,
    diameter: T,
) -> Result<IsothermalFlow<T>, Error> {
    check_positive("p1", p1)?;
    check_positive("p2", p2)?;
    if p2 > p1 {
        return Err(Error::InvalidInput {
            name: "p2",
            reason: "must not exceed p1",
        });
    }
    check_iso(temperature, gas_constant)?;
    let n = loss_number(friction_factor, length, diameter)?;
    let rt = gas_constant * temperature;
    let p2_star = p1 / (T::ONE + choke_s(n));
    if p2 < p2_star {
        return Ok(IsothermalFlow {
            mass_flux: value(p2_star / rt.sqrt())?,
            outlet_pressure: p2_star,
            choked: true,
        });
    }
    let g = if p2 == p1 {
        T::ZERO
    } else {
        let ln_r = ((p1 - p2) / p2).ln_1p();
        ((p1 - p2) * (p1 + p2) / (rt * (n + T::TWO * ln_r))).sqrt()
    };
    Ok(IsothermalFlow {
        mass_flux: value(g)?,
        outlet_pressure: p2,
        choked: false,
    })
}

/// Use this to find the outlet pressure of gas in a long pipe at constant temperature from the inlet pressure and the mass flux.
///
/// The inverse of [`isothermal_mass_flux`] on its unchoked branch, Darcy friction factor `f`:
/// finds `p2` with `G^2 R T (f L / D + 2 ln(p1 / p2)) = p1^2 - p2^2` and `p2 >= p2*`.
///
/// # Usage
///
/// Units as in [`isothermal_mass_flux`]; `mass_flux` in kg/(m^2 s), finite and at least 0
/// (0 gives `p1`).
///
/// # Errors
///
/// - [`Error::InvalidInput`] with the name of the argument that is not valid.
/// - [`Error::NoValue`]: `mass_flux` is above the maximum flux for this `p1`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipe_flow::{isothermal_mass_flux, isothermal_outlet_pressure};
/// let r = isothermal_mass_flux(5.0e5_f64, 4.5e5, 300.0, 287.05, 0.02, 100.0, 0.05).unwrap();
/// let p2 = isothermal_outlet_pressure(5.0e5_f64, r.mass_flux, 300.0, 287.05, 0.02, 100.0, 0.05).unwrap();
/// assert!((p2 - 4.5e5).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - [`isothermal_mass_flux`]: the forward function.
/// - [`isothermal_inlet_pressure`]: the inlet pressure from the outlet pressure.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/pipe_flow.md#isothermal_outlet_pressure`.
pub fn isothermal_outlet_pressure<T: Float>(
    p1: T,
    mass_flux: T,
    temperature: T,
    gas_constant: T,
    friction_factor: T,
    length: T,
    diameter: T,
) -> Result<T, Error> {
    check_positive("p1", p1)?;
    check_non_negative("mass_flux", mass_flux)?;
    check_iso(temperature, gas_constant)?;
    let n = loss_number(friction_factor, length, diameter)?;
    let rt = gas_constant * temperature;
    let x_star = T::ONE / (T::ONE + choke_s(n));
    let b = mass_flux * mass_flux * rt / (p1 * p1);
    if mass_flux == T::ZERO {
        return Ok(p1);
    }
    if b > x_star * x_star {
        return Err(Error::NoValue {
            reason: "the mass flux is above the choked maximum for this inlet pressure",
        });
    }
    // psi(x) = 1 - x^2 - b (N - 2 ln x) is >= 0 at x* and < 0 at 1.
    let psi = |x: T| Ok((T::ONE - x) * (T::ONE + x) - b * (n - T::TWO * x.ln()));
    value(p1 * bisect(psi, x_star, T::ONE, false)?)
}

/// Use this to find the inlet pressure of gas in a long pipe at constant temperature from the outlet pressure and the mass flux.
///
/// The inverse of [`isothermal_mass_flux`] for `p1`, Darcy friction factor `f`: finds `p1 >= p2`
/// with `G^2 R T (f L / D + 2 ln(p1 / p2)) = p1^2 - p2^2`.
///
/// # Usage
///
/// Units as in [`isothermal_mass_flux`]. The outlet velocity `G R T / p2` must not exceed
/// `sqrt(R T)` (`p2 >= G sqrt(R T)`).
///
/// # Errors
///
/// - [`Error::InvalidInput`] with the name of the argument that is not valid.
/// - [`Error::NoValue`]: the outlet velocity would be above `sqrt(R T)`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipe_flow::isothermal_inlet_pressure;
/// let p1 = isothermal_inlet_pressure(4.5e5_f64, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05).unwrap();
/// assert!((p1 - 5.0e5).abs() < 500.0);
/// ```
///
/// # See also
///
/// - [`isothermal_mass_flux`]: the forward function.
/// - [`isothermal_outlet_pressure`]: the outlet pressure from the inlet pressure.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/pipe_flow.md#isothermal_inlet_pressure`.
pub fn isothermal_inlet_pressure<T: Float>(
    p2: T,
    mass_flux: T,
    temperature: T,
    gas_constant: T,
    friction_factor: T,
    length: T,
    diameter: T,
) -> Result<T, Error> {
    check_positive("p2", p2)?;
    check_non_negative("mass_flux", mass_flux)?;
    check_iso(temperature, gas_constant)?;
    let n = loss_number(friction_factor, length, diameter)?;
    let rt = gas_constant * temperature;
    let a = mass_flux * mass_flux * rt / (p2 * p2);
    if mass_flux == T::ZERO {
        return Ok(p2);
    }
    if a > T::ONE {
        return Err(Error::NoValue {
            reason: "the outlet velocity would be above sqrt(R T)",
        });
    }
    let phi = |s: T| Ok(s * (s + T::TWO) - a * (n + T::TWO * s.ln_1p()));
    value(p2 * (T::ONE + bisect(phi, T::ZERO, (a * n).sqrt(), true)?))
}

/// Use this to find the mass flux of gas in a long insulated pipe from the pressures and the inlet temperature.
///
/// Adiabatic flow of an ideal gas (Fanno flow) with Darcy friction factor `f`. State 1 is the
/// static state in the pipe at `p1`, `t1`. The Mach number `M1` is found so that the Fanno line
/// with `f L / D` ends at `p2`: `f L / D = F(M1) - F(M2)`, `p2 / p1 = P(M2) / P(M1)` (the friction
/// parameter and pressure ratio of [`fanno_friction_parameter`]
/// and [`fanno_pressure_ratio`]). `G = p1 M1 sqrt(k / (R T1))`.
/// When `p2` is at or below the pressure at which `M2 = 1`, the flow is choked: `mach2` is 1,
/// `choked` is true and `M1` is the choked inlet Mach number. Only the subsonic branch is solved.
///
/// # Usage
///
/// Units: `gamma` (the heat capacity ratio `k`, no unit, greater than 1), `p1`, `p2` in Pa
/// (`0 < p2 <= p1`), `t1` in K, `gas_constant` in J/(kg K), `loss` = `f L / D` (Darcy `f`, no unit, greater
/// than 0; add the loss coefficient `K` of fittings to it). Height, real gas, entrance and fittings are not included.
///
/// # Errors
///
/// - [`Error::InvalidInput`] with the name of the argument that is not valid, or `"p2"` for `p2 > p1`.
/// - [`Error::NoValue`]: the result is not finite.
/// - [`Error::NoConvergence`]: an inner solve of the Fanno functions did not converge.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipe_flow::adiabatic_mass_flux;
/// // Air, 3 bar and 300 K at the inlet, 2.5 bar at the outlet, 20 m of 25 mm pipe, f = 0.02.
/// let r = adiabatic_mass_flux(1.4_f64, 3.0e5, 300.0, 2.5e5, 287.05, 0.02 * 20.0 / 0.025).unwrap();
/// assert!(!r.choked && r.mach1 < r.mach2 && r.mach2 < 1.0);
/// ```
///
/// # See also
///
/// - [`isothermal_mass_flux`]: the same pipe at constant temperature.
/// - [`fanno_friction_parameter`]: the friction parameter that this solve uses.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/pipe_flow.md#adiabatic_mass_flux`.
/// - Gap: uses the Fanno relations, for which no source was read.
pub fn adiabatic_mass_flux<T: Float>(
    gamma: T,
    p1: T,
    t1: T,
    p2: T,
    gas_constant: T,
    loss: T,
) -> Result<AdiabaticFlow<T>, Error> {
    check_gamma(gamma)?;
    check_positive("p1", p1)?;
    check_positive("t1", t1)?;
    check_positive("p2", p2)?;
    if p2 > p1 {
        return Err(Error::InvalidInput {
            name: "p2",
            reason: "must not exceed p1",
        });
    }
    check_positive("gas_constant", gas_constant)?;
    check_positive("loss", loss)?;
    let n = loss;
    let flux = |m1: T| p1 * m1 * (gamma / (gas_constant * t1)).sqrt();
    if p2 == p1 {
        return Ok(AdiabaticFlow {
            mass_flux: T::ZERO,
            mach1: T::ZERO,
            mach2: T::ZERO,
            temperature2: t1,
            outlet_pressure: p1,
            choked: false,
        });
    }
    let m_choke = fanno_mach_from_friction_parameter(gamma, n, Regime::Subsonic)?;
    let rc = T::ONE / fanno_pressure_ratio(gamma, m_choke)?;
    let tr = |m: T| fanno_temperature_ratio(gamma, m);
    if p2 / p1 <= rc {
        return Ok(AdiabaticFlow {
            mass_flux: value(flux(m_choke))?,
            mach1: m_choke,
            mach2: T::ONE,
            temperature2: value(t1 / tr(m_choke)?)?,
            outlet_pressure: p1 * rc,
            choked: true,
        });
    }
    let target = p2 / p1;
    // The outlet Mach number for an inlet Mach number.
    let outlet = |m1: T| -> Result<T, Error> {
        let rest = (fanno_friction_parameter(gamma, m1)? - n).max(T::ZERO);
        fanno_mach_from_friction_parameter(gamma, rest, Regime::Subsonic)
    };
    let h = |m1: T| -> Result<T, Error> {
        let m2 = outlet(m1)?;
        Ok(fanno_pressure_ratio(gamma, m2)? / fanno_pressure_ratio(gamma, m1)? - target)
    };
    let m1 = bisect(h, T::ZERO, m_choke, false)?;
    let m2 = outlet(m1)?;
    Ok(AdiabaticFlow {
        mass_flux: value(flux(m1))?,
        mach1: m1,
        mach2: m2,
        temperature2: value(t1 * tr(m2)? / tr(m1)?)?,
        outlet_pressure: p2,
        choked: false,
    })
}

/// Use this to convert the mass flow of gas to the volume flow at a pressure and temperature that you choose.
///
/// Ideal gas: `Q = m R T_ref / p_ref`. Use it to report a pipe flow as standard or normal
/// volume flow. Darcy friction plays no part here.
///
/// # Usage
///
/// Units: `mass_flow` in kg/s (finite, at least 0), `gas_constant` in J/(kg K),
/// `reference_pressure` in Pa, `reference_temperature` in K (all finite and greater than 0).
/// The result is in m^3/s.
///
/// # Errors
///
/// - [`Error::InvalidInput`] with the name of the argument that is not valid.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipe_flow::volumetric_flow_at_reference;
/// // 1 kg/s of air at 101325 Pa and 273.15 K.
/// let q = volumetric_flow_at_reference(1.0_f64, 287.05, 101_325.0, 273.15).unwrap();
/// assert!((q - 0.7738).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - [`isothermal_mass_flux`] and [`adiabatic_mass_flux`]: give the mass flux; multiply by the pipe area first.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/pipe_flow.md#volumetric_flow_at_reference`.
pub fn volumetric_flow_at_reference<T: Float>(
    mass_flow: T,
    gas_constant: T,
    reference_pressure: T,
    reference_temperature: T,
) -> Result<T, Error> {
    check_non_negative("mass_flow", mass_flow)?;
    check_positive("gas_constant", gas_constant)?;
    check_positive("reference_pressure", reference_pressure)?;
    check_positive("reference_temperature", reference_temperature)?;
    value(mass_flow * gas_constant * reference_temperature / reference_pressure)
}

#[rustfmt::skip]
#[path = "generated/pipe_flow.rs"]
mod forms;
pub use forms::*;

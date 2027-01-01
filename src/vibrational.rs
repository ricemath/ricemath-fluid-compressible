//! Variable gamma: the thermally perfect gas with one harmonic-oscillator vibration mode.
//!
//! The specific heat depends on the temperature only:
//! `cp/R = g/(g - 1) + x² e^x / (e^x - 1)²` with `x = theta_v / T`, where `g` is the
//! low-temperature ratio of specific heats and `theta_v` the vibration temperature. The
//! caller gives both; the crate holds no gas data table. Dissociation, ionisation and dense
//! gas effects are not in this model.
//!
//! Citation: Ames Research Staff, NACA Report 1135 (1953), the section on a calorically
//! imperfect gas (locator: missing; read: none).

use crate::error::{Error, check_at_least_one, check_gamma, check_positive, value};
use crate::float::Float;

// cp/R at temperature `t`.
fn cp<T: Float>(gamma: T, theta_v: T, t: T) -> T {
    let x = theta_v / t;
    // x² e^-x / (1 - e^-x)², which cannot overflow for large x.
    let ratio = x / (-(-x).exp_m1());
    gamma / (gamma - T::ONE) + ratio * ratio * (-x).exp()
}

// h/R
fn enthalpy<T: Float>(gamma: T, theta_v: T, t: T) -> T {
    let x = theta_v / t;
    gamma / (gamma - T::ONE) * t + theta_v * (-x).exp() / (-(-x).exp_m1())
}

// The temperature part of s/R.
fn entropy<T: Float>(gamma: T, theta_v: T, t: T) -> T {
    let x = theta_v / t;
    let rest = -(-x).exp_m1();
    gamma / (gamma - T::ONE) * t.ln() + x * (-x).exp() / rest - rest.ln()
}

fn check_gas<T: Float>(gamma: T, theta_v: T) -> Result<(), Error> {
    check_gamma(gamma)?;
    check_positive("value", theta_v)
}

/// Use this to find how molecular vibration changes the way a hot gas stores heat.
///
/// Ratio of specific heats `gamma(T)` of the vibrating gas.
///
/// # Usage
///
/// `gamma > 1` is the value with no vibration (1.4 for a diatomic gas). `theta_v > 0` and
/// `temperature > 0` are absolute temperatures in the same unit (for example kelvin). The
/// model holds below the start of dissociation.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::vibrational::vibrational_gamma;
/// let g = vibrational_gamma(1.4_f64, 3055.0, 1500.0).unwrap();
/// assert!(g > 1.28 && g < 1.4);
/// ```
///
/// # See also
///
/// - [`vibrational_isentropic_mach`]: the isentropic Mach number.
///
/// # How it fits
///
/// Use [`vibrational_isentropic_mach`] to calculate flow speed with this temperature-dependent heat storage.
///
/// The result is the local ratio of heat capacities after molecular vibration starts storing
/// energy. The model treats one way for a molecule to vibrate as a spring-like motion. The
/// [harmonic-oscillator model](https://en.wikipedia.org/wiki/Quantum_harmonic_oscillator) supplies
/// the method. It excludes molecules breaking apart, becoming charged, and effects of dense gases.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/vibrational.md#vibrational_gamma`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (180) with Eq. (178), p. 627 (PDF p. 16); read: the author of the register read it.
pub fn vibrational_gamma<T: Float>(gamma: T, theta_v: T, temperature: T) -> Result<T, Error> {
    check_gas(gamma, theta_v)?;
    check_positive("value", temperature)?;
    let c = cp(gamma, theta_v, temperature);
    value(c / (c - T::ONE))
}

fn check_states<T: Float>(gamma: T, theta_v: T, total: T, static_: T) -> Result<(), Error> {
    check_gas(gamma, theta_v)?;
    check_positive("value", total)?;
    check_positive("value", static_)?;
    if static_ > total {
        return Err(Error::InvalidInput {
            name: "value",
            reason: "static temperature is above the total temperature",
        });
    }
    Ok(())
}

/// Use this to find the speed of a hot gas from its temperature drop while allowing the molecules
/// to store energy in vibration.
///
/// Mach number of isentropic flow at static temperature `temperature` from the total
/// temperature `total_temperature`.
///
/// # Usage
///
/// Use in place of the perfect-gas relation at high temperature. `gamma > 1` as for
/// [`vibrational_gamma`]; temperatures are absolute, in one unit, with
/// `temperature <= total_temperature`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. [`Error::NoValue`] when the
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::vibrational::vibrational_isentropic_mach;
/// let m = vibrational_isentropic_mach(1.4_f64, 3055.0, 1000.0, 300.0).unwrap();
/// assert!(m > 3.0 && m < 4.0);
/// ```
///
/// # See also
///
/// - [`vibrational_isentropic_pressure_ratio`]: the pressure ratio of the same two states.
///
/// # How it fits
///
/// Use [`vibrational_isentropic_pressure_ratio`] for the pressure ratio of the same two temperatures.
///
/// The result is the flow speed divided by the sound speed at the local temperature. The
/// calculation turns the drop in stored thermal energy, called enthalpy, into motion. The
/// [harmonic-oscillator model](https://en.wikipedia.org/wiki/Quantum_harmonic_oscillator) supplies
/// the method. The static temperature cannot exceed the temperature at rest.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/vibrational.md#vibrational_isentropic_mach`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (186), p. 628 (PDF p. 17); read: the author of the register read it.
pub fn vibrational_isentropic_mach<T: Float>(
    gamma: T,
    theta_v: T,
    total_temperature: T,
    temperature: T,
) -> Result<T, Error> {
    check_states(gamma, theta_v, total_temperature, temperature)?;
    let c = cp(gamma, theta_v, temperature);
    let drop = enthalpy(gamma, theta_v, total_temperature) - enthalpy(gamma, theta_v, temperature);
    value((T::TWO * drop / (c / (c - T::ONE) * temperature)).sqrt())
}

/// Use this to find how pressure changes between a hot gas at rest and the moving gas while
/// allowing molecular vibration.
///
/// Isentropic pressure ratio `p0/p` between the total and the static temperature.
///
/// # Usage
///
/// Inputs as for [`vibrational_isentropic_mach`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. [`Error::NoValue`] when the
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::vibrational::vibrational_isentropic_pressure_ratio;
/// let p = vibrational_isentropic_pressure_ratio(1.4_f64, 3055.0, 500.0, 500.0);
/// assert_eq!(p, Ok(1.0));
/// ```
///
/// # See also
///
/// - [`vibrational_isentropic_mach`]: the Mach number of the same two states.
///
/// # How it fits
///
/// Use [`vibrational_isentropic_mach`] for the Mach number of the same two states.
///
/// The result compares pressure at rest with local pressure for the vibrating gas. The calculation
/// balances entropy, a measure of how thermal energy is spread, between the two temperatures. The
/// [harmonic-oscillator model](https://en.wikipedia.org/wiki/Quantum_harmonic_oscillator) supplies
/// the method. Equal temperatures give a ratio of one, and the static temperature cannot exceed the
/// total temperature.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/vibrational.md#vibrational_isentropic_pressure_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (189), p. 628 (PDF p. 17); read: the author of the register read it.
pub fn vibrational_isentropic_pressure_ratio<T: Float>(
    gamma: T,
    theta_v: T,
    total_temperature: T,
    temperature: T,
) -> Result<T, Error> {
    check_states(gamma, theta_v, total_temperature, temperature)?;
    value((entropy(gamma, theta_v, total_temperature) - entropy(gamma, theta_v, temperature)).exp())
}

/// Ratios across a normal shock in the vibrating gas (downstream over upstream).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VibrationalShock<T> {
    /// Static pressure ratio `p2/p1`.
    pub pressure_ratio: T,
    /// Density ratio `rho2/rho1`.
    pub density_ratio: T,
    /// Static temperature ratio `T2/T1`.
    pub temperature_ratio: T,
}

/// Use this to find the pressure, density and temperature rise across a normal shock when hot molecules can vibrate.
///
/// Normal shock of the vibrating gas, with vibration in equilibrium on both sides.
///
/// # Usage
///
/// `mach >= 1` is the upstream Mach number and `temperature > 0` the absolute upstream
/// static temperature, in the unit of `theta_v`. The accuracy falls for `mach` between 1
/// and about 1.01, where the jump is small.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. [`Error::NoValue`] when a
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::vibrational::vibrational_normal_shock;
/// let s = vibrational_normal_shock(1.4_f64, 3055.0, 5.0, 300.0).unwrap();
/// assert!(s.density_ratio > 5.0 && s.temperature_ratio < 5.8);
/// ```
///
/// # See also
///
/// - [`vibrational_gamma`]: the ratio of specific heats on each side.
///
/// # How it fits
///
/// Use [`vibrational_gamma`] to inspect the local heat-capacity ratio on either side.
///
/// The result gives all three state jumps with vibration in equilibrium on both sides of the shock.
/// The solver halves an interval of downstream-to-upstream speed ratios until the energy balance is
/// satisfied to the iteration limit. The [bisection
/// method](https://en.wikipedia.org/wiki/Bisection_method) supplies the method. Accuracy falls
/// between Mach 1 and about 1.01, where the shock jump is small.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/vibrational.md#vibrational_normal_shock`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eqs. (84), (85), p. 618 and Eq. (193), p. 629 (PDF p. 7, 18); read: the author of the register read it.
pub fn vibrational_normal_shock<T: Float>(
    gamma: T,
    theta_v: T,
    mach: T,
    temperature: T,
) -> Result<VibrationalShock<T>, Error> {
    check_gas(gamma, theta_v)?;
    check_at_least_one("mach", mach)?;
    check_positive("value", temperature)?;
    if mach <= T::ONE {
        return Ok(VibrationalShock {
            pressure_ratio: T::ONE,
            density_ratio: T::ONE,
            temperature_ratio: T::ONE,
        });
    }
    let c = cp(gamma, theta_v, temperature);
    // u1² / (R T1)
    let speed = c / (c - T::ONE) * mach * mach;
    let h1 = enthalpy(gamma, theta_v, temperature);
    // Unknown `e` = u2/u1: momentum gives p2/p1, the gas law T2/T1. The energy residual
    // is negative below the shock root and positive from there to the trivial root e = 1.
    let (mut low, mut high) = (T::ZERO, T::ONE);
    for _ in 0..T::MANTISSA_DIGITS {
        let e = T::HALF * (low + high);
        let t = (T::ONE + speed * (T::ONE - e)) * e;
        let rise = if t > T::ZERO {
            enthalpy(gamma, theta_v, temperature * t) - h1
        } else {
            -h1
        };
        let residual = rise - T::HALF * speed * temperature * (T::ONE - e) * (T::ONE + e);
        if residual < T::ZERO {
            low = e;
        } else {
            high = e;
        }
    }
    let e = T::HALF * (low + high);
    let pressure = T::ONE + speed * (T::ONE - e);
    Ok(VibrationalShock {
        pressure_ratio: value(pressure)?,
        density_ratio: value(T::ONE / e)?,
        temperature_ratio: value(pressure * e)?,
    })
}

#[rustfmt::skip]
#[path = "generated/vibrational.rs"]
mod forms;
pub use forms::*;

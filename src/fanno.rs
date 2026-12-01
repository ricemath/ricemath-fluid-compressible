//! Fanno flow (adiabatic flow with friction in a duct of constant area): the ratios to the
//! sonic state and the friction parameter `4 f L* / D`.
//!
//! Row `FANNO-FLOW-RATIOS`. Spec: `spec/fanno.yaml`; replay and property tests:
//! `tests/fanno.rs`.
//!
//! Public functions (the spec file holds the formula, the
//! input rules, the citations and the routes). A star is the sonic state of the same flow:
//!
//! ```text
//! pub fn fanno_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>     // T/T*
//! pub fn fanno_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>        // p/p*
//! pub fn fanno_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>         // rho/rho*
//! pub fn fanno_velocity_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>        // V/V*
//! pub fn fanno_total_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>  // p0/p0*
//! pub fn fanno_friction_parameter<T: Float>(gamma: T, mach: T) -> Result<T, Error>    // 4 f L* / D
//! ```
//!
//! `f` is the Fanning friction factor (the Darcy factor is `4 f`), `L*` the duct length to
//! the sonic point, `D` the hydraulic diameter.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names.
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `mach`: finite and at least 0 for
//! `T/T*` and `V/V*` (`crate::error::check_non_negative`), finite and greater than 0 for the
//! others (`crate::error::check_positive`: they are infinite at Mach 0).
//!
//! Method (design point C7 of `PLAN.md`; keep the operation order: the tolerance factors of
//! the fixture rows were measured for it, `tools/oracle/mirror.py`). With `g = gamma`,
//! `c = (g + 1) * 1/2`, `h = (g - 1) * 1/2`,
//! `q = crate::isentropic::half_gamma_minus_one_mach_squared(g, M)`, `w = (M - 1) * (M + 1)`,
//! `r = 1 / (M * M)`:
//!
//! ```text
//! T/T*     = c / (1 + q)
//! p/p*     = sqrt(c / (1 + q)) / M
//! rho/rho* = sqrt((r + h) / c)
//! V/V*     = sqrt(c / (r + h))                     (0 at Mach 0: r is infinite)
//! p0/p0*   = crate::isentropic::isentropic_area_ratio(g, M)
//! 4fL*/D:  u = w / (1 + q) and wr = w / (M * M) for M <= 1e4, else u = (1 - r) / (r + h), wr = 1 - r
//!          |u| <= 1/4:  (g + 1) / (2 * g) * L(u) + u * wr / g,
//!                       L(u) = ln(1 + u) - u by its series -u^2/2 + u^3/3 - ... until
//!                       |term| <= EPSILON * |sum| (at most 80 terms)
//!          |u| >  1/4:  ((g + 1) * (ln(c) - ln(r + h)) - u * ((g - 1) + 2 * r)) / (2 * g)
//! ```
//!
//! `u = (M^2 - 1) / (1 + q)` and `ln(1 + u) = ln(c) - ln(r + h)`. The textbook form
//! `(1 - M^2) / (g M^2) + (g + 1) / (2 g) ln(...)` cancels near Mach 1 and fails the fixture
//! rows of `M = 1 +- 2^-20`. Each result goes through `crate::error::value`.

use crate::error::{Error, check_gamma, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::isentropic::{half_gamma_minus_one_mach_squared, isentropic_area_ratio};

/// The static temperature ratio `T/T* = (gamma + 1) / (2 + (gamma - 1) M^2)`.
/// Inputs: finite `gamma > 1` and finite `mach >= 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an input outside its domain, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::fanno::fanno_temperature_ratio;
/// assert_eq!(fanno_temperature_ratio(1.4_f64, 1.0), Ok(1.0));
/// ```
pub fn fanno_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let c = (gamma + T::ONE) * T::HALF;
    let q = half_gamma_minus_one_mach_squared(gamma, mach);
    value(c / (T::ONE + q))
}

/// The static pressure ratio `p/p* = sqrt((gamma + 1) / (2 + (gamma - 1) M^2)) / M`.
/// Inputs: finite `gamma > 1` and finite `mach > 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an input outside its domain, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::fanno::fanno_pressure_ratio;
/// assert_eq!(fanno_pressure_ratio(1.4_f64, 1.0), Ok(1.0));
/// ```
pub fn fanno_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_positive("mach", mach)?;
    let c = (gamma + T::ONE) * T::HALF;
    let q = half_gamma_minus_one_mach_squared(gamma, mach);
    value((c / (T::ONE + q)).sqrt() / mach)
}

/// The density ratio `rho/rho* = sqrt((1/M^2 + (gamma - 1)/2) / ((gamma + 1)/2))`.
/// Inputs: finite `gamma > 1` and finite `mach > 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an input outside its domain, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::fanno::fanno_density_ratio;
/// assert_eq!(fanno_density_ratio(1.4_f64, 1.0), Ok(1.0));
/// ```
pub fn fanno_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_positive("mach", mach)?;
    let c = (gamma + T::ONE) * T::HALF;
    let h = (gamma - T::ONE) * T::HALF;
    let r = T::ONE / (mach * mach);
    value(((r + h) / c).sqrt())
}

/// The velocity ratio `V/V* = sqrt(((gamma + 1)/2) / (1/M^2 + (gamma - 1)/2))`.
/// Inputs: finite `gamma > 1` and finite `mach >= 0`; the ratio is zero at Mach zero.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an input outside its domain, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::fanno::fanno_velocity_ratio;
/// assert_eq!(fanno_velocity_ratio(1.4_f64, 0.0), Ok(0.0));
/// ```
pub fn fanno_velocity_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let c = (gamma + T::ONE) * T::HALF;
    let h = (gamma - T::ONE) * T::HALF;
    let r = T::ONE / (mach * mach);
    value((c / (r + h)).sqrt())
}

/// The total pressure ratio `p0/p0* = ((2 + (gamma - 1) M^2)/(gamma + 1))^e / M`,
/// with `e = (gamma + 1)/(2 (gamma - 1))`, evaluated through the isentropic area ratio.
/// Inputs: finite `gamma > 1` and finite `mach > 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an input outside its domain, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::fanno::fanno_total_pressure_ratio;
/// assert_eq!(fanno_total_pressure_ratio(1.4_f64, 1.0), Ok(1.0));
/// ```
pub fn fanno_total_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_positive("mach", mach)?;
    value(isentropic_area_ratio(gamma, mach)?)
}

/// `ln(1 + u) - u`, without cancellation for `|u| <= 1/4`.
fn log_remainder<T: Float>(u: T) -> T {
    let mut power = -u * u;
    let mut sum = power * T::HALF;
    for n in 3..=80 {
        power = -power * u;
        let term = power / T::from_f64(f64::from(n));
        sum = sum + term;
        if term.abs() <= T::EPSILON * sum.abs() {
            break;
        }
    }
    sum
}

/// The friction parameter `4 f L* / D`, with the Fanning factor `f`:
/// `(1 - M^2)/(gamma M^2) + (gamma + 1)/(2 gamma) ln((gamma + 1) M^2/(2 + (gamma - 1) M^2))`.
/// The series of `ln(1 + u) - u` avoids cancellation near Mach one.
/// Inputs: finite `gamma > 1` and finite `mach > 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an input outside its domain, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
/// ```
/// use ricemath_fluid_compressible::fanno::fanno_friction_parameter;
/// assert_eq!(fanno_friction_parameter(1.4_f64, 1.0), Ok(0.0));
/// ```
pub fn fanno_friction_parameter<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_positive("mach", mach)?;
    let c = (gamma + T::ONE) * T::HALF;
    let h = (gamma - T::ONE) * T::HALF;
    let r = T::ONE / (mach * mach);
    let (u, wr) = if mach <= T::from_f64(1e4) {
        let q = half_gamma_minus_one_mach_squared(gamma, mach);
        let w = (mach - T::ONE) * (mach + T::ONE);
        (w / (T::ONE + q), w / (mach * mach))
    } else {
        ((T::ONE - r) / (r + h), T::ONE - r)
    };
    let result = if u.abs() <= T::from_f64(0.25) {
        (gamma + T::ONE) / (T::TWO * gamma) * log_remainder(u) + u * wr / gamma
    } else {
        ((gamma + T::ONE) * (c.ln() - (r + h).ln()) - u * ((gamma - T::ONE) + T::TWO * r))
            / (T::TWO * gamma)
    };
    value(result)
}

#[cfg(test)]
mod tests {
    use super::log_remainder;
    use crate::float::Float;

    #[test]
    fn series_matches_logarithm() {
        let u = 0.1_f64;
        assert!(Float::abs(log_remainder(u) - (Float::ln_1p(u) - u)) < 1e-15);
    }
}

//! Isentropic flow of a perfect gas: the stagnation ratios and the area ratio at a Mach number.
//!
//! Row: seed. Spec: `spec/isentropic.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `isentropic_*`.
//!
//! With `q = (gamma - 1) M^2 / 2` (computed as `((gamma - 1) * M) * M * 1/2`):
//!
//! ```text
//! T0/T     = 1 + q
//! p0/p     = (1 + q)^(gamma / (gamma - 1))          = exp(gamma / (gamma - 1) * ln_1p(q))
//! rho0/rho = (1 + q)^(1 / (gamma - 1))              = exp(ln_1p(q) / (gamma - 1))
//! A/A*     = (1/M) ((2 + (gamma - 1) M^2) / (gamma + 1))^((gamma + 1) / (2 (gamma - 1)))
//!          = exp(e * ln_1p(d) - ln(M)),  d = (gamma - 1) (M - 1) (M + 1) / (gamma + 1),
//!                                        e = (gamma + 1) / ((gamma - 1) * 2)
//! ```
//!
//! The forms with `ln_1p` keep their accuracy when `gamma` is near 1: the power form loses
//! about `1 / (gamma - 1)` units in the last place (design point C7 of `PLAN.md`). A result
//! above the largest value of the type is [`Error::NoValue`].

use crate::error::{Error, check_gamma, check_non_negative, check_positive, value};
use crate::float::Float;

/// `(gamma - 1) M^2 / 2`, computed as `((gamma - 1) * M) * M * 1/2`.
pub(crate) fn half_gamma_minus_one_mach_squared<T: Float>(gamma: T, mach: T) -> T {
    (gamma - T::ONE) * mach * mach * T::HALF
}

/// The stagnation temperature ratio `T0/T = 1 + (gamma - 1) M^2 / 2`.
///
/// `gamma` is the ratio of specific heats of a perfect gas (finite, greater than 1) and
/// `mach` the Mach number (finite, at least 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` for an input outside its domain;
/// [`Error::NoValue`] when the result is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::isentropic::isentropic_temperature_ratio;
/// assert_eq!(isentropic_temperature_ratio(1.4_f64, 1.0).unwrap(), 1.2);
/// ```
pub fn isentropic_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    value(T::ONE + half_gamma_minus_one_mach_squared(gamma, mach))
}

/// The stagnation pressure ratio `p0/p = (1 + (gamma - 1) M^2 / 2)^(gamma / (gamma - 1))`.
///
/// Computed as `exp(gamma / (gamma - 1) * ln_1p(q))`. Inputs as
/// [`isentropic_temperature_ratio`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` for an input outside its domain;
/// [`Error::NoValue`] when the result is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::isentropic::isentropic_pressure_ratio;
/// // The critical pressure ratio of air: p0/p* = 1.2^3.5 = 1.892929...
/// let r = isentropic_pressure_ratio(1.4_f64, 1.0).unwrap();
/// assert!((r - 1.892_929_158_737_854).abs() < 1e-14);
/// ```
pub fn isentropic_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let q = half_gamma_minus_one_mach_squared(gamma, mach);
    value((gamma / (gamma - T::ONE) * q.ln_1p()).exp())
}

/// The stagnation density ratio `rho0/rho = (1 + (gamma - 1) M^2 / 2)^(1 / (gamma - 1))`.
///
/// Computed as `exp(ln_1p(q) / (gamma - 1))`. Inputs as [`isentropic_temperature_ratio`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"mach"` for an input outside its domain;
/// [`Error::NoValue`] when the result is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::isentropic::isentropic_density_ratio;
/// // gamma = 3: rho0/rho = sqrt(1 + M^2).
/// let r = isentropic_density_ratio(3.0_f64, 1.0).unwrap();
/// assert!((r - 2.0_f64.sqrt()).abs() < 1e-15);
/// ```
pub fn isentropic_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let q = half_gamma_minus_one_mach_squared(gamma, mach);
    value((q.ln_1p() / (gamma - T::ONE)).exp())
}

/// The area ratio `A/A*` of isentropic flow: the flow area at Mach `M` over the area where
/// the flow is sonic.
///
/// `A/A* = (1/M) ((2 + (gamma - 1) M^2) / (gamma + 1))^((gamma + 1) / (2 (gamma - 1)))`,
/// computed as `exp(e * ln_1p(d) - ln(M))` with `d = (gamma - 1) (M - 1) (M + 1) / (gamma + 1)`
/// and `e = (gamma + 1) / ((gamma - 1) * 2)`. It is 1 at Mach 1 and greater than 1 at every
/// other Mach number. `mach` must be greater than 0 (`A/A*` is infinite at Mach 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"`, or `"mach"` when it is not finite and greater than 0;
/// [`Error::NoValue`] when the result is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::isentropic::isentropic_area_ratio;
/// assert_eq!(isentropic_area_ratio(1.4_f64, 1.0).unwrap(), 1.0);
/// // gamma = 3, M = 2: A/A* = (1/2) * ((2 + 8) / 4)^1 = 1.25.
/// let r = isentropic_area_ratio(3.0_f64, 2.0).unwrap();
/// assert!((r - 1.25).abs() < 1e-15);
/// ```
pub fn isentropic_area_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_positive("mach", mach)?;
    let gm1 = gamma - T::ONE;
    let gp1 = gamma + T::ONE;
    let d = gm1 * ((mach - T::ONE) * (mach + T::ONE)) / gp1;
    let e = gp1 / (gm1 * T::TWO);
    value((e * d.ln_1p() - mach.ln()).exp())
}

#[cfg(test)]
mod tests {
    use super::{
        isentropic_area_ratio, isentropic_density_ratio, isentropic_pressure_ratio,
        isentropic_temperature_ratio,
    };
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn mach_zero_and_one() {
        for g in [1.4_f64, 1.1, 5.0 / 3.0] {
            assert_eq!(isentropic_temperature_ratio(g, 0.0), Ok(1.0));
            assert_eq!(isentropic_pressure_ratio(g, 0.0), Ok(1.0));
            assert_eq!(isentropic_density_ratio(g, 0.0), Ok(1.0));
            assert_eq!(isentropic_area_ratio(g, 1.0), Ok(1.0));
        }
        assert_eq!(isentropic_area_ratio(1.4_f32, 1.0), Ok(1.0));
    }

    #[test]
    fn errors() {
        assert!(matches!(
            isentropic_area_ratio(1.4_f64, 0.0),
            Err(Error::InvalidInput { name: "mach", .. })
        ));
        assert!(matches!(
            isentropic_pressure_ratio(1.0_f32, 1.0),
            Err(Error::InvalidInput { name: "gamma", .. })
        ));
        assert!(matches!(
            isentropic_pressure_ratio(1.4_f32, 1e20),
            Err(Error::NoValue { .. })
        ));
        let r = isentropic_temperature_ratio(1.4_f64, 1e10).unwrap();
        assert!(Float::abs(r / 2e19 - 1.0) < 4.0 * f64::EPSILON);
    }
}

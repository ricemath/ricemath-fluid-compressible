//! The normal shock: the downstream Mach number and the ratios across the shock.
//!
//! Row `NORMAL-SHOCK-RELATIONS`. Spec: `spec/normal_shock.yaml`.
//! Tests: `tests/normal_shock.rs`.
//!
//! Public functions (the spec file holds the formula, the
//! input rules, the citations and the routes). Index 1 is upstream, index 2 downstream:
//!
//! ```text
//! pub fn normal_shock_mach<T: Float>(gamma: T, mach: T) -> Result<T, Error>                  // M2
//! pub fn normal_shock_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>        // p2/p1
//! pub fn normal_shock_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>         // rho2/rho1
//! pub fn normal_shock_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>     // T2/T1
//! pub fn normal_shock_total_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>  // p02/p01
//! pub fn normal_shock_pitot_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>           // p02/p1
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names.
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `mach` finite and at least 1
//! (`crate::error::check_at_least_one("mach", mach)`). At Mach 1 there is no shock: every
//! shock ratio is 1 and `M2 = 1`; `p02/p1` is the isentropic stagnation pressure ratio.
//!
//! Method (design point C7 of `PLAN.md`; keep the operation order: the tolerance factors of
//! the fixture rows were measured for it, `tools/oracle/mirror.py`). With `g = gamma`,
//! `w = (M - 1) * (M + 1)`, `r = 1 / (M * M)`:
//!
//! ```text
//! M2        = sqrt((2 * r + (g - 1)) / (2 * g - (g - 1) * r))
//! p2/p1     = 1 + 2 * g / (g + 1) * w
//! rho2/rho1 = (g + 1) / ((g - 1) + 2 * r)
//! T2/T1     = (a * b) * M,  a = 2 * g * M - (g - 1) / M,  b = ((g - 1) + 2 * r) / ((g + 1) * (g + 1))
//! p02/p01   = exp(g / (g - 1) * ln_1p(av) - ln_1p(bv) / (g - 1)),
//!             av = 2 * w / (2 + (g - 1) * M * M) when M < 1e6, else 2 * (1 - r) / (2 * r + (g - 1)),
//!             bv = 2 * g * w / (g + 1)
//! p02/p1    = exp(g / (g - 1) * ln_1p((g - 1) * qq)) * f,
//!             qq = ((g - 1) + 2 * r) / (4 * g - 2 * (g - 1) * r),  f = (2 * g * M * M - (g - 1)) / (g + 1)
//! ```
//!
//! The forms with `r = 1 / M^2` keep a finite value at a large Mach number where `M * M`
//! overflows (for `f32` at Mach 1e20). Each result goes through `crate::error::value`.

use crate::error::{Error, check_at_least_one, check_gamma, value};
use crate::float::Float;

/// The downstream Mach number: `M2 = sqrt((2/M^2 + gamma - 1) / (2 gamma - (gamma - 1)/M^2))`.
///
/// Inputs must be finite, with `gamma > 1` and upstream `mach >= 1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"gamma"` or `"mach"` outside its domain, checked in that
/// order. [`Error::NoValue`] indicates a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::normal_shock::normal_shock_mach;
/// assert_eq!(normal_shock_mach(1.4_f64, 1.0).unwrap(), 1.0);
/// ```
pub fn normal_shock_mach<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let gm1 = gamma - T::ONE;
    let r = T::ONE / (mach * mach);
    value(((T::TWO * r + gm1) / (T::TWO * gamma - gm1 * r)).sqrt())
}

/// The static pressure ratio `p2/p1 = 1 + 2 gamma (M - 1)(M + 1)/(gamma + 1)`.
///
/// Inputs must be finite, with `gamma > 1` and upstream `mach >= 1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"gamma"` or `"mach"` outside its domain, checked in that
/// order. [`Error::NoValue`] indicates a nonfinite result, including overflow.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::normal_shock::normal_shock_pressure_ratio;
/// let p = normal_shock_pressure_ratio(1.4_f64, 2.0).unwrap();
/// assert!((p - 4.5).abs() < 1e-14);
/// ```
pub fn normal_shock_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let w = (mach - T::ONE) * (mach + T::ONE);
    value(T::ONE + T::TWO * gamma / (gamma + T::ONE) * w)
}

/// The density ratio `rho2/rho1 = (gamma + 1) / ((gamma - 1) + 2/M^2)`.
///
/// Inputs must be finite, with `gamma > 1` and upstream `mach >= 1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"gamma"` or `"mach"` outside its domain, checked in that
/// order. [`Error::NoValue`] indicates a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::normal_shock::normal_shock_density_ratio;
/// let rho = normal_shock_density_ratio(1.4_f64, 2.0).unwrap();
/// assert!((rho - 8.0 / 3.0).abs() < 1e-14);
/// ```
pub fn normal_shock_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let r = T::ONE / (mach * mach);
    value((gamma + T::ONE) / ((gamma - T::ONE) + T::TWO * r))
}

/// The temperature ratio `T2/T1 = (p2/p1)/(rho2/rho1)`.
///
/// Computed as `(a * b) * M` using the factors in the module documentation.
/// Inputs must be finite, with `gamma > 1` and upstream `mach >= 1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"gamma"` or `"mach"` outside its domain, checked in that
/// order. [`Error::NoValue`] indicates a nonfinite result, including overflow.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::normal_shock::normal_shock_temperature_ratio;
/// let t = normal_shock_temperature_ratio(1.4_f64, 2.0).unwrap();
/// assert!((t - 27.0 / 16.0).abs() < 1e-14);
/// ```
pub fn normal_shock_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let gm1 = gamma - T::ONE;
    let gp1 = gamma + T::ONE;
    let r = T::ONE / (mach * mach);
    let a = T::TWO * gamma * mach - gm1 / mach;
    let b = (gm1 + T::TWO * r) / (gp1 * gp1);
    value((a * b) * mach)
}

/// The stagnation pressure ratio
/// `p02/p01 = (rho2/rho1)^(gamma/(gamma - 1)) / (p2/p1)^(1/(gamma - 1))`.
///
/// Computed with `ln_1p`; near `gamma = 1`, the logarithms are combined before
/// division by `gamma - 1` to avoid cancellation.
/// Inputs must be finite, with `gamma > 1` and upstream `mach >= 1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"gamma"` or `"mach"` outside its domain, checked in that
/// order. [`Error::NoValue`] indicates a nonfinite result. Underflow returns zero.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::normal_shock::normal_shock_total_pressure_ratio;
/// assert_eq!(normal_shock_total_pressure_ratio(1.4_f64, 1.0).unwrap(), 1.0);
/// ```
pub fn normal_shock_total_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let gm1 = gamma - T::ONE;
    let w = (mach - T::ONE) * (mach + T::ONE);
    let r = T::ONE / (mach * mach);
    let av = if mach < T::from_f64(1e6) {
        T::TWO * w / (T::TWO + gm1 * mach * mach)
    } else {
        T::TWO * (T::ONE - r) / (T::TWO * r + gm1)
    };
    if gm1 < T::from_f64(0.01) && mach < T::from_f64(1e6) {
        // Write the exponent as A + (A - B)/(g - 1), where A = ln(rho2/rho1)
        // and B = ln(p2/p1). Combining A - B gives -ln_1p((g - 1) * q),
        // q = 2 (M^2 - 1) (g + M^-2) / (g + 1)^2. Neither logarithm
        // is amplified by 1/(g - 1) before their difference is formed.
        let gp1 = gamma + T::ONE;
        let q = T::TWO * w * (gamma + r) / (gp1 * gp1);
        return value((av.ln_1p() - (gm1 * q).ln_1p() / gm1).exp());
    }
    let bv = T::TWO * gamma * w / (gamma + T::ONE);
    value((gamma / gm1 * av.ln_1p() - bv.ln_1p() / gm1).exp())
}

/// The pitot pressure ratio `p02/p1 = (p2/p1) (1 + (gamma - 1) M2^2/2)^(gamma/(gamma - 1))`.
///
/// At Mach 1 this is the isentropic stagnation pressure ratio, greater than 1.
/// Inputs must be finite, with `gamma > 1` and upstream `mach >= 1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"gamma"` or `"mach"` outside its domain, checked in that
/// order. [`Error::NoValue`] indicates a nonfinite result, including overflow.
///
/// # Example
///
/// ```
/// use ricemath_fluid_compressible::normal_shock::normal_shock_pitot_ratio;
/// // gamma = 3, M = 1: p02/p1 = 2^1.5.
/// let p = normal_shock_pitot_ratio(3.0_f64, 1.0).unwrap();
/// assert!((p - 8.0_f64.sqrt()).abs() < 1e-14);
/// ```
pub fn normal_shock_pitot_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let gm1 = gamma - T::ONE;
    let r = T::ONE / (mach * mach);
    let qq = (gm1 + T::TWO * r) / (T::from_f64(4.0) * gamma - T::TWO * gm1 * r);
    let f = (T::TWO * gamma * mach * mach - gm1) / (gamma + T::ONE);
    value((gamma / gm1 * (gm1 * qq).ln_1p()).exp() * f)
}

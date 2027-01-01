//! The normal shock: the downstream Mach number and the ratios across the shock.
//!
//! The specification is in `spec/normal_shock.yaml`.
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

/// Use this to find how fast the gas moves after a straight shock, as a Mach number. You need it to
/// know the flow behind a shock.
///
/// The downstream Mach number: `M2 = sqrt((2/M^2 + gamma - 1) / (2 gamma - (gamma - 1)/M^2))`.
///
/// # Usage
///
/// Use for the downstream Mach number of a normal shock; use
/// [`oblique_shock_downstream_mach`](crate::oblique_shock_downstream_mach) for an inclined shock.
/// `gamma` (specific-heat ratio) and upstream `mach` are dimensionless and finite,
/// with `gamma > 1` and `mach >= 1`. At Mach 1 the result is 1 (no shock).
/// Do not pass a downstream Mach number as `mach`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach < 1`,
/// checked in argument order. [`Error::NoValue`] indicates a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_mach;
/// assert_eq!(normal_shock_mach(1.4_f64, 1.0).unwrap(), 1.0);
/// ```
///
/// # See also
///
/// - [`normal_shock_mach_from_downstream_mach`](crate::normal_shock_mach_from_downstream_mach): recover upstream Mach.
/// - [`oblique_shock_downstream_mach`](crate::oblique_shock_downstream_mach): include a wave angle.
///
/// # How it fits
///
/// Use [`crate::normal_shock_inverse::normal_shock_mach_from_downstream_mach`] when the downstream
/// Mach number is measured instead.
///
/// The result is the Mach number just after a shock that faces the flow squarely. The formula
/// balances mass, momentum and energy on the two sides. The [normal-shock
/// relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the
/// method. The upstream Mach number must be at least one, and Mach 1 gives no change.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/normal_shock.md#normal_shock_mach`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (96), p. 619 (PDF p. 8); read: the author of the register read it.
pub fn normal_shock_mach<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let gm1 = gamma - T::ONE;
    let r = T::ONE / (mach * mach);
    value(((T::TWO * r + gm1) / (T::TWO * gamma - gm1 * r)).sqrt())
}

/// Use this to find how much the pressure rises across a straight shock. You need it to find the
/// load on a surface behind a shock.
///
/// The static pressure ratio `p2/p1 = 1 + 2 gamma (M - 1)(M + 1)/(gamma + 1)`.
///
/// # Usage
///
/// Use for the static pressure rise across a normal shock; use
/// [`normal_shock_total_pressure_ratio`] for stagnation pressure loss.
/// `gamma` (specific-heat ratio) and upstream `mach` are dimensionless and finite,
/// with `gamma > 1` and `mach >= 1`; the output is dimensionless.
/// At Mach 1 the ratio is 1. Do not confuse static and stagnation pressures.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach < 1`,
/// checked in argument order. [`Error::NoValue`] indicates a nonfinite result, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_pressure_ratio;
/// let p = normal_shock_pressure_ratio(1.4_f64, 2.0).unwrap();
/// assert!((p - 4.5).abs() <= 4.0 * f64::EPSILON * 4.5);
/// ```
///
/// # See also
///
/// - [`normal_shock_mach_from_pressure_ratio`](crate::normal_shock_mach_from_pressure_ratio): invert the static pressure ratio.
/// - [`normal_shock_total_pressure_ratio`]: stagnation pressure loss.
///
/// # How it fits
///
/// Use [`crate::normal_shock_inverse::normal_shock_mach_from_pressure_ratio`] to infer the upstream
/// Mach number from this ratio.
///
/// The result is the pressure after the shock divided by the pressure before it. The calculation
/// measures how far the squared upstream Mach number is above one. The [normal-shock
/// relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the
/// method. Mach 1 gives a ratio of one, and larger upstream Mach numbers raise the pressure.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/normal_shock.md#normal_shock_pressure_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (93), p. 619 (PDF p. 8); read: the author of the register read it.
pub fn normal_shock_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let w = (mach - T::ONE) * (mach + T::ONE);
    value(T::ONE + T::TWO * gamma / (gamma + T::ONE) * w)
}

/// Use this to find how much denser the gas gets across a straight shock.
///
/// The density ratio `rho2/rho1 = (gamma + 1) / ((gamma - 1) + 2/M^2)`.
///
/// # Usage
///
/// Use for the density increase across a normal shock; use
/// [`normal_shock_temperature_ratio`] for the temperature increase.
/// `gamma` (specific-heat ratio) and upstream `mach` are dimensionless and finite,
/// with `gamma > 1` and `mach >= 1`; the output is dimensionless.
/// At Mach 1 the ratio is 1; the large-Mach limit is `(gamma + 1) / (gamma - 1)`.
/// Do not reverse the upstream and downstream densities.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach < 1`,
/// checked in argument order. [`Error::NoValue`] indicates a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_density_ratio;
/// let rho = normal_shock_density_ratio(1.4_f64, 2.0).unwrap();
/// assert!((rho - 8.0 / 3.0).abs() <= 4.0 * f64::EPSILON * (8.0 / 3.0));
/// ```
///
/// # See also
///
/// - [`normal_shock_mach_from_density_ratio`](crate::normal_shock_mach_from_density_ratio): invert the density ratio.
/// - [`normal_shock_temperature_ratio`]: static temperature rise.
///
/// # How it fits
///
/// Use [`crate::normal_shock_inverse::normal_shock_mach_from_density_ratio`] to infer the upstream
/// Mach number from this ratio.
///
/// The result is the density after the shock divided by the density before it. The formula relates
/// compression to the upstream Mach number and gamma. The [normal-shock
/// relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the
/// method. The density ratio approaches a finite upper limit as the upstream Mach number grows.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/normal_shock.md#normal_shock_density_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (94), p. 619 (PDF p. 8); read: the author of the register read it.
pub fn normal_shock_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let r = T::ONE / (mach * mach);
    value((gamma + T::ONE) / ((gamma - T::ONE) + T::TWO * r))
}

/// Use this to find how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.
///
/// The temperature ratio `T2/T1 = (p2/p1)/(rho2/rho1)`.
///
/// # Usage
///
/// Use for the static temperature rise across a normal shock; use
/// [`normal_shock_pressure_ratio`] for the static pressure rise.
/// `gamma` (specific-heat ratio) and upstream `mach` are dimensionless and finite,
/// with `gamma > 1` and `mach >= 1`; the output is dimensionless.
/// At Mach 1 the ratio is 1. Form temperature ratios with absolute temperatures.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach < 1`,
/// checked in argument order. [`Error::NoValue`] indicates a nonfinite result, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_temperature_ratio;
/// let t = normal_shock_temperature_ratio(1.4_f64, 2.0).unwrap();
/// assert!((t - 27.0 / 16.0).abs() <= 4.0 * f64::EPSILON * (27.0 / 16.0));
/// ```
///
/// # See also
///
/// - [`normal_shock_mach_from_temperature_ratio`](crate::normal_shock_mach_from_temperature_ratio): invert the temperature ratio.
/// - [`normal_shock_pressure_ratio`]: static pressure rise.
/// - [`normal_shock_density_ratio`]: density rise.
///
/// # How it fits
///
/// Use [`crate::normal_shock_inverse::normal_shock_mach_from_temperature_ratio`] to infer the
/// upstream Mach number from this ratio.
///
/// The result is the absolute temperature after the shock divided by the absolute temperature
/// before it. The calculation divides the pressure ratio by the density ratio, using the
/// perfect-gas law. The [normal-shock
/// relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the
/// method. Mach 1 gives a ratio of one, and large results must fit the number type.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/normal_shock.md#normal_shock_temperature_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (95), p. 619 (PDF p. 8); read: the author of the register read it.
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

/// Use this to find how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.
///
/// The stagnation pressure ratio
/// `p02/p01 = (rho2/rho1)^(gamma/(gamma - 1)) / (p2/p1)^(1/(gamma - 1))`.
///
/// # Usage
///
/// Use for stagnation pressure loss across a normal shock; use
/// [`normal_shock_pitot_ratio`] for downstream stagnation over upstream static pressure.
/// `gamma` (specific-heat ratio) and upstream `mach` are dimensionless and finite,
/// with `gamma > 1` and `mach >= 1`; the output is dimensionless.
/// At Mach 1 the ratio is 1. Underflow gives zero; do not invert that value.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach < 1`,
/// checked in argument order. [`Error::NoValue`] indicates a nonfinite result. Underflow returns zero.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_total_pressure_ratio;
/// assert_eq!(normal_shock_total_pressure_ratio(1.4_f64, 1.0).unwrap(), 1.0);
/// ```
///
/// # See also
///
/// - [`normal_shock_mach_from_total_pressure_ratio`](crate::normal_shock_mach_from_total_pressure_ratio): infer upstream Mach.
/// - [`normal_shock_pitot_ratio`]: use upstream static pressure as denominator.
///
/// # How it fits
///
/// Use [`crate::normal_shock_inverse::normal_shock_mach_from_total_pressure_ratio`] to infer the
/// upstream Mach number from this ratio.
///
/// The result measures how much pressure at rest remains after the shock. The calculation combines
/// the compression with the loss that prevents the gas from returning to its original state. The
/// [normal-shock relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions)
/// supplies the method. A very small result can round to zero.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/normal_shock.md#normal_shock_total_pressure_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (99), p. 619 (PDF p. 8); read: the author of the register read it.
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

/// Use this to find what a Pitot tube (a probe that faces the flow) reads behind a shock, compared
/// with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.
///
/// The pitot pressure ratio `p02/p1 = (p2/p1) (1 + (gamma - 1) M2^2/2)^(gamma/(gamma - 1))`.
///
/// # Usage
///
/// Use for downstream stagnation pressure divided by upstream static pressure,
/// for a pitot probe behind a normal shock. Use
/// [`isentropic_pressure_ratio`](crate::isentropic_pressure_ratio) when there is no shock.
/// `gamma` (specific-heat ratio) and upstream `mach` are dimensionless and finite,
/// with `gamma > 1` and `mach >= 1`; the output is dimensionless.
/// At Mach 1 this ratio exceeds 1: do not confuse it with `p02/p01`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `gamma <= 1`, or `mach < 1`,
/// checked in argument order. [`Error::NoValue`] indicates a nonfinite result, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::normal_shock_pitot_ratio;
/// // gamma = 3, M = 1: p02/p1 = 2^1.5.
/// let p = normal_shock_pitot_ratio(3.0_f64, 1.0).unwrap();
/// assert!((p - 8.0_f64.sqrt()).abs() <= 4.0 * f64::EPSILON * 8.0_f64.sqrt());
/// ```
///
/// # See also
///
/// - [`normal_shock_total_pressure_ratio`]: ratio of two stagnation pressures.
/// - [`isentropic_pressure_ratio`](crate::isentropic_pressure_ratio): stagnation over static pressure without a shock.
///
/// # How it fits
///
/// Use [`crate::isentropic::isentropic_pressure_ratio`] for a probe calculation without a shock.
///
/// The result compares the pressure at rest behind the shock with the static pressure ahead of it.
/// The formula combines the shock pressure rise with the pressure rise from stopping the downstream
/// flow. The [normal-shock
/// relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) supplies the
/// method. The upstream Mach number must be at least one, so this call describes the supersonic
/// probe relation.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/normal_shock.md#normal_shock_pitot_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator Eq. (100), p. 619 (PDF p. 8), Rayleigh pitot formula; read: the author of the register read it.
pub fn normal_shock_pitot_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_at_least_one("mach", mach)?;
    let gm1 = gamma - T::ONE;
    let r = T::ONE / (mach * mach);
    let qq = (gm1 + T::TWO * r) / (T::from_f64(4.0) * gamma - T::TWO * gm1 * r);
    let f = (T::TWO * gamma * mach * mach - gm1) / (gamma + T::ONE);
    value((gamma / gm1 * (gm1 * qq).ln_1p()).exp() * f)
}

#[rustfmt::skip]
#[path = "generated/normal_shock.rs"]
mod forms;
pub use forms::*;

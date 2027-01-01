//! The Mach number of Rayleigh flow from a ratio to the sonic state.
//!
//! The specification is in `spec/rayleigh_inverse.yaml`; the tests are in
//! `tests/rayleigh_inverse.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn rayleigh_mach_from_total_temperature_ratio<T: Float>(gamma: T, ratio: T, regime: Regime) -> Result<T, Error>
//! pub fn rayleigh_mach_from_total_pressure_ratio<T: Float>(gamma: T, ratio: T, regime: Regime) -> Result<T, Error>
//! pub fn rayleigh_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (column `branch`: `subsonic` or `supersonic` where the function has a
//! regime).
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `ratio` finite and at least 0
//! (`crate::error::check_non_negative("ratio", ratio)`). `Error::NoValue` where no Mach
//! number of the branch gives the ratio: `T0/T0*` above 1, or (supersonic) at or below
//! `(g^2 - 1) / g^2`; `p0/p0*` below 1, or (subsonic) above its value at Mach 0; `p/p*` of 0
//! or above `g + 1`.
//!
//! Method (design points C6 and C9 of `PLAN.md`), `g = gamma`:
//!
//! ```text
//! T0/T0*:  ratio == 1 gives 1; with f(m) = crate::rayleigh::rayleigh_total_temperature_ratio(gamma, m),
//!          Regime::Subsonic:   ratio == 0 gives 0; else solve_monotone(f, 0, 1, Grow::No, ratio)
//!          Regime::Supersonic: solve_monotone(f, 1, 2, Grow::Up, ratio)
//! p0/p0*:  ratio == 1 gives 1; with f(m) = crate::rayleigh::rayleigh_total_pressure_ratio(gamma, m),
//!          Regime::Subsonic:   solve_monotone(f, 0, 1, Grow::No, ratio)
//!          Regime::Supersonic: solve_monotone(f, 1, 2, Grow::Up, ratio)
//! p/p*:    M = sqrt(((g + 1) / ratio - 1) / g)
//! ```
//!
//! `solve_monotone` is `crate::solve::solve_monotone`; it gives `Error::NoValue` when the
//! ratio is outside the values of the bracket. Each result goes through
//! `crate::error::value`.

use crate::error::{Error, check_gamma, check_non_negative, value};
use crate::float::Float;
use crate::rayleigh::{rayleigh_total_pressure_ratio, rayleigh_total_temperature_ratio};
use crate::regime::Regime;
use crate::solve::{Grow, solve_monotone};

/// Use this to find the Mach number when you know how close the stagnation temperature is to its
/// value at Mach 1. One value fits two Mach numbers, so you choose one.
///
/// The Mach number from the Rayleigh stagnation-temperature ratio `T0/T0*`.
///
/// Solves `ratio = 2 (gamma + 1) M^2 (1 + (gamma - 1) M^2 / 2) / (1 + gamma M^2)^2`
/// on the chosen branch. `gamma` must be finite and greater than 1, then `ratio`
/// finite and at least 0. The subsonic range is `[0, 1]`; the supersonic range is
/// `((gamma^2 - 1) / gamma^2, 1]`. Both branches give exactly 1 for ratio 1.
///
/// # Usage
///
/// Use when you know `T0/T0*`. `gamma`: finite, greater than 1. `ratio`: no unit, at least 0.
/// Subsonic range of `ratio`: `[0, 1]`. Supersonic: `((gamma^2 - 1) / gamma^2, 1]`.
/// Choose `regime` with care: both branches can accept one ratio. Do not pass static `T/T*`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"ratio"` (checked in that order): not finite, `gamma <= 1`
/// or `ratio < 0`;
/// [`Error::NoValue`] for a ratio outside the branch range or a nonfinite result;
/// [`Error::NoConvergence`] if the solver reaches its step limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{rayleigh_mach_from_total_temperature_ratio, Regime};
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let ratio = 96.0 / 121.0;
///     let mach = rayleigh_mach_from_total_temperature_ratio(1.4_f64, ratio, Regime::Supersonic)?;
///     assert!((mach - 2.0).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`rayleigh_total_temperature_ratio`]: the forward function.
/// - [`rayleigh_mach_from_total_pressure_ratio`]: `M` from `p0/p0*`.
/// - [`rayleigh_mach_from_pressure_ratio`]: `M` from `p/p*`, with no branch.
///
/// # How it fits
///
/// Use [`crate::rayleigh::rayleigh_total_temperature_ratio`] for the forward heating calculation.
///
/// The result is the Mach number on the chosen heating-flow branch. The solver narrows an interval
/// whose total-temperature ratios surround the input. The [Illinois false-position
/// method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. The subsonic ratio
/// ranges from zero to one, while the supersonic ratio must exceed its infinite-speed limit.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/rayleigh_inverse.md#rayleigh_mach_from_total_temperature_ratio`.
pub fn rayleigh_mach_from_total_temperature_ratio<T: Float>(
    gamma: T,
    ratio: T,
    regime: Regime,
) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("ratio", ratio)?;
    if ratio == T::ONE {
        return value(T::ONE);
    }
    let limit = ((gamma - T::ONE) / gamma) * ((gamma + T::ONE) / gamma);
    if ratio > T::ONE || (regime == Regime::Supersonic && ratio <= limit) {
        return Err(Error::NoValue {
            reason: "no Mach number of the branch gives the temperature ratio",
        });
    }
    if regime == Regime::Subsonic && ratio == T::ZERO {
        return value(T::ZERO);
    }
    // Near Mach 0, ratio = 2 (g + 1) M^2 (1 + O(M^2)), and M^2 is of the order of the ratio.
    // Below EPSILON^2 the correction is far under one ulp, so the leading term is the
    // answer. The bracket solver cannot resolve subnormal ratios (finding F2). Take the
    // square root of the ratio first so a subnormal ratio is not divided.
    if regime == Regime::Subsonic && ratio < T::EPSILON * T::EPSILON {
        let scale = T::TWO * (gamma + T::ONE);
        return value(ratio.sqrt() / scale.sqrt());
    }
    let f = |mach| rayleigh_total_temperature_ratio(gamma, mach);
    let mach = match regime {
        Regime::Subsonic => solve_monotone(f, T::ZERO, T::ONE, Grow::No, ratio)?,
        Regime::Supersonic => solve_monotone(f, T::ONE, T::TWO, Grow::Up, ratio)?,
    };
    value(mach)
}

/// Use this to find the Mach number when you know the stagnation pressure compared with its value
/// at Mach 1. One value fits two Mach numbers, so you choose one.
///
/// The Mach number from the Rayleigh stagnation-pressure ratio `p0/p0*`.
///
/// Solves `ratio = p * ((2 + (gamma - 1) M^2) / (gamma + 1))^(gamma / (gamma - 1))`,
/// where `p = (gamma + 1) / (1 + gamma M^2)`,
/// on the chosen branch. `gamma` must be finite and greater than 1, then `ratio`
/// finite and at least 0. The ratio must be at least 1; on the subsonic branch
/// it must not exceed the forward ratio at Mach 0. Ratio 1 gives exactly Mach 1.
///
/// # Usage
///
/// Use when you know `p0/p0*`. `gamma`: finite, greater than 1. `ratio`: no unit, at least 1.
/// Subsonic: `ratio` must not exceed the forward ratio at Mach 0.
/// Choose `regime` with care: both branches can accept one ratio. Do not pass static `p/p*`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"ratio"` (checked in that order): not finite, `gamma <= 1`
/// or `ratio < 0`;
/// [`Error::NoValue`] for a ratio outside the branch range or a nonfinite result;
/// [`Error::NoConvergence`] if the solver reaches its step limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{rayleigh_mach_from_total_pressure_ratio, rayleigh_total_pressure_ratio, Regime};
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let ratio = rayleigh_total_pressure_ratio(1.4_f64, 2.0)?;
///     let mach = rayleigh_mach_from_total_pressure_ratio(1.4, ratio, Regime::Supersonic)?;
///     assert!((mach - 2.0).abs() < 1e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`rayleigh_total_pressure_ratio`]: the forward function.
/// - [`rayleigh_mach_from_total_temperature_ratio`]: `M` from `T0/T0*`.
/// - [`rayleigh_mach_from_pressure_ratio`]: `M` from `p/p*`, with no branch.
///
/// # How it fits
///
/// Use [`crate::rayleigh::rayleigh_total_pressure_ratio`] for the forward calculation and the subsonic endpoint.
///
/// The result is the Mach number that gives the supplied pressure-at-rest ratio. The solver narrows
/// an interval on the chosen side of Mach 1. The [Illinois false-position
/// method](https://en.wikipedia.org/wiki/Regula_falsi) supplies the method. Ratios below one have
/// no solution, and the subsonic branch cannot exceed its value at Mach 0.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/rayleigh_inverse.md#rayleigh_mach_from_total_pressure_ratio`.
pub fn rayleigh_mach_from_total_pressure_ratio<T: Float>(
    gamma: T,
    ratio: T,
    regime: Regime,
) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("ratio", ratio)?;
    if ratio == T::ONE {
        return value(T::ONE);
    }
    if ratio < T::ONE {
        return Err(Error::NoValue {
            reason: "the total pressure ratio must be at least 1",
        });
    }
    // The float value at Mach 0 can fall on the other side of the exact limit from the
    // fixture row (one ulp). Compare with the exact limit, then solve.
    if regime == Regime::Subsonic && ratio_above_mach0_total_pressure(gamma, ratio) {
        return Err(Error::NoValue {
            reason: "no Mach number of the branch gives the total pressure ratio",
        });
    }
    let (lo, hi, grow) = match regime {
        Regime::Subsonic => (T::ZERO, T::ONE, Grow::No),
        Regime::Supersonic => (T::ONE, T::TWO, Grow::Up),
    };
    let mach = match solve_monotone(|mach| total_pressure_at(gamma, mach), lo, hi, grow, ratio) {
        Ok(mach) => mach,
        // f(0) can sit one ulp under the true limit. A ratio in that gap is still
        // attainable, and its Mach is inside the fixture bound of zero.
        Err(Error::NoValue { .. }) if regime == Regime::Subsonic => T::ZERO,
        Err(err) => return Err(err),
    };
    value(mach)
}

/// Use this to find the Mach number when you know the pressure compared with its value at Mach 1.
///
/// The Mach number from the Rayleigh pressure ratio `p/p*`.
///
/// Computes `M = sqrt(((gamma + 1) / ratio - 1) / gamma)`. `gamma` must be finite
/// and greater than 1, then `ratio` finite and at least 0. A finite Mach number
/// exists only for `0 < ratio <= gamma + 1`; the upper endpoint gives Mach 0.
///
/// # Usage
///
/// Use when you know static `p/p*`. No branch is necessary.
/// `gamma`: finite, greater than 1. `ratio`: no unit, `0 < ratio <= gamma + 1`.
/// `ratio = gamma + 1` gives Mach 0. Do not pass the stagnation ratio `p0/p0*`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"gamma"` or `"ratio"` (checked in that order): not finite, `gamma <= 1`
/// or `ratio < 0`;
/// [`Error::NoValue`] for a ratio of 0 or above `gamma + 1`, or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::rayleigh_mach_from_pressure_ratio;
///
/// fn main() -> Result<(), ricemath_fluid_compressible::Error> {
///     let mach = rayleigh_mach_from_pressure_ratio(1.4_f64, 4.0 / 11.0)?;
///     assert!((mach - 2.0).abs() < 1e-14);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`rayleigh_pressure_ratio`](crate::rayleigh_pressure_ratio): the forward function.
/// - [`rayleigh_mach_from_total_pressure_ratio`]: `M` from `p0/p0*`, on a chosen branch.
/// - [`fanno_mach_from_pressure_ratio`](crate::fanno_mach_from_pressure_ratio): `M` from `p/p*` of friction flow.
///
/// # How it fits
///
/// Use [`crate::rayleigh::rayleigh_pressure_ratio`] to calculate the pressure ratio from a known Mach number.
///
/// The result is the Mach number that gives the local pressure ratio. The calculation reverses the
/// momentum relation and takes a square root. The [Rayleigh-flow
/// relations](https://en.wikipedia.org/wiki/Rayleigh_flow) supplies the method. A ratio of gamma
/// plus one gives Mach 0, and zero pressure ratio is excluded.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/rayleigh_inverse.md#rayleigh_mach_from_pressure_ratio`.
pub fn rayleigh_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("ratio", ratio)?;
    // `limit` is gamma + 1 rounded to the type. A negative error means it rounded up,
    // so that float is already above the exact endpoint.
    let (limit, limit_err) = two_sum(gamma, T::ONE);
    if ratio == T::ZERO || ratio > limit || (ratio == limit && limit_err < T::ZERO) {
        return Err(Error::NoValue {
            reason: "no finite Mach number gives the pressure ratio",
        });
    }
    value((((gamma + T::ONE) / ratio - T::ONE) / gamma).sqrt())
}

/// `hi + lo`, with `lo` the rounding error of `hi`.
type Pair<T> = (T, T);

fn two_sum<T: Float>(a: T, b: T) -> Pair<T> {
    let s = a + b;
    let v = s - a;
    (s, (a - (s - v)) + (b - v))
}

fn two_prod<T: Float>(a: T, b: T) -> Pair<T> {
    let p = a * b;
    // Veltkamp split: 2^27 + 1 for f64, 2^12 + 1 for f32.
    let factor = T::from_f64(if T::MANTISSA_DIGITS > 30 {
        134_217_729.0
    } else {
        4_097.0
    });
    let split = |x: T| {
        let c = factor * x;
        let hi = c - (c - x);
        (hi, x - hi)
    };
    let (ah, al) = split(a);
    let (bh, bl) = split(b);
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

fn dd_add<T: Float>(x: Pair<T>, y: Pair<T>) -> Pair<T> {
    let (s, mut e) = two_sum(x.0, y.0);
    e = e + (x.1 + y.1);
    two_sum(s, e)
}

fn dd_sub<T: Float>(x: Pair<T>, y: Pair<T>) -> Pair<T> {
    dd_add(x, (-y.0, -y.1))
}

fn dd_mul<T: Float>(x: Pair<T>, y: Pair<T>) -> Pair<T> {
    let (p, mut e) = two_prod(x.0, y.0);
    e = e + (x.0 * y.1 + x.1 * y.0);
    two_sum(p, e)
}

fn dd_div<T: Float>(x: Pair<T>, y: Pair<T>) -> Pair<T> {
    let q = x.0 / y.0;
    let r = dd_sub(x, dd_mul((q, T::ZERO), y));
    two_sum(q, r.0 / y.0)
}

/// `ln 2 = 2 artanh(1/3)`.
fn dd_ln2<T: Float>() -> Pair<T> {
    let z = dd_div((T::ONE, T::ZERO), (T::from_f64(3.0), T::ZERO));
    dd_artanh_series(z)
}

/// `ln(1 + u) = 2 artanh(u / (u + 2))`, after halving until `u` is at most 1/2.
fn dd_ln1p<T: Float>(mut x: Pair<T>) -> Pair<T> {
    let mut k = T::ZERO;
    let mut steps = 0;
    while x.0 > T::HALF {
        x = dd_mul(dd_sub(x, (T::ONE, T::ZERO)), (T::HALF, T::ZERO));
        k = k + T::ONE;
        steps += 1;
        if steps > 4096 {
            break;
        }
    }
    let z = dd_div(x, dd_add(x, (T::TWO, T::ZERO)));
    let mut sum = dd_artanh_series(z);
    if k != T::ZERO {
        sum = dd_add(sum, dd_mul(dd_ln2(), (k, T::ZERO)));
    }
    sum
}

fn dd_artanh_series<T: Float>(z: Pair<T>) -> Pair<T> {
    let z2 = dd_mul(z, z);
    let mut term = z;
    let mut sum = z;
    let mut odd = T::ONE;
    let stop = T::EPSILON * T::EPSILON;
    for _ in 0..40 {
        term = dd_mul(term, z2);
        odd = odd + T::TWO;
        let piece = dd_div(term, (odd, T::ZERO));
        sum = dd_add(sum, piece);
        if piece.0.abs() <= sum.0.abs() * stop {
            break;
        }
    }
    dd_add(sum, sum)
}

fn dd_exp<T: Float>(x: Pair<T>) -> Pair<T> {
    let mut term = (T::ONE, T::ZERO);
    let mut sum = term;
    let mut n = T::ZERO;
    let stop = T::EPSILON * T::EPSILON;
    for _ in 0..60 {
        n = n + T::ONE;
        term = dd_div(dd_mul(term, x), (n, T::ZERO));
        sum = dd_add(sum, term);
        if term.0.abs() <= sum.0.abs() * stop {
            break;
        }
    }
    sum
}

/// True when `ratio` is strictly above the exact stagnation-pressure ratio at Mach 0,
/// `2 exp(-ln(1 + u) / (2 u))` with `u = (gamma - 1) / 2`.
fn ratio_above_mach0_total_pressure<T: Float>(gamma: T, ratio: T) -> bool {
    let u = dd_mul(
        dd_sub((gamma, T::ZERO), (T::ONE, T::ZERO)),
        (T::HALF, T::ZERO),
    );
    let s = dd_div(dd_ln1p(u), dd_add(u, u));
    let p0 = dd_mul((T::TWO, T::ZERO), dd_exp((-s.0, -s.1)));
    ratio > p0.0 || (ratio == p0.0 && p0.1 < T::ZERO)
}

fn total_pressure_at<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    match rayleigh_total_pressure_ratio(gamma, mach) {
        Ok(v) => Ok(v),
        // Past a moderate Mach number the forward formula overflows while the true ratio
        // is still finite (f32, gamma near 1). A ceiling above every finite target keeps
        // the supersonic bracket monotone so the solver can still land on the root.
        Err(Error::NoValue { .. }) => Ok(T::MAX),
        Err(err) => Err(err),
    }
}

#[rustfmt::skip]
#[path = "generated/rayleigh_inverse.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{
        dd_artanh_series, dd_exp, dd_ln1p, dd_mul, ratio_above_mach0_total_pressure, two_prod,
    };
    use crate::float::Float;

    #[test]
    fn split_product_preserves_the_rounding_residual() {
        // (1 + 2^-27)^2 = 1 + 2^-26 + 2^-54, exactly.
        let a = 1.0 + libm::scalbn(1.0, -27);
        for exponent in [0, 100, -100] {
            let (hi, lo) = two_prod(libm::scalbn(a, exponent), libm::scalbn(a, -exponent));
            assert_eq!(hi, 1.0 + libm::scalbn(1.0, -26));
            assert_eq!(lo, libm::scalbn(1.0, -54));
        }
        // The f32 split must preserve the corresponding 2^-26 residual.
        let a = 1.0_f32 + libm::scalbnf(1.0, -13);
        for exponent in [0, 20, -20] {
            let (hi, lo) = two_prod(libm::scalbnf(a, exponent), libm::scalbnf(a, -exponent));
            assert_eq!(hi, 1.0 + libm::scalbnf(1.0, -12));
            assert_eq!(lo, libm::scalbnf(1.0, -26));
        }
    }

    #[test]
    fn multiplication_keeps_both_cross_terms() {
        let tiny = libm::scalbn(1.0, -54);
        let result = dd_mul((1.0, tiny), (1.0, tiny * 2.0));
        assert_eq!(result, (1.0 + tiny * 4.0, -tiny));
    }

    fn close_pair(actual: (f64, f64), expected: f64) {
        assert!(
            Float::abs((actual.0 - expected) + actual.1) < 1e-29 * expected.max(1.0),
            "{actual:?}"
        );
    }

    #[test]
    fn logarithm_reduction_and_series_keep_double_precision() {
        // exp(ln(1 + x)) = 1 + x, including the reduction boundary x = 1/2.
        for x in [0.0, 0.5, 1.0, 3.0, 15.0, 1023.0] {
            close_pair(dd_exp(dd_ln1p((x, 0.0))), 1.0 + x);
        }
        // 2 artanh(1/3) = ln 2; the low part of 1/3 is obtained by division.
        let third = super::dd_div((1.0, 0.0), (3.0, 0.0));
        close_pair(dd_exp(dd_artanh_series(third)), 2.0);
    }

    #[test]
    fn exponential_reciprocals_keep_the_low_part() {
        let positive = dd_exp((0.5_f64, 0.0));
        let negative = dd_exp((-0.5_f64, 0.0));
        close_pair(dd_mul(positive, negative), 1.0);
    }

    #[test]
    fn mach_zero_pressure_limit_has_an_exact_side() {
        // gamma = 3 gives u = 1 and p0/p0* = sqrt(2).
        // Squaring the adjacent f64/f32 floats as exact integers places the
        // lower float below sqrt(2), and the next float above it.
        let lower = f64::from_bits(0x3ff6_a09e_667f_3bcc);
        let upper = f64::from_bits(lower.to_bits() + 1);
        assert!(!ratio_above_mach0_total_pressure(3.0, lower));
        assert!(ratio_above_mach0_total_pressure(3.0, upper));
        let lower = f32::from_bits(0x3fb5_04f3);
        let upper = f32::from_bits(lower.to_bits() + 1);
        assert!(!ratio_above_mach0_total_pressure(3.0_f32, lower));
        assert!(ratio_above_mach0_total_pressure(3.0_f32, upper));
    }

    #[test]
    fn mach_zero_pressure_limit_at_an_exact_dyadic_value_is_not_above() {
        // With u = -1/(2n), 2 exp(-ln(1 + u) / (2 u)) = 2 ((2n - 1) / (2n))^n exactly.
        // For 2n = 2 and 8 that value is a float: gamma = 1 + 2u gives 0 -> 1 and
        // 3/4 -> 2401/2048. The helper takes any gamma (the public callers check gamma
        // first). A ratio equal to the exact limit is not strictly above it; the next
        // float is. This guards the sides of the limit; the computed pair at these
        // points does not have a high part equal to the ratio with a zero low part.
        let cases: [(f64, f64); 2] = [(0.0, 1.0), (0.75, 2401.0 / 2048.0)];
        let seen = cases.map(|(gamma, exact)| {
            let next = f64::from_bits(exact.to_bits() + 1);
            (
                gamma,
                ratio_above_mach0_total_pressure(gamma, exact),
                ratio_above_mach0_total_pressure(gamma, next),
            )
        });
        assert!(seen.iter().all(|&(_, at, above)| !at && above), "{seen:?}");
    }

    // Independent fixed-point exponential bounds invert exp to bound ln(3/2).
    // Q124 products retain 124 fractional bits using an exact 256-bit product.
    fn fixed_mul(a: u128, b: u128) -> u128 {
        let mask = u128::from(u64::MAX);
        let (al, ah) = (a & mask, a >> 64);
        let (bl, bh) = (b & mask, b >> 64);
        let (cross_a, cross_b) = (al * bh, ah * bl);
        let middle = ((al * bl) >> 64) + (cross_a & mask) + (cross_b & mask);
        let high = ah * bh + (cross_a >> 64) + (cross_b >> 64) + (middle >> 64);
        (high << 4) | ((middle & mask) >> 60)
    }

    fn fixed_exp(x: u128) -> u128 {
        let mut term = 1_u128 << 124;
        let mut sum = term;
        for n in 1..=40 {
            term = fixed_mul(term, x) / n;
            sum += term;
        }
        sum
    }

    fn fixed_float(x: f64) -> i128 {
        let bits = x.to_bits();
        let exponent = i32::try_from((bits >> 52) & 2047).unwrap() - 1023;
        let mantissa = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
        let magnitude = i128::from(mantissa) << u32::try_from(exponent + 72).unwrap();
        if bits >> 63 == 0 {
            magnitude
        } else {
            -magnitude
        }
    }

    #[test]
    fn logarithm_boundary_matches_independent_exponential_bounds() {
        // Each truncated Q124 Taylor operation rounds downward. For x < 1/2,
        // each term's error is below three units; 256 units bound all 40 terms
        // and the omitted positive tail. The resulting root interval is narrower
        // than an ulp of the logarithm's residual component.
        let target = 3_u128 << 123;
        let (mut lo, mut hi) = (0_u128, 1_u128 << 123);
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if fixed_exp(mid) < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let actual = dd_ln1p((0.5_f64, 0.0));
        let error = fixed_float(actual.0) + fixed_float(actual.1) - i128::try_from(lo).unwrap();
        let exponent = i32::try_from((actual.1.to_bits() >> 52) & 2047).unwrap() - 1023;
        let ulp = 1_i128 << u32::try_from(exponent + 72).unwrap();
        assert!(
            error.abs() + 256 <= ulp,
            "{actual:?} error={error} ulp={ulp}"
        );
    }

    fn integer_product(factors: impl Iterator<Item = u64>) -> [u64; 8] {
        let mut limbs = [0_u64; 8];
        limbs[0] = 1;
        for factor in factors {
            let mut carry = 0_u128;
            for limb in &mut limbs {
                let product = u128::from(*limb) * u128::from(factor) + carry;
                *limb = u64::try_from(product & u128::from(u64::MAX)).unwrap();
                carry = product >> 64;
            }
            assert_eq!(carry, 0);
        }
        limbs.reverse();
        limbs
    }

    fn endpoint_mantissa(a: u32, b: u32, digits: u32) -> u64 {
        // For gamma = a/b, the exact endpoint r satisfies
        // r^(a-b) (a+b)^b = 2^a b^b. Integer comparisons avoid logs.
        let power = a - b;
        let rhs = integer_product(
            core::iter::repeat_n(2, usize::try_from(a + digits * power).unwrap()).chain(
                core::iter::repeat_n(u64::from(b), usize::try_from(b).unwrap()),
            ),
        );
        let mut lo = 1_u64 << digits;
        let mut hi = 2_u64 << digits;
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            let lhs = integer_product(
                core::iter::repeat_n(mid, usize::try_from(power).unwrap()).chain(
                    core::iter::repeat_n(u64::from(a + b), usize::try_from(b).unwrap()),
                ),
            );
            if lhs < rhs {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }

    #[test]
    fn pressure_endpoint_sides_match_exact_integer_powers() {
        for b in [1_u32, 2, 4, 8, 16] {
            for power in 1..=6 {
                let a = b + power;
                let gamma = f64::from(a) / f64::from(b);
                let mantissa = endpoint_mantissa(a, b, 23);
                let bits = u32::try_from(mantissa).unwrap() + (126_u32 << 23);
                let lower = f32::from_bits(bits);
                let upper = f32::from_bits(bits + 1);
                let gamma32 =
                    f32::from(u16::try_from(a).unwrap()) / f32::from(u16::try_from(b).unwrap());
                assert!(!ratio_above_mach0_total_pressure(gamma32, lower), "{a}/{b}");
                assert!(ratio_above_mach0_total_pressure(gamma32, upper), "{a}/{b}");
                {
                    let mantissa = endpoint_mantissa(a, b, 52);
                    let bits = mantissa + (1022_u64 << 52);
                    assert!(
                        !ratio_above_mach0_total_pressure(gamma, f64::from_bits(bits)),
                        "{a}/{b}"
                    );
                    assert!(
                        ratio_above_mach0_total_pressure(gamma, f64::from_bits(bits + 1)),
                        "{a}/{b}"
                    );
                }
            }
        }
    }
}

//! Gas compression work and outlet temperature: isothermal and isentropic work, the outlet
//! temperature, the polytropic exponent and efficiency, and the power.
//!
//! The specification is in `spec/compression.yaml`; the tests are in
//! tests: `tests/compression.rs`, reference values from `tools/oracle/gen_pipeline.py`.
//!
//! Public functions:
//!
//! ```text
//! pub fn isothermal_work_compression<T: Float>(p1, p2, t, z) -> Result<T, Error>
//! pub fn isentropic_work_compression<T: Float>(t1, k, p1, p2, z, eta) -> Result<T, Error>
//! pub fn isentropic_t_rise_compression<T: Float>(t1, p1, p2, k, eta) -> Result<T, Error>
//! pub fn polytropic_exponent<T: Float>(k, eta_p) -> Result<T, Error>
//! pub fn polytropic_efficiency_from_exponent<T: Float>(k, n) -> Result<T, Error>
//! pub fn isentropic_efficiency_from_polytropic<T: Float>(pressure_ratio, k, eta_p) -> Result<T, Error>
//! pub fn polytropic_efficiency_from_isentropic<T: Float>(pressure_ratio, k, eta_s) -> Result<T, Error>
//! pub fn compression_power<T: Float>(work_per_mol, molar_flow) -> Result<T, Error>
//! pub fn compression_power_mass<T: Float>(work_per_mol, molar_mass, mass_flow) -> Result<T, Error>
//! pub fn isothermal_work_compression_u / isentropic_work_compression_u
//! ```
//!
//! Units (SI): pressure in Pa, temperature in K, work in J/mol, molar flow in mol/s, molar mass
//! in kg/mol, mass flow in kg/s, power in W. `z` is the compressibility factor, `k` the ratio of
//! specific heats, `eta` the isentropic efficiency in (0, 1], `eta_p` the polytropic efficiency in
//! (0, 1]. The gas constant is `R = 8.31446261815324` J/(mol K) (exact from the SI definitions).
//!
//! ```text
//! isothermal  w = Z R T ln(P2/P1)
//! isentropic  w = (k/(k-1)) Z R T1 [(P2/P1)^((k-1)/k) - 1] / eta
//! outlet      T2 = T1 + T1 [(P2/P1)^((k-1)/k) - 1] / eta
//! polytropic  n = k eta_p / (1 - k (1 - eta_p))
//! efficiency  eta_s = [PR^((k-1)/k) - 1] / [PR^((k-1)/(k eta_p)) - 1]   (derived for this task)
//! ```
//!
//! The inverse of the last relation is a bisection of `eta_p` on `(0, 1]`. The `_u` and
//! `_propagate` forms of the two work functions use exact derivatives and uncorrelated inputs.
//!
//! # Left out
//!
//! `_u` forms of the outlet temperature, the polytropic functions and the power (the same first-order
//! rule applies; later tasks add them), real-gas `k(T)`, and multi-stage compression.

pub use crate::uncertain_rest::{
    compression_power_mass_u, compression_power_u, isentropic_efficiency_from_polytropic_u,
    isentropic_t_rise_compression_u, polytropic_efficiency_from_exponent_u,
    polytropic_efficiency_from_isentropic_u, polytropic_exponent_u,
};

use crate::error::{Error, check_positive, value};
use crate::float::Float;
use crate::uncertain::{Propagated, Uncertain, UncertainError, finish};

/// The gas constant `R` in J/(mol K), exact from the SI definitions.
pub const GAS_CONSTANT: f64 = 8.314_462_618_153_24;

fn check_k<T: Float>(k: T) -> Result<(), Error> {
    if k.is_finite() && k > T::ONE {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "k",
            reason: "must be finite and greater than 1",
        })
    }
}

fn check_eta<T: Float>(name: &'static str, e: T) -> Result<(), Error> {
    if e.is_finite() && e > T::ZERO && e <= T::ONE {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite, greater than 0 and at most 1",
        })
    }
}

/// Use this to find the work of isothermal compression of a real gas in J/mol:
/// `Z R T ln(P2/P1)`. Input: `p1`, `p2` in Pa, `t` in K, `z`, all finite and greater than 0.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the argument; [`Error::NoValue`] for a result that is
/// not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::isothermal_work_compression;
/// let w = isothermal_work_compression(1e5_f64, 1e6, 300.0, 1.0).unwrap();
/// assert!((w - 5_743.427_304_244_769).abs() < 1e-8);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/compression.md#isothermal_work_compression`.
pub fn isothermal_work_compression<T: Float>(p1: T, p2: T, t: T, z: T) -> Result<T, Error> {
    check_positive("p1", p1)?;
    check_positive("p2", p2)?;
    check_positive("t", t)?;
    check_positive("z", z)?;
    value(z * T::from_f64(GAS_CONSTANT) * t * (p2 / p1).ln())
}

/// Use this to find the work of isentropic compression in J/mol with the isentropic efficiency
/// `eta`: `(k/(k-1)) Z R T1 [(P2/P1)^((k-1)/k) - 1] / eta`. Input: `t1` in K, `k` above 1, `p1`,
/// `p2` in Pa, `z` above 0, `eta` in (0, 1].
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`Error::InvalidInput`] (names `t1`, `k`, `p1`, `p2`, `z`, `eta`); [`Error::NoValue`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::isentropic_work_compression;
/// let w = isentropic_work_compression(300.0_f64, 1.4, 1e5, 1e6, 1.0, 0.78).unwrap();
/// assert!((w - 10_416.876_986_384_483).abs() < 1e-7);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/compression.md#isentropic_work_compression`.
pub fn isentropic_work_compression<T: Float>(
    t1: T,
    k: T,
    p1: T,
    p2: T,
    z: T,
    eta: T,
) -> Result<T, Error> {
    check_positive("t1", t1)?;
    check_k(k)?;
    check_positive("p1", p1)?;
    check_positive("p2", p2)?;
    check_positive("z", z)?;
    check_eta("eta", eta)?;
    let a = (k - T::ONE) / k;
    let m = (a * (p2 / p1).ln()).exp_m1();
    value(z * T::from_f64(GAS_CONSTANT) * t1 * m / (a * eta))
}

/// Use this to find the outlet temperature in K of isentropic compression with the efficiency
/// `eta`: `T1 + T1 [(P2/P1)^((k-1)/k) - 1] / eta`.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`Error::InvalidInput`] (names `t1`, `p1`, `p2`, `k`, `eta`); [`Error::NoValue`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::isentropic_t_rise_compression;
/// let t = isentropic_t_rise_compression(286.8_f64, 54050.0, 432400.0, 1.4, 1.0).unwrap();
/// assert!((t - 519.5230938217769).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/compression.md#isentropic_t_rise_compression`.
pub fn isentropic_t_rise_compression<T: Float>(
    t1: T,
    p1: T,
    p2: T,
    k: T,
    eta: T,
) -> Result<T, Error> {
    check_positive("t1", t1)?;
    check_positive("p1", p1)?;
    check_positive("p2", p2)?;
    check_k(k)?;
    check_eta("eta", eta)?;
    let a = (k - T::ONE) / k;
    let m = (a * (p2 / p1).ln()).exp_m1();
    value(t1 + t1 * m / eta)
}

/// Use this to find the polytropic exponent `n = k eta_p / (1 - k (1 - eta_p))` of a compression
/// with the polytropic efficiency `eta_p`. Input: `k` above 1, `eta_p` in (0, 1].
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`k`, `eta_p`); [`Error::NoValue`] when `1 - k (1 - eta_p) <= 0`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::polytropic_exponent;
/// let n = polytropic_exponent(1.4_f64, 0.78).unwrap();
/// assert!((n - 1.5780346820809246).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/compression.md#polytropic_exponent`.
pub fn polytropic_exponent<T: Float>(k: T, eta_p: T) -> Result<T, Error> {
    check_k(k)?;
    check_eta("eta_p", eta_p)?;
    let den = T::ONE - k * (T::ONE - eta_p);
    if den <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the exponent is not finite or negative for this efficiency",
        });
    }
    value(k * eta_p / den)
}

/// Use this to find the polytropic efficiency `eta_p = n (k - 1) / (k (n - 1))` from the
/// exponent `n` (the inverse of [`polytropic_exponent`]). Input: `k` above 1, `n` above 1.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`k`, `n`); [`Error::NoValue`] when the efficiency is not in (0, 1].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::polytropic_efficiency_from_exponent;
/// let e = polytropic_efficiency_from_exponent(1.4_f64, 1.5780346820809246).unwrap();
/// assert!((e - 0.78).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/compression.md#polytropic_efficiency_from_exponent`.
pub fn polytropic_efficiency_from_exponent<T: Float>(k: T, n: T) -> Result<T, Error> {
    check_k(k)?;
    if !(n.is_finite() && n > T::ONE) {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "must be finite and greater than 1",
        });
    }
    let e = n * (k - T::ONE) / (k * (n - T::ONE));
    if !(e > T::ZERO && e <= T::ONE) {
        return Err(Error::NoValue {
            reason: "the efficiency is not in (0, 1] for this exponent",
        });
    }
    value(e)
}

fn check_pr<T: Float>(pr: T) -> Result<(), Error> {
    if pr.is_finite() && pr > T::ONE {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "pressure_ratio",
            reason: "must be finite and greater than 1",
        })
    }
}

fn eta_s_of<T: Float>(pr: T, k: T, eta_p: T) -> T {
    let l = pr.ln();
    let a = (k - T::ONE) / k;
    (a * l).exp_m1() / (a * l / eta_p).exp_m1()
}

/// Use this to find the isentropic efficiency from the polytropic efficiency:
/// `[PR^((k-1)/k) - 1] / [PR^((k-1)/(k eta_p)) - 1]` (derived for this task). Input:
/// `pressure_ratio` above 1, `k` above 1, `eta_p` in (0, 1].
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`pressure_ratio`, `k`, `eta_p`); [`Error::NoValue`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::isentropic_efficiency_from_polytropic;
/// let e = isentropic_efficiency_from_polytropic(10.0_f64, 1.4, 0.78).unwrap();
/// assert!((e - 0.7027614191263859).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/compression.md#isentropic_efficiency_from_polytropic`.
pub fn isentropic_efficiency_from_polytropic<T: Float>(
    pressure_ratio: T,
    k: T,
    eta_p: T,
) -> Result<T, Error> {
    check_pr(pressure_ratio)?;
    check_k(k)?;
    check_eta("eta_p", eta_p)?;
    value(eta_s_of(pressure_ratio, k, eta_p))
}

/// Use this to find the polytropic efficiency from the isentropic efficiency (inverse of
/// [`isentropic_efficiency_from_polytropic`], bisection of `eta_p` on `(0, 1]`).
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`pressure_ratio`, `k`, `eta_s`); [`Error::NoValue`] when no
/// polytropic efficiency in (0, 1] gives `eta_s` (the range is `eta_s` from 0 to 1).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::*;
/// let s = isentropic_efficiency_from_polytropic(10.0_f64, 1.4, 0.78).unwrap();
/// let p = polytropic_efficiency_from_isentropic(10.0_f64, 1.4, s).unwrap();
/// assert!((p - 0.78).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/compression.md#polytropic_efficiency_from_isentropic`.
/// - Gap: no source read for the method; numeric solution or derivation not written.
pub fn polytropic_efficiency_from_isentropic<T: Float>(
    pressure_ratio: T,
    k: T,
    eta_s: T,
) -> Result<T, Error> {
    check_pr(pressure_ratio)?;
    check_k(k)?;
    check_eta("eta_s", eta_s)?;
    let mut lo = T::ZERO;
    let mut hi = T::ONE;
    for _ in 0..200 {
        let mid = lo + (hi - lo) * T::HALF;
        if mid <= lo || mid >= hi {
            break;
        }
        let s = eta_s_of(pressure_ratio, k, mid);
        if !s.is_finite() || s < eta_s {
            // a very small eta_p overflows the exponent and gives 0 or NaN: the root is above
            lo = mid;
        } else {
            hi = mid;
        }
    }
    value(lo + (hi - lo) * T::HALF)
}

/// Use this to find the compressor power in W: `work_per_mol` in J/mol times `molar_flow` in mol/s.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`work_per_mol`, `molar_flow`) when not finite or not above 0.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::compression_power;
/// assert_eq!(compression_power(1000.0_f64, 2.0), Ok(2000.0));
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/compression.md#compression_power`.
pub fn compression_power<T: Float>(work_per_mol: T, molar_flow: T) -> Result<T, Error> {
    check_positive("work_per_mol", work_per_mol)?;
    check_positive("molar_flow", molar_flow)?;
    value(work_per_mol * molar_flow)
}

/// Use this to find the compressor power in W from the work in J/mol, the molar mass in kg/mol and
/// the mass flow in kg/s: `work_per_mol * mass_flow / molar_mass`.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`work_per_mol`, `molar_mass`, `mass_flow`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::compression_power_mass;
/// assert_eq!(compression_power_mass(1000.0_f64, 0.5, 2.0), Ok(4000.0));
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/compression.md#compression_power_mass`.
pub fn compression_power_mass<T: Float>(
    work_per_mol: T,
    molar_mass: T,
    mass_flow: T,
) -> Result<T, Error> {
    check_positive("work_per_mol", work_per_mol)?;
    check_positive("molar_mass", molar_mass)?;
    check_positive("mass_flow", mass_flow)?;
    value(work_per_mol * mass_flow / molar_mass)
}

/// The uncertain form of [`isothermal_work_compression`]: values and standard deviations of
/// `[p1, p2, t, z]`, an optional correlation matrix, and the full gradient.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`UncertainError::Plain`], [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::isothermal_work_compression_propagate;
/// let p = isothermal_work_compression_propagate([1e5_f64, 1e6, 300.0, 1.0], [0.0, 0.0, 3.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Same method as `isothermal_work_compression`.
pub fn isothermal_work_compression_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [p1, p2, t, z] = values;
    let w = isothermal_work_compression(p1, p2, t, z)?;
    let wf = w.to_f64();
    let grad = [
        -wf / (p1.to_f64() * (p2 / p1).ln().to_f64()),
        wf / (p2.to_f64() * (p2 / p1).ln().to_f64()),
        wf / t.to_f64(),
        wf / z.to_f64(),
    ];
    finish(
        w,
        grad,
        values,
        std_devs,
        correlation,
        ["p1", "p2", "t", "z"],
        [None; 4],
    )
}

/// Use this for [`isothermal_work_compression`] with a standard deviation (inputs `p1`, `p2`, `t`,
/// `z` uncorrelated).
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// As [`isothermal_work_compression_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::isothermal_work_compression_u;
/// let r = isothermal_work_compression_u([1e5_f64, 1e6, 300.0, 1.0], [0.0, 0.0, 3.0, 0.0]).unwrap();
/// assert!((r.std_dev / r.value - 0.01).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Same method as `isothermal_work_compression`.
pub fn isothermal_work_compression_u<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
) -> Result<Uncertain<T>, UncertainError> {
    Ok(isothermal_work_compression_propagate(values, std_devs, None)?.output)
}

/// The lower-level uncertain form of [`isentropic_work_compression`]: values and standard
/// deviations of `[t1, k, p1, p2, z, eta]`.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`UncertainError::Plain`], [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::isentropic_work_compression_propagate;
/// let p = isentropic_work_compression_propagate([300.0_f64, 1.4, 1e5, 1e6, 1.0, 0.78], [0.0, 0.0, 0.0, 0.0, 0.0, 0.01], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Same method as `isentropic_work_compression`.
pub fn isentropic_work_compression_propagate<T: Float>(
    values: [T; 6],
    std_devs: [T; 6],
    correlation: Option<&[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [t1, k, p1, p2, z, eta] = values;
    let w = isentropic_work_compression(t1, k, p1, p2, z, eta)?;
    let (wf, kf) = (w.to_f64(), k.to_f64());
    let lr = (p2 / p1).ln().to_f64();
    let a = (kf - 1.0) / kf;
    let pa = (a * lr).exp(); // PR^a
    // d w / d a at fixed k factor: w = Z R T1 (pa - 1) / (a eta)
    let dw_da = wf * (lr * pa / (pa - 1.0) - 1.0 / a);
    let da_dk = 1.0 / (kf * kf);
    let dw_dlr = wf * a * pa / (pa - 1.0);
    let grad = [
        wf / t1.to_f64(),
        dw_da * da_dk,
        -dw_dlr / p1.to_f64(),
        dw_dlr / p2.to_f64(),
        wf / z.to_f64(),
        -wf / eta.to_f64(),
    ];
    finish(
        w,
        grad,
        values,
        std_devs,
        correlation,
        ["t1", "k", "p1", "p2", "z", "eta"],
        [None; 6],
    )
}

/// Use this for [`isentropic_work_compression`] with a standard deviation (uncorrelated inputs
/// `[t1, k, p1, p2, z, eta]`).
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// As [`isentropic_work_compression_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::compression::isentropic_work_compression_u;
/// let r = isentropic_work_compression_u([300.0_f64, 1.4, 1e5, 1e6, 1.0, 0.78], [1.0, 0.0, 0.0, 0.0, 0.0, 0.0]).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Same method as `isentropic_work_compression`.
pub fn isentropic_work_compression_u<T: Float>(
    values: [T; 6],
    std_devs: [T; 6],
) -> Result<Uncertain<T>, UncertainError> {
    Ok(isentropic_work_compression_propagate(values, std_devs, None)?.output)
}

#[rustfmt::skip]
#[path = "generated/compression.rs"]
mod forms;
pub use forms::*;

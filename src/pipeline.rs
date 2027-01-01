//! Named gas-pipeline flow formulas (Weymouth, Panhandle A and B, Spitzglass for high
//! pressure, Oliphant, Fritzsche, Muller and IGT), their inverses, and the flow with its
//! uncertainty from the uncertain inputs.
//!
//! The specification is in `spec/pipeline.yaml`; the tests are in
//! `tests/pipeline.rs`, reference values from `tools/oracle/gen_pipeline.py`.
//!
//! Public functions:
//!
//! ```text
//! pub fn pipeline_flow<T: Float>(formula, &PipelineInput<T>) -> Result<T, Error>
//! pub fn pipeline_flow_all<T: Float>(&PipelineInput<T>, out: &mut [T; 8]) -> Result<(), Error>
//! pub fn pipeline_inlet_pressure<T: Float>(formula, &PipelineInput<T>, q: T) -> Result<T, Error>
//! pub fn pipeline_outlet_pressure<T: Float>(formula, &PipelineInput<T>, q: T) -> Result<T, Error>
//! pub fn pipeline_length<T: Float>(formula, &PipelineInput<T>, q: T) -> Result<T, Error>
//! pub fn pipeline_diameter<T: Float>(formula, &PipelineInput<T>, q: T) -> Result<T, Error>
//! pub fn pipeline_flow_u<T: Float>(formula, &PipelineInput<T>, &PipelineStdDev<T>) -> Result<Uncertain<T>, UncertainError>
//! pub fn pipeline_flow_propagate<T: Float>(formula, &PipelineInput<T>, [T; 11], Option<&[[T; 11]; 11]>) -> Result<Propagated<T, 11>, UncertainError>
//! pub fn pipeline_flow_budget<T: Float>(formula, &PipelineInput<T>, &PipelineStdDev<T>) -> Result<[T; 11], UncertainError>
//! ```
//!
//! # Units (SI)
//!
//! `Q` is the volume flow in m^3/s at the standard state (`t_std`, `p_std`); `D` the inner
//! diameter in m; `L` the length in m; `p1`, `p2` the inlet and outlet absolute pressure in Pa;
//! `sg` the gas density relative to air; `t_avg` the mean gas temperature in K; `z_avg` the mean
//! compressibility factor; `viscosity` in Pa s; `efficiency` `E` a multiplier on `Q`.
//! With `dP2 = p1^2 - p2^2`:
//!
//! ```text
//! Weymouth   Q = 137.32958 E (Ts/Ps) [dP2/(L SG T Z)]^0.5 D^2.667
//! Panhandle A Q = 158.02053 E (Ts/Ps)^1.0788 [dP2/(L SG^0.8539 T Z)]^0.5394 D^2.6182
//! Panhandle B Q = 152.88116 E (Ts/Ps)^1.02 [dP2/(L SG^0.961 T Z)]^0.51 D^2.53
//! Spitzglass  Q = 125.1060 E (Ts/Ps) [dP2/(L SG T Z (1 + 0.09144/D + (150/127) D))]^0.5 D^2.5
//! Oliphant    Q = 84.5872 E (D^2.5 + 0.20915 D^3) (Ts/Ps) [dP2/(L SG T)]^0.5
//! Fritzsche   Q = 93.500 E (Ts/Ps) [dP2/(L SG^0.8587 T Z)]^0.538 D^2.69
//! Muller      Q = 15.7743 E (Ts/Ps) [D^2.725/(mu^0.15 SG^0.425)] [dP2/(T L Z)]^0.575
//! IGT         Q = 24.6241 E (Ts/Ps) [D^(8/3)/(mu^(1/9) SG^(4/9))] [dP2/(T L Z)]^(5/9)
//! ```
//!
//! Each formula is empirical, made for natural gas in the turbulent range. The constants are
//! rounded unit conversions of formulas in US units, so the last digits of a result depend on
//! the rounding. The defaults of [`PipelineInput::new`] are `t_std` = 288.7 K,
//! `p_std` = 101325 Pa, `z_avg` = 1, `efficiency` = 1 and `viscosity` = 1e-5 Pa s.
//!
//! # Method
//!
//! Each formula is a product of powers of the inputs, so `Q = K dP2^n` with `n` the exponent
//! of the bracket. The inverses for `dP2` (hence `p1` or `p2`) and `L` are closed forms. The
//! diameter is a closed form for the formulas with a pure power of `D`; for Spitzglass and
//! Oliphant it is found by bisection of `ln D` on `[1e-4, 1e3]` m. The relative uncertainty is the
//! root sum of the squares of (exponent times relative uncertainty); the `D` exponent of
//! Spitzglass and Oliphant is the logarithmic derivative of the formula.
//!
//! # Left out
//!
//! Elevation change, the compressibility from the gas composition, and the choice of the
//! formula for the user. Oliphant has no `Z` and `mu`; the inputs a formula does not use are
//! not checked, but a `z_avg` is still checked for Oliphant.

pub use crate::uncertain_rest_pipeline::{
    pipeline_diameter_u, pipeline_inlet_pressure_u, pipeline_length_u, pipeline_outlet_pressure_u,
};

use crate::error::{Error, check_positive, value};
use crate::float::Float;
use crate::uncertain::{Propagated, Uncertain, UncertainError, finish};

/// The named formula.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PipelineFormula {
    /// Weymouth.
    Weymouth,
    /// Panhandle A.
    PanhandleA,
    /// Panhandle B.
    PanhandleB,
    /// Spitzglass for high pressure.
    SpitzglassHigh,
    /// Oliphant.
    Oliphant,
    /// Fritzsche.
    Fritzsche,
    /// Muller.
    Muller,
    /// IGT.
    Igt,
}

/// All formulas, in the order of the enum (the order of [`pipeline_flow_all`]).
pub const PIPELINE_FORMULAS: [PipelineFormula; 8] = [
    PipelineFormula::Weymouth,
    PipelineFormula::PanhandleA,
    PipelineFormula::PanhandleB,
    PipelineFormula::SpitzglassHigh,
    PipelineFormula::Oliphant,
    PipelineFormula::Fritzsche,
    PipelineFormula::Muller,
    PipelineFormula::Igt,
];

/// The inputs of a pipeline formula (SI units, see the module doc).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PipelineInput<T> {
    /// Gas density relative to air.
    pub sg: T,
    /// Mean gas temperature in K.
    pub t_avg: T,
    /// Length in m.
    pub length: T,
    /// Inner diameter in m.
    pub diameter: T,
    /// Inlet absolute pressure in Pa.
    pub p1: T,
    /// Outlet absolute pressure in Pa.
    pub p2: T,
    /// Mean compressibility factor.
    pub z_avg: T,
    /// Pipeline efficiency factor, a multiplier on `Q`.
    pub efficiency: T,
    /// Viscosity in Pa s (used by Muller and IGT only).
    pub viscosity: T,
    /// Temperature of the standard state in K.
    pub t_std: T,
    /// Pressure of the standard state in Pa.
    pub p_std: T,
}

impl<T: Float> PipelineInput<T> {
    /// Use this to build an input with the defaults `t_std` = 288.7 K, `p_std` = 101325 Pa,
    /// `z_avg` = 1, `efficiency` = 1 and `viscosity` = 1e-5 Pa s. Change a field after it.
    ///
    /// # Usage
    ///
    /// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_compressible::pipeline::PipelineInput;
    /// let i = PipelineInput::new(0.693_f64, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6);
    /// assert_eq!((i.t_std, i.p_std, i.z_avg), (288.7, 101325.0, 1.0));
    /// ```
    ///
    /// # See also
    ///
    /// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
    #[must_use]
    pub fn new(sg: T, t_avg: T, length: T, diameter: T, p1: T, p2: T) -> Self {
        Self {
            sg,
            t_avg,
            length,
            diameter,
            p1,
            p2,
            z_avg: T::ONE,
            efficiency: T::ONE,
            viscosity: T::from_f64(1e-5),
            t_std: T::from_f64(288.7),
            p_std: T::from_f64(101_325.0),
        }
    }
}

/// Standard deviations of the inputs of [`PipelineInput`], same fields; 0 means exact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PipelineStdDev<T> {
    /// Of `sg`.
    pub sg: T,
    /// Of `t_avg` in K.
    pub t_avg: T,
    /// Of `length` in m.
    pub length: T,
    /// Of `diameter` in m.
    pub diameter: T,
    /// Of `p1` in Pa.
    pub p1: T,
    /// Of `p2` in Pa.
    pub p2: T,
    /// Of `z_avg`.
    pub z_avg: T,
    /// Of `efficiency`.
    pub efficiency: T,
    /// Of `viscosity` in Pa s.
    pub viscosity: T,
    /// Of `t_std` in K.
    pub t_std: T,
    /// Of `p_std` in Pa.
    pub p_std: T,
}

impl<T: Float> PipelineStdDev<T> {
    /// All inputs exact (every standard deviation 0).
    ///
    /// # Usage
    ///
    /// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_compressible::pipeline::PipelineStdDev;
    /// let u = PipelineStdDev::<f64>::exact();
    /// assert_eq!(u.sg, 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
    #[must_use]
    pub fn exact() -> Self {
        let z = T::ZERO;
        Self {
            sg: z,
            t_avg: z,
            length: z,
            diameter: z,
            p1: z,
            p2: z,
            z_avg: z,
            efficiency: z,
            viscosity: z,
            t_std: z,
            p_std: z,
        }
    }

    fn array(&self) -> [T; 11] {
        [
            self.sg,
            self.t_avg,
            self.length,
            self.diameter,
            self.p1,
            self.p2,
            self.z_avg,
            self.efficiency,
            self.viscosity,
            self.t_std,
            self.p_std,
        ]
    }
}

/// Names of the 11 inputs, in the order of the arrays of the `_propagate` form.
const NAMES: [&str; 11] = [
    "sg",
    "t_avg",
    "length",
    "diameter",
    "p1",
    "p2",
    "z_avg",
    "efficiency",
    "viscosity",
    "t_std",
    "p_std",
];

/// Constants of one formula: `Q = c E (Ts/Ps)^a dP2^n / (L T)^n / Z^n / SG^sg / mu^mu g(D)`.
struct Par {
    c: f64,
    a: f64,
    n: f64,
    sg: f64,
    mu: f64,
    uses_z: bool,
    /// 0: `D^d`; 1: Spitzglass; 2: Oliphant.
    kind: u8,
    d: f64,
}

fn par(f: PipelineFormula) -> Par {
    let p = |c, a, n, sg, mu, uses_z, kind, d| Par {
        c,
        a,
        n,
        sg,
        mu,
        uses_z,
        kind,
        d,
    };
    match f {
        PipelineFormula::Weymouth => p(137.329_58, 1.0, 0.5, 0.5, 0.0, true, 0, 2.667),
        PipelineFormula::PanhandleA => p(
            158.020_53,
            1.0788,
            0.5394,
            0.5394 * 0.8539,
            0.0,
            true,
            0,
            2.6182,
        ),
        PipelineFormula::PanhandleB => p(152.881_16, 1.02, 0.51, 0.51 * 0.961, 0.0, true, 0, 2.53),
        PipelineFormula::SpitzglassHigh => p(125.1060, 1.0, 0.5, 0.5, 0.0, true, 1, 2.5),
        PipelineFormula::Oliphant => p(84.5872, 1.0, 0.5, 0.5, 0.0, false, 2, 2.5),
        PipelineFormula::Fritzsche => p(93.5, 1.0, 0.538, 0.538 * 0.8587, 0.0, true, 0, 2.69),
        PipelineFormula::Muller => p(15.7743, 1.0, 0.575, 0.425, 0.15, true, 0, 2.725),
        PipelineFormula::Igt => p(
            24.6241,
            1.0,
            5.0 / 9.0,
            4.0 / 9.0,
            1.0 / 9.0,
            true,
            0,
            8.0 / 3.0,
        ),
    }
}

fn pw<T: Float>(x: T, y: f64) -> T {
    (T::from_f64(y) * x.ln()).exp()
}

/// The factor of `D` of the formula.
fn g_of_d<T: Float>(p: &Par, d: T) -> T {
    match p.kind {
        1 => {
            let h = T::ONE + T::from_f64(0.09144) / d + T::from_f64(150.0 / 127.0) * d;
            pw(d, 2.5) / h.sqrt()
        }
        2 => pw(d, 2.5) + T::from_f64(0.20915) * pw(d, 3.0),
        _ => pw(d, p.d),
    }
}

/// The logarithmic derivative `d ln g / d ln D`.
fn d_exponent<T: Float>(p: &Par, d: T) -> T {
    match p.kind {
        1 => {
            let h = T::ONE + T::from_f64(0.09144) / d + T::from_f64(150.0 / 127.0) * d;
            let dh = T::from_f64(150.0 / 127.0) * d - T::from_f64(0.09144) / d;
            T::from_f64(2.5) - T::HALF * dh / h
        }
        2 => {
            let a = pw(d, 2.5);
            let b = T::from_f64(0.20915) * pw(d, 3.0);
            (T::from_f64(2.5) * a + T::from_f64(3.0) * b) / (a + b)
        }
        _ => T::from_f64(p.d),
    }
}

/// The flow for a given `dP2`, length and diameter. No input check.
fn core<T: Float>(
    f: PipelineFormula,
    i: &PipelineInput<T>,
    dp2: T,
    l: T,
    d: T,
) -> Result<T, Error> {
    let p = par(f);
    let mut den = l * i.t_avg;
    if p.uses_z {
        den = den * i.z_avg;
    }
    let mut q = T::from_f64(p.c) * i.efficiency * pw(i.t_std / i.p_std, p.a) * pw(dp2 / den, p.n)
        / pw(i.sg, p.sg)
        * g_of_d(&p, d);
    if p.mu != 0.0 {
        q = q / pw(i.viscosity, p.mu);
    }
    value(q)
}

const SKIP_P1: u8 = 1;
const SKIP_P2: u8 = 2;
const SKIP_L: u8 = 4;
const SKIP_D: u8 = 8;

fn check<T: Float>(f: PipelineFormula, i: &PipelineInput<T>, skip: u8) -> Result<(), Error> {
    check_positive("sg", i.sg)?;
    check_positive("t_avg", i.t_avg)?;
    if skip & SKIP_L == 0 {
        check_positive("length", i.length)?;
    }
    if skip & SKIP_D == 0 {
        check_positive("diameter", i.diameter)?;
    }
    if skip & SKIP_P1 == 0 {
        check_positive("p1", i.p1)?;
    }
    if skip & SKIP_P2 == 0 {
        check_positive("p2", i.p2)?;
    }
    check_positive("z_avg", i.z_avg)?;
    check_positive("efficiency", i.efficiency)?;
    if par(f).mu != 0.0 {
        check_positive("viscosity", i.viscosity)?;
    }
    check_positive("t_std", i.t_std)?;
    check_positive("p_std", i.p_std)?;
    // A formula or a solve may ignore a field, but NaN is never a valid input.
    for (name, x) in [
        ("length", i.length),
        ("diameter", i.diameter),
        ("p1", i.p1),
        ("p2", i.p2),
        ("viscosity", i.viscosity),
    ] {
        if x.is_nan() {
            return Err(Error::InvalidInput {
                name,
                reason: "must not be NaN",
            });
        }
    }
    if skip & (SKIP_P1 | SKIP_P2) == 0 && i.p2 >= i.p1 {
        return Err(Error::InvalidInput {
            name: "p2",
            reason: "must be less than p1",
        });
    }
    Ok(())
}

fn dp2_of<T: Float>(i: &PipelineInput<T>) -> T {
    (i.p1 - i.p2) * (i.p1 + i.p2)
}

/// Use this to find the volume flow `Q` in m^3/s at the standard state in a gas pipeline.
///
/// Input: the fields of [`PipelineInput`], all finite and greater than 0, with `p2 < p1`
/// (`viscosity` is used by Muller and IGT only).
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: a field is not finite or not greater than 0 (name of the field),
///   or `p2 >= p1` (name `"p2"`).
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipeline::{PipelineFormula, PipelineInput, pipeline_flow};
/// let mut i = PipelineInput::new(0.693_f64, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6);
/// i.efficiency = 0.92;
/// let q = pipeline_flow(PipelineFormula::Weymouth, &i).unwrap();
/// assert!((q - 32.0773).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/pipeline.md#pipeline_flow`.
/// - see-also: P. M. Coelho, Considerations about equations for steady state flow in natural gas pipelines (2007); locator missing; read: nobody read it; the work is named only.
/// - Gap: empirical formulas; the paper cited by the fluids page was not read.
pub fn pipeline_flow<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<T>,
) -> Result<T, Error> {
    check(formula, input, 0)?;
    core(formula, input, dp2_of(input), input.length, input.diameter)
}

/// Use this to see the spread of the eight formulas: writes the flows in the order of the enum.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// As [`pipeline_flow`]; `out` is not changed on an error from the input check.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipeline::{PipelineInput, pipeline_flow_all};
/// let i = PipelineInput::new(0.693_f64, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6);
/// let mut out = [0.0; 8];
/// pipeline_flow_all(&i, &mut out).unwrap();
/// assert!(out.iter().all(|q| *q > 20.0 && *q < 70.0));
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Same method as `pipeline_flow`.
/// - Gap: same as `pipeline_flow`, which has no source that was read.
pub fn pipeline_flow_all<T: Float>(
    input: &PipelineInput<T>,
    out: &mut [T; 8],
) -> Result<(), Error> {
    check(PipelineFormula::Muller, input, 0)?;
    let mut tmp = [T::ZERO; 8];
    for (slot, f) in tmp.iter_mut().zip(PIPELINE_FORMULAS) {
        *slot = pipeline_flow(f, input)?;
    }
    *out = tmp;
    Ok(())
}

/// The `dP2` that gives the flow `q`, after the checks.
fn dp2_for_flow<T: Float>(f: PipelineFormula, i: &PipelineInput<T>, q: T) -> Result<T, Error> {
    check_positive("q", q)?;
    let k = core(f, i, T::ONE, i.length, i.diameter)?;
    value(pw(q / k, 1.0 / par(f).n))
}

/// Use this to find the inlet pressure `p1` in Pa that gives the flow `q` (m^3/s at the standard
/// state) with the outlet pressure `p2`. The field `p1` of the input is not used.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a field or `q` not finite and greater than 0;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipeline::*;
/// let i = PipelineInput::new(0.693_f64, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6);
/// let q = pipeline_flow(PipelineFormula::Igt, &i).unwrap();
/// let p1 = pipeline_inlet_pressure(PipelineFormula::Igt, &i, q).unwrap();
/// assert!((p1 - 9.0e6).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/pipeline.md#pipeline_inlet_pressure`.
pub fn pipeline_inlet_pressure<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<T>,
    q: T,
) -> Result<T, Error> {
    check(formula, input, SKIP_P1)?;
    let dp2 = dp2_for_flow(formula, input, q)?;
    value((input.p2 * input.p2 + dp2).sqrt())
}

/// Use this to find the outlet pressure `p2` in Pa that gives the flow `q` with the inlet
/// pressure `p1`. The field `p2` of the input is not used.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// As [`pipeline_inlet_pressure`]; [`Error::NoValue`] also when `q` is above the flow at
/// `p2 = 0`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipeline::*;
/// let i = PipelineInput::new(0.693_f64, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6);
/// let q = pipeline_flow(PipelineFormula::Weymouth, &i).unwrap();
/// let p2 = pipeline_outlet_pressure(PipelineFormula::Weymouth, &i, q).unwrap();
/// assert!((p2 - 2.0e6).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/pipeline.md#pipeline_outlet_pressure`.
pub fn pipeline_outlet_pressure<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<T>,
    q: T,
) -> Result<T, Error> {
    check(formula, input, SKIP_P2)?;
    let dp2 = dp2_for_flow(formula, input, q)?;
    let r = input.p1 * input.p1 - dp2;
    if r <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the flow is above the flow at zero outlet pressure",
        });
    }
    value(r.sqrt())
}

/// Use this to find the length `L` in m that gives the flow `q` between `p1` and `p2`. The field
/// `length` of the input is not used.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// As [`pipeline_inlet_pressure`], and `p2 >= p1` gives [`Error::InvalidInput`] `"p2"`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipeline::*;
/// let i = PipelineInput::new(0.693_f64, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6);
/// let q = pipeline_flow(PipelineFormula::PanhandleA, &i).unwrap();
/// let l = pipeline_length(PipelineFormula::PanhandleA, &i, q).unwrap();
/// assert!((l - 160000.0).abs() < 1e-6);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/pipeline.md#pipeline_length`.
pub fn pipeline_length<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<T>,
    q: T,
) -> Result<T, Error> {
    check(formula, input, SKIP_L)?;
    check_positive("q", q)?;
    let k = core(formula, input, dp2_of(input), T::ONE, input.diameter)?;
    value(pw(k / q, 1.0 / par(formula).n))
}

/// Use this to find the inner diameter `D` in m that gives the flow `q`. The field `diameter` of
/// the input is not used. Closed form, except for Spitzglass and Oliphant (bisection of `ln D`
/// on `[1e-4, 1e3]` m).
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// As [`pipeline_inlet_pressure`]; [`Error::NoValue`] when no diameter in `[1e-4, 1e3]` m gives
/// `q` (Spitzglass and Oliphant).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipeline::*;
/// let i = PipelineInput::new(0.693_f64, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6);
/// let q = pipeline_flow(PipelineFormula::Oliphant, &i).unwrap();
/// let d = pipeline_diameter(PipelineFormula::Oliphant, &i, q).unwrap();
/// assert!((d - 0.34).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/pipeline.md#pipeline_diameter`.
pub fn pipeline_diameter<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<T>,
    q: T,
) -> Result<T, Error> {
    check(formula, input, SKIP_D)?;
    check_positive("q", q)?;
    let p = par(formula);
    let dp2 = dp2_of(input);
    if p.kind == 0 {
        let k = core(formula, input, dp2, input.length, T::ONE)?;
        return value(pw(q / k, 1.0 / p.d));
    }
    let mut lo = T::from_f64(1e-4_f64.ln());
    let mut hi = T::from_f64(1e3_f64.ln());
    let h = |x: T| core(formula, input, dp2, input.length, x.exp()).map(|v| v - q);
    if h(lo)? > T::ZERO || h(hi)? < T::ZERO {
        return Err(Error::NoValue {
            reason: "no diameter between 1e-4 m and 1e3 m gives this flow",
        });
    }
    for _ in 0..200 {
        let mid = lo + (hi - lo) * T::HALF;
        if mid <= lo || mid >= hi {
            break;
        }
        if h(mid)? < T::ZERO {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    value((lo + (hi - lo) * T::HALF).exp())
}

/// Use this for the full gradient and the standard deviation of `Q`. Inputs in the order
/// `[sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std]`;
/// `correlation` is optional (identity when `None`).
///
/// The derivatives are exact: `dQ/dx = e Q / x` with `e` the exponent of `x`; for `p1` and
/// `p2`: `dQ/dp1 = n Q 2 p1 / dP2` and `dQ/dp2 = -n Q 2 p2 / dP2`.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an error of [`pipeline_flow`]; [`UncertainError::BadStdDev`]
/// for a standard deviation that is negative, infinite or NaN.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipeline::*;
/// let i = PipelineInput::new(0.693_f64, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6);
/// let mut sd = [0.0; 11];
/// sd[3] = 0.001;
/// let p = pipeline_flow_propagate(PipelineFormula::Weymouth, &i, sd, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Same method as `pipeline_flow`.
/// - Gap: empirical formulas; the paper cited by the fluids page was not read.
pub fn pipeline_flow_propagate<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<T>,
    std_devs: [T; 11],
    correlation: Option<&[[T; 11]; 11]>,
) -> Result<Propagated<T, 11>, UncertainError> {
    let q = pipeline_flow(formula, input)?;
    let p = par(formula);
    let qf = q.to_f64();
    let dp2 = dp2_of(input).to_f64();
    let v = |x: T| x.to_f64();
    let z_exp = if p.uses_z { -p.n } else { 0.0 };
    let mu_exp = -p.mu;
    let grad = [
        -p.sg * qf / v(input.sg),
        -p.n * qf / v(input.t_avg),
        -p.n * qf / v(input.length),
        qf * v(d_exponent(&p, input.diameter)) / v(input.diameter),
        p.n * qf * 2.0 * v(input.p1) / dp2,
        -p.n * qf * 2.0 * v(input.p2) / dp2,
        z_exp * qf / v(input.z_avg),
        qf / v(input.efficiency),
        mu_exp * qf / v(input.viscosity),
        p.a * qf / v(input.t_std),
        -p.a * qf / v(input.p_std),
    ];
    let values = [
        input.sg,
        input.t_avg,
        input.length,
        input.diameter,
        input.p1,
        input.p2,
        input.z_avg,
        input.efficiency,
        input.viscosity,
        input.t_std,
        input.p_std,
    ];
    finish(q, grad, values, std_devs, correlation, NAMES, [None; 11])
}

/// Use this for the flow `Q` with its standard deviation from the uncertain inputs (uncorrelated).
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// As [`pipeline_flow_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipeline::*;
/// let i = PipelineInput::new(0.693_f64, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6);
/// let mut sd = PipelineStdDev::exact();
/// sd.diameter = 0.0034;
/// sd.efficiency = 0.02;
/// let r = pipeline_flow_u(PipelineFormula::Weymouth, &i, &sd).unwrap();
/// assert!(r.std_dev > 0.0 && r.std_dev < r.value);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Same method as `pipeline_flow`.
/// - Gap: empirical formulas; the paper cited by the fluids page was not read.
pub fn pipeline_flow_u<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<T>,
    std_devs: &PipelineStdDev<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(pipeline_flow_propagate(formula, input, std_devs.array(), None)?.output)
}

/// Use this to see which input drives the uncertainty: the share of each input in the variance
/// of `Q`, in the order of the inputs of [`pipeline_flow_propagate`] (the shares add to 1).
/// All zero when every standard deviation is 0.
///
/// # Usage
///
/// Units are SI: Pa, K, m, kg, s; every value must be finite and greater than 0 unless stated. See the module text for the formula and its range.
///
/// # Errors
///
/// As [`pipeline_flow_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::pipeline::*;
/// let i = PipelineInput::new(0.693_f64, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6);
/// let mut sd = PipelineStdDev::exact();
/// sd.diameter = 0.0034;
/// let b = pipeline_flow_budget(PipelineFormula::Weymouth, &i, &sd).unwrap();
/// assert!((b[3] - 1.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - The other functions of this module; see `docs/expansion/pipeline-formulas-and-compression-rs.md`.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/pipeline.md#pipeline_flow_budget`.
pub fn pipeline_flow_budget<T: Float>(
    formula: PipelineFormula,
    input: &PipelineInput<T>,
    std_devs: &PipelineStdDev<T>,
) -> Result<[T; 11], UncertainError> {
    let sd = std_devs.array();
    let p = pipeline_flow_propagate(formula, input, sd, None)?;
    let mut share = [0.0_f64; 11];
    for ((s, g), d) in share.iter_mut().zip(p.gradient).zip(sd) {
        let c = g.to_f64() * d.to_f64();
        *s = c * c;
    }
    let total: f64 = share.iter().sum();
    let mut out = [T::ZERO; 11];
    if total > 0.0 {
        for (o, s) in out.iter_mut().zip(share) {
            *o = T::from_f64(s / total);
        }
    }
    Ok(out)
}

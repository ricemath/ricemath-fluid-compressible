//! Uncertain forms (`_u`, `_propagate`) of the isentropic inverse, normal shock, normal shock
//! inverse and oblique shock functions (part 2).
//!
//! Derivatives are exact. A forward function gets its partial derivatives from a private
//! value-with-derivatives type. An inverse uses the implicit derivative of the equation that the
//! plain function solves: `dx/dy = 1/F_x` and `dx/dgamma = -F_gamma/F_x`, never a derivative of
//! the loop. All derivative work is in `f64`; the value is the plain result.

use crate::float::Float;
use crate::isentropic::ratio_gradient;
use crate::isentropic_inverse::{
    isentropic_mach_from_area_ratio, isentropic_mach_from_density_ratio,
};
use crate::normal_shock::{
    normal_shock_density_ratio, normal_shock_mach, normal_shock_pitot_ratio,
    normal_shock_pressure_ratio, normal_shock_temperature_ratio, normal_shock_total_pressure_ratio,
};
use crate::normal_shock_inverse::{
    normal_shock_mach_from_density_ratio, normal_shock_mach_from_downstream_mach,
    normal_shock_mach_from_pressure_ratio, normal_shock_mach_from_temperature_ratio,
    normal_shock_mach_from_total_pressure_ratio,
};
use crate::oblique::{
    oblique_shock_deflection, oblique_shock_downstream_mach, oblique_shock_max_deflection,
};
use crate::regime::Regime;
use crate::uncertain::{Measured, Propagated, Unavailable, Uncertain, UncertainError, finish};
use crate::uncertain_ops::{D, add_range_warnings, apply_corner, forms};

type Lim = [Option<(f64, bool)>; 2];

fn unavailable(reason: &'static str) -> UncertainError {
    UncertainError::Unavailable(Unavailable { reason })
}

// ---------------------------------------------------------------- normal shock

/// The derivatives of `kind` of the forward normal shock functions. Kinds 0 to 3 give the
/// value, 4 and 5 give the logarithm of the value. `kind`: 0 M2, 1 p2/p1, 2 rho2/rho1, 3 T2/T1,
/// 4 p02/p01, 5 p02/p1.
fn ns_dual(kind: u8, g: D<2>, m: D<2>) -> D<2> {
    let gm1 = g - 1.0;
    let gp1 = g + 1.0;
    let mm = m * m;
    let r = 1.0 / mm;
    let w = (m - 1.0) * (m + 1.0);
    let p = 1.0 + 2.0 * g / gp1 * w;
    let rho = gp1 / (gm1 + 2.0 * r);
    match kind {
        0 => ((2.0 * r + gm1) / (2.0 * g - gm1 * r)).sqrt(),
        1 => p,
        2 => rho,
        3 => p / rho,
        4 => g / gm1 * rho.ln() - p.ln() / gm1,
        _ => {
            let a = (gm1 + 2.0 * r) / (2.0 * g - gm1 * r);
            let f = (2.0 * g * mm - gm1) / gp1;
            f.ln() + g / gm1 * (gm1 * a * 0.5).ln_1p()
        }
    }
}

/// `[d/dgamma, d/dM]` of the forward function `kind` with value `v`.
pub(crate) fn ns_grad(kind: u8, v: f64, g: f64, m: f64) -> [f64; 2] {
    let d = ns_dual(kind, D::var(g, 0), D::var(m, 1));
    if kind >= 4 {
        [v * d.d[0], v * d.d[1]]
    } else {
        d.d
    }
}

/// The total pressure ratio of one side of its two seams (in `f64`): `high` is the large Mach
/// expression, `small` the expression for gamma near 1.
fn p0_variant(g: f64, m: f64, high: bool, small: bool) -> f64 {
    let gm1 = g - 1.0;
    let w = (m - 1.0) * (m + 1.0);
    let r = 1.0 / (m * m);
    let av = if high {
        2.0 * (1.0 - r) / (2.0 * r + gm1)
    } else {
        2.0 * w / (2.0 + gm1 * m * m)
    };
    if small {
        let gp1 = g + 1.0;
        let q = 2.0 * w * (g + r) / (gp1 * gp1);
        Float::exp(Float::ln_1p(av) - Float::ln_1p(gm1 * q) / gm1)
    } else {
        let bv = 2.0 * g * w / (g + 1.0);
        Float::exp(g / gm1 * Float::ln_1p(av) - Float::ln_1p(bv) / gm1)
    }
}

fn ns_propagate<T: Float>(
    kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    _strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (g, m) = (values[0], values[1]);
    let plain = match kind {
        0 => normal_shock_mach(g, m),
        1 => normal_shock_pressure_ratio(g, m),
        2 => normal_shock_density_ratio(g, m),
        3 => normal_shock_temperature_ratio(g, m),
        4 => normal_shock_total_pressure_ratio(g, m),
        _ => normal_shock_pitot_ratio(g, m),
    }?;
    let (gf, mf) = (g.to_f64(), m.to_f64());
    let grad = ns_grad(kind, plain.to_f64(), gf, mf);
    let names = ["gamma", "mach"];
    let mut p = finish(
        plain,
        grad,
        values,
        std_devs,
        correlation,
        names,
        [None, None],
    )?;
    add_range_warnings(
        &mut p,
        names,
        values,
        std_devs,
        [Some((1.0, true)), Some((1.0, false))],
        [None, None],
    );
    if kind == 4 {
        // The plain function changes its expression at Mach 1e6 and at gamma - 1 = 0.01.
        let (ug, um) = (std_devs[0].to_f64(), std_devs[1].to_f64());
        let near_m = um > 0.0 && Float::abs(mf - 1e6) <= 2.0 * um;
        let near_g = ug > 0.0 && Float::abs((gf - 1.0) - 0.01) <= 2.0 * ug;
        if near_m || near_g {
            let high = mf >= 1e6;
            let small = gf - 1.0 < 0.01 && mf < 1e6;
            let reference = p0_variant(gf, mf, high, small);
            let mut s = 0.0_f64;
            if near_m {
                let oh = !high;
                let os = gf - 1.0 < 0.01 && !oh;
                s = s.max(Float::abs(p0_variant(gf, mf, oh, os) - reference));
            }
            if near_g && !high {
                s = s.max(Float::abs(p0_variant(gf, mf, high, !small) - reference));
            }
            apply_corner(&mut p, s, if near_m { "mach" } else { "gamma" })?;
        }
    }
    Ok(p)
}

macro_rules! ns_forms {
    ($u:ident, $prop:ident, $plain:ident, $what:expr, $kind:expr) => {
        forms!(
            2,
            $u,
            $prop,
            $plain,
            $what,
            ns_propagate,
            $kind,
            (gamma, mach),
            (1.4, 2.0),
            [1.4_f64, 2.0],
            [0.0, 0.0],
            "The formulas do not change inside the range of Mach; at Mach 1 an edge of the range gives the warning."
        );
    };
}
ns_forms!(
    normal_shock_mach_u,
    normal_shock_mach_propagate,
    normal_shock_mach,
    "the downstream Mach number",
    0
);
ns_forms!(
    normal_shock_pressure_ratio_u,
    normal_shock_pressure_ratio_propagate,
    normal_shock_pressure_ratio,
    "the static pressure ratio",
    1
);
ns_forms!(
    normal_shock_density_ratio_u,
    normal_shock_density_ratio_propagate,
    normal_shock_density_ratio,
    "the density ratio",
    2
);
ns_forms!(
    normal_shock_temperature_ratio_u,
    normal_shock_temperature_ratio_propagate,
    normal_shock_temperature_ratio,
    "the temperature ratio",
    3
);
forms!(
    2,
    normal_shock_total_pressure_ratio_u,
    normal_shock_total_pressure_ratio_propagate,
    normal_shock_total_pressure_ratio,
    "the total pressure ratio",
    ns_propagate,
    4,
    (gamma, mach),
    (1.4, 2.0),
    [1.4_f64, 2.0],
    [0.0, 0.0],
    "The plain function changes its expression at Mach 1e6 and at gamma 1.01. Within 2 standard deviations of such a seam the step of the value is calculated at run time: a small step gives the result with the warning and `std_dev` raised by the step, a larger step gives an error."
);
ns_forms!(
    normal_shock_pitot_ratio_u,
    normal_shock_pitot_ratio_propagate,
    normal_shock_pitot_ratio,
    "the Pitot (stagnation behind the shock over upstream static) pressure ratio",
    5
);

// ------------------------------------------------------- inverses (implicit derivative)

struct InvSpec {
    names: [&'static str; 2],
    lo: Lim,
    hi: Lim,
}

/// Shared tail of the inverse functions. `fwd(gamma, x)` gives `[F_gamma, F_x]` of the equation
/// `F(gamma, x) = ratio` that the plain function solves; `edge` marks the point where `F_x` is 0
/// and the slope of the inverse is infinite.
fn inv_finish<T: Float>(
    plain: T,
    edge: bool,
    strict: bool,
    fwd: impl Fn(f64, f64) -> [f64; 2],
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    spec: &InvSpec,
) -> Result<Propagated<T, 2>, UncertainError> {
    let grad = if edge {
        if strict || std_devs[1] > T::ZERO {
            return Err(unavailable(
                "the slope of the result is infinite at the end of the range of the input",
            ));
        }
        // The result is a constant (Mach 1) along the edge: the derivative of gamma is 0.
        [0.0, 0.0]
    } else {
        let [fg, fx] = fwd(values[0].to_f64(), plain.to_f64());
        [-fg / fx, 1.0 / fx]
    };
    let mut p = finish(
        plain,
        grad,
        values,
        std_devs,
        correlation,
        spec.names,
        [None, None],
    )?;
    add_range_warnings(&mut p, spec.names, values, std_devs, spec.lo, spec.hi);
    Ok(p)
}

fn inv_propagate<T: Float>(
    kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (g, y) = (values[0], values[1]);
    let gf = g.to_f64();
    let one = Some((1.0, false));
    let gamma_lo = Some((1.0, true));
    let (plain, edge, spec) = match kind {
        0 => (
            isentropic_mach_from_density_ratio(g, y),
            false,
            InvSpec {
                names: ["gamma", "ratio"],
                lo: [gamma_lo, one],
                hi: [None, None],
            },
        ),
        1 => (
            normal_shock_mach_from_pressure_ratio(g, y),
            false,
            InvSpec {
                names: ["gamma", "ratio"],
                lo: [gamma_lo, one],
                hi: [None, None],
            },
        ),
        2 => (
            normal_shock_mach_from_density_ratio(g, y),
            false,
            InvSpec {
                names: ["gamma", "ratio"],
                lo: [gamma_lo, one],
                hi: [None, Some(((gf + 1.0) / (gf - 1.0), true))],
            },
        ),
        3 => (
            normal_shock_mach_from_temperature_ratio(g, y),
            false,
            InvSpec {
                names: ["gamma", "ratio"],
                lo: [gamma_lo, one],
                hi: [None, None],
            },
        ),
        4 => (
            normal_shock_mach_from_downstream_mach(g, y),
            false,
            InvSpec {
                names: ["gamma", "mach2"],
                lo: [gamma_lo, Some((Float::sqrt((gf - 1.0) / (2.0 * gf)), true))],
                hi: [None, Some((1.0, false))],
            },
        ),
        _ => (
            normal_shock_mach_from_total_pressure_ratio(g, y),
            y == T::ONE,
            InvSpec {
                names: ["gamma", "ratio"],
                lo: [gamma_lo, Some((0.0, true))],
                hi: [None, Some((1.0, false))],
            },
        ),
    };
    let plain = plain?;
    let yf = y.to_f64();
    let fwd = |g: f64, m: f64| match kind {
        0 => ratio_gradient(2, yf, g, m),
        1 => ns_grad(1, yf, g, m),
        2 => ns_grad(2, yf, g, m),
        3 => ns_grad(3, yf, g, m),
        4 => ns_grad(0, yf, g, m),
        _ => ns_grad(4, yf, g, m),
    };
    inv_finish(
        plain,
        edge,
        strict,
        fwd,
        values,
        std_devs,
        correlation,
        &spec,
    )
}

macro_rules! inv_forms {
    ($u:ident, $prop:ident, $plain:ident, $what:expr, $kind:expr, $second:ident, $ex:expr, $note:literal) => {
        forms!(
            2,
            $u,
            $prop,
            $plain,
            $what,
            inv_propagate,
            $kind,
            (gamma, $second),
            (1.4, $ex),
            [1.4_f64, $ex],
            [0.0, 0.0],
            $note
        );
    };
}
inv_forms!(
    isentropic_mach_from_density_ratio_u,
    isentropic_mach_from_density_ratio_propagate,
    isentropic_mach_from_density_ratio,
    "the Mach number from the density ratio",
    0,
    ratio,
    1.5,
    "The slope is finite on the whole range; the end of the range gives the warning."
);
inv_forms!(
    normal_shock_mach_from_pressure_ratio_u,
    normal_shock_mach_from_pressure_ratio_propagate,
    normal_shock_mach_from_pressure_ratio,
    "the upstream Mach number from the pressure ratio",
    1,
    ratio,
    2.0,
    "The slope is finite on the whole range; the end of the range gives the warning."
);
inv_forms!(
    normal_shock_mach_from_density_ratio_u,
    normal_shock_mach_from_density_ratio_propagate,
    normal_shock_mach_from_density_ratio,
    "the upstream Mach number from the density ratio",
    2,
    ratio,
    2.0,
    "The ratio must stay below (gamma + 1)/(gamma - 1); nearer than 2 standard deviations gives the warning."
);
inv_forms!(
    normal_shock_mach_from_temperature_ratio_u,
    normal_shock_mach_from_temperature_ratio_propagate,
    normal_shock_mach_from_temperature_ratio,
    "the upstream Mach number from the temperature ratio",
    3,
    ratio,
    1.5,
    "The slope is finite on the whole range; the end of the range gives the warning."
);
inv_forms!(
    normal_shock_mach_from_downstream_mach_u,
    normal_shock_mach_from_downstream_mach_propagate,
    normal_shock_mach_from_downstream_mach,
    "the upstream Mach number from the downstream Mach number",
    4,
    mach2,
    0.8,
    "The range of the downstream Mach number is from sqrt((gamma - 1)/(2 gamma)) (open) to 1; nearer than 2 standard deviations gives the warning."
);
inv_forms!(
    normal_shock_mach_from_total_pressure_ratio_u,
    normal_shock_mach_from_total_pressure_ratio_propagate,
    normal_shock_mach_from_total_pressure_ratio,
    "the upstream Mach number from the total pressure ratio",
    5,
    ratio,
    0.7,
    "At ratio 1 the slope is infinite: `_u` gives the plain value with `std_dev` 0 when the ratio is exact and an error otherwise; `_propagate` gives an error. A ratio inside the range near 1 gives the result with the warning."
);

/// The uncertain form of [`isentropic_mach_from_area_ratio`]: the Mach number from the area
/// ratio, on the branch `regime`, with a standard deviation.
///
/// One [`Measured`] for each real input, in the order of the plain function; the branch stays
/// plain. The value has the same bits as the plain result. At ratio 1 the slope is infinite: the
/// call gives the plain value with `std_dev` 0 when the ratio is exact, and an error otherwise. A
/// ratio inside the range gives the result with the warning `near_limit` when it is nearer to 1
/// than 2 standard deviations.
///
/// # Usage
///
/// Pass one [`Measured`] for gamma and one for the area ratio, in the order of the plain call.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`] for a
/// standard deviation that is negative, infinite or NaN, [`UncertainError::Unavailable`] when the
/// slope is infinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{Regime, isentropic_mach_from_area_ratio_u, uncertain::Measured};
/// let g = Measured::new(1.4_f64, 0.01).unwrap();
/// let a = Measured::new(2.0_f64, 0.01).unwrap();
/// let r = isentropic_mach_from_area_ratio_u(g, a, Regime::Supersonic).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`isentropic_mach_from_area_ratio_propagate`]
///
/// # References
///
/// - Same method as `isentropic_mach_from_area_ratio`.
/// - Gap: no source read for the method; numeric solution or derivation not written.
pub fn isentropic_mach_from_area_ratio_u<T: Float>(
    gamma: Measured<T>,
    ratio: Measured<T>,
    regime: Regime,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(area_propagate(
        [gamma.value(), ratio.value()],
        [gamma.std_dev(), ratio.std_dev()],
        None,
        regime,
        false,
    )?
    .output)
}

/// The lower-level form of [`isentropic_mach_from_area_ratio_u`]: arrays of values and standard
/// deviations, an optional correlation matrix and the full gradient `[d/dgamma, d/dratio]`.
/// At ratio 1 it gives [`UncertainError::Unavailable`] also when the inputs are exact.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1, or is not positive semidefinite.
///
/// # Usage
///
/// Pass arrays of values and standard deviations, in the order of the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{Regime, isentropic_mach_from_area_ratio_propagate};
/// let p = isentropic_mach_from_area_ratio_propagate(
///     [1.4_f64, 2.0], [0.0, 0.0], None, Regime::Subsonic).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// [`isentropic_mach_from_area_ratio_u`]
///
/// # References
///
/// - Same method as `isentropic_mach_from_area_ratio`.
/// - Gap: no source read for the method; numeric solution or derivation not written.
pub fn isentropic_mach_from_area_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    regime: Regime,
) -> Result<Propagated<T, 2>, UncertainError> {
    area_propagate(values, std_devs, correlation, regime, true)
}

fn area_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    regime: Regime,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = isentropic_mach_from_area_ratio(values[0], values[1], regime)?;
    let yf = values[1].to_f64();
    let spec = InvSpec {
        names: ["gamma", "ratio"],
        lo: [Some((1.0, true)), Some((1.0, false))],
        hi: [None, None],
    };
    inv_finish(
        plain,
        values[1] == T::ONE,
        strict,
        |g, m| ratio_gradient(3, yf, g, m),
        values,
        std_devs,
        correlation,
        &spec,
    )
}

// ---------------------------------------------------------------- oblique shock

pub(crate) fn ob_dual(kind: u8, g: D<3>, m: D<3>, b: D<3>) -> D<3> {
    let s = b.sin();
    let c = b.cos();
    let mn = m * s;
    if kind == 0 {
        let y = 2.0 * c * ((mn - 1.0) * (mn + 1.0));
        let x = s * (m * m * (g + (c - s) * (c + s)) + 2.0);
        y.atan2(x)
    } else {
        let rn = 1.0 / (mn * mn);
        let gm1 = g - 1.0;
        let delta = (s * (gm1 + 2.0 * rn)).atan2(c * (g + 1.0));
        ((2.0 * rn + gm1) / (2.0 * g - gm1 * rn)).sqrt() / delta.sin()
    }
}

fn ob_propagate<T: Float>(
    kind: u8,
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    _strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let (g, m, b) = (values[0], values[1], values[2]);
    let plain = if kind == 0 {
        oblique_shock_deflection(g, m, b)
    } else {
        oblique_shock_downstream_mach(g, m, b)
    }?;
    let d = ob_dual(
        kind,
        D::var(g.to_f64(), 0),
        D::var(m.to_f64(), 1),
        D::var(b.to_f64(), 2),
    );
    let names = ["gamma", "mach", "beta"];
    let mut p = finish(
        plain,
        d.d,
        values,
        std_devs,
        correlation,
        names,
        [None, None, None],
    )?;
    let mach_angle = Float::asin(1.0 / m.to_f64());
    add_range_warnings(
        &mut p,
        names,
        values,
        std_devs,
        [
            Some((1.0, true)),
            Some((1.0, false)),
            Some((mach_angle, false)),
        ],
        [None, None, Some((core::f64::consts::FRAC_PI_2, false))],
    );
    Ok(p)
}

forms!(
    3,
    oblique_shock_deflection_u,
    oblique_shock_deflection_propagate,
    oblique_shock_deflection,
    "the flow deflection (radians)",
    ob_propagate,
    0,
    (gamma, mach, beta),
    (1.4, 2.0, 0.8),
    [1.4_f64, 2.0, 0.8],
    [0.0, 0.0, 0.0],
    "The wave angle must stay between the Mach angle and pi/2; nearer than 2 standard deviations gives the warning. The formula has no seam."
);
forms!(
    3,
    oblique_shock_downstream_mach_u,
    oblique_shock_downstream_mach_propagate,
    oblique_shock_downstream_mach,
    "the downstream Mach number",
    ob_propagate,
    1,
    (gamma, mach, beta),
    (1.4, 2.0, 0.8),
    [1.4_f64, 2.0, 0.8],
    [0.0, 0.0, 0.0],
    "The wave angle must stay between the Mach angle and pi/2; nearer than 2 standard deviations gives the warning. The formula has no seam."
);

fn maxdef_propagate<T: Float>(
    _kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    _strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (g, m) = (values[0], values[1]);
    let plain = oblique_shock_max_deflection(g, m)?;
    let (gf, mf) = (g.to_f64(), m.to_f64());
    let grad = if mf.to_bits() == 1.0_f64.to_bits() {
        // The maximum deflection is 0 for every gamma and grows like (M - 1)^(3/2).
        [0.0, 0.0]
    } else {
        let (gd, md) = (D::<2>::var(gf, 0), D::<2>::var(mf, 1));
        let x = md * md;
        let w = (md - 1.0) * (md + 1.0);
        let gm1 = gd - 1.0;
        let gp1 = gd + 1.0;
        let root = (gp1 * ((gp1 * x + 8.0 * gm1) * x + 16.0)).sqrt();
        let a = (3.0 * gd - 1.0) * x + 4.0;
        let frac = 2.0 * (gm1 * x + 2.0) / (a + root);
        let om = w * frac / x;
        let s2 = 1.0 - om;
        let ms1 = w * (1.0 - frac);
        (2.0 * om.sqrt() * ms1)
            .atan2(s2.sqrt() * (x * (gm1 + 2.0 * om) + 2.0))
            .d
    };
    let names = ["gamma", "mach"];
    let mut p = finish(
        plain,
        grad,
        values,
        std_devs,
        correlation,
        names,
        [None, None],
    )?;
    add_range_warnings(
        &mut p,
        names,
        values,
        std_devs,
        [Some((1.0, true)), Some((1.0, false))],
        [None, None],
    );
    Ok(p)
}

forms!(
    2,
    oblique_shock_max_deflection_u,
    oblique_shock_max_deflection_propagate,
    oblique_shock_max_deflection,
    "the largest attached deflection (radians)",
    maxdef_propagate,
    0,
    (gamma, mach),
    (1.4, 2.0),
    [1.4_f64, 2.0],
    [0.0, 0.0],
    "The formula has no seam; at Mach 1 the slope is 0."
);

//! Uncertain forms (`_u`, `_propagate`) of the Rayleigh total ratios, the inverse Rayleigh
//! functions, the shock reflections, the shock polar and the vibrational gas (part 4).
//!
//! Derivatives are exact. Closed forms use the private value-with-derivatives type `D`. The three
//! inverse Rayleigh functions use the implicit derivative of `F(gamma, M) = ratio`; the reflected
//! wave angle uses the implicit derivative of the deflection equation; the vibrational shock uses
//! the implicit derivative of its energy residual. No derivative is taken through a loop. The
//! only seam is the change of expression of the total temperature ratio at `M = 1`: the step is
//! calculated at run time (it is 0 up to rounding). All derivative work is in `f64`.

use core::f64::consts::FRAC_PI_2;

use crate::float::Float;
use crate::rayleigh::{rayleigh_total_pressure_ratio, rayleigh_total_temperature_ratio};
use crate::rayleigh_inverse::{
    rayleigh_mach_from_pressure_ratio, rayleigh_mach_from_total_pressure_ratio,
    rayleigh_mach_from_total_temperature_ratio,
};
use crate::reflection::{
    RegularReflection, end_wall_reflected_shock_pressure_ratio, oblique_shock_regular_reflection,
};
use crate::regime::{Regime, ShockBranch};
use crate::shock_polar::{shock_polar_pressure, shock_polar_velocity};
use crate::uncertain::{
    Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, finish,
};
use crate::uncertain_ops::{D, add_range_warnings, apply_corner, forms};
use crate::uncertain_shock::ob_dual;
use crate::vibrational::{
    VibrationalShock, vibrational_gamma, vibrational_isentropic_mach,
    vibrational_isentropic_pressure_ratio, vibrational_normal_shock,
};

/// One end of an input range: the limit and whether it is open.
type Edge = Option<(f64, bool)>;
type Lim<const N: usize> = [Option<(f64, bool)>; N];

fn slope_reason(name: &str) -> &'static str {
    match name {
        "gamma" => "the slope with respect to `gamma` is not finite here",
        "mach" => "the slope with respect to `mach` is not finite here",
        "ratio" => "the slope with respect to `ratio` is not finite here",
        "theta_v" => "the slope with respect to `theta_v` is not finite here",
        "temperature" => "the slope with respect to `temperature` is not finite here",
        "total_temperature" => "the slope with respect to `total_temperature` is not finite here",
        "incident_mach" => "the slope with respect to `incident_mach` is not finite here",
        "incident_beta" => "the slope with respect to `incident_beta` is not finite here",
        _ => "a slope is not finite here",
    }
}

fn unavailable(reason: &'static str) -> UncertainError {
    UncertainError::Unavailable(Unavailable { reason })
}

/// Shared tail: validates (through `finish`), then gives an error that names an input with a
/// standard deviation and no finite slope. The slope of an exact input is not used by `_u`.
fn fin<T: Float, const N: usize>(
    plain: T,
    grad: [f64; N],
    values: [T; N],
    std_devs: [T; N],
    correlation: Option<&[[T; N]; N]>,
    names: [&'static str; N],
    limits: (Lim<N>, Lim<N>),
    strict: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let (lo, hi) = limits;
    let mut safe = grad;
    let mut bad = None;
    for (((slot, g), sd), name) in safe.iter_mut().zip(grad).zip(std_devs).zip(names) {
        if !g.is_finite() {
            *slot = 0.0;
            if bad.is_none() && (strict || sd.to_f64() > 0.0) {
                bad = Some(name);
            }
        }
    }
    let mut p = finish(plain, safe, values, std_devs, correlation, names, [None; N])?;
    if let Some(name) = bad {
        return Err(unavailable(slope_reason(name)));
    }
    add_range_warnings(&mut p, names, values, std_devs, lo, hi);
    Ok(p)
}

fn keep_hard<T, const N: usize>(
    r: &Result<Propagated<T, N>, UncertainError>,
) -> Result<(), UncertainError> {
    match r {
        Err(e @ (UncertainError::BadStdDev { .. } | UncertainError::BadCorrelation { .. })) => {
            Err(*e)
        }
        _ => Ok(()),
    }
}

fn field<T: Copy, const N: usize>(r: &Result<Propagated<T, N>, UncertainError>) -> Field<T> {
    match r {
        Ok(p) => Ok(p.output),
        Err(UncertainError::Unavailable(u)) => Err(*u),
        Err(_) => Err(Unavailable {
            reason: "the output is not available",
        }),
    }
}

/// The fields of a function with `K` outputs; an error when all are unavailable.
fn fields<T: Copy, const N: usize, const K: usize>(
    all: &[Result<Propagated<T, N>, UncertainError>; K],
) -> Result<[Field<T>; K], UncertainError> {
    for r in all {
        keep_hard(r)?;
    }
    let out: [Field<T>; K] = all.each_ref().map(field);
    if out.iter().all(Result::is_err) {
        if let Some(Err(u)) = out.first() {
            return Err(UncertainError::Unavailable(*u));
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------- Rayleigh totals

fn ray_p(g: D<2>, m: D<2>) -> D<2> {
    (g + 1.0) / (g * (m * m) + 1.0)
}

fn ray_tt(g: D<2>, m: D<2>, high: bool) -> D<2> {
    if high {
        let r = 1.0 / (m * m);
        let h = (g - 1.0) * 0.5;
        2.0 * (g + 1.0) * (r + h) / ((r + g) * (r + g))
    } else {
        let d = 1.0 + g * (m * m);
        let q = (g - 1.0) * 0.5 * (m * m);
        2.0 * (g + 1.0) * (m * m) * (1.0 + q) / (d * d)
    }
}

fn ray_pt(g: D<2>, m: D<2>) -> D<2> {
    let w = (m - 1.0) * (m + 1.0);
    let p = ray_p(g, m);
    let x = g / (g - 1.0) * ((g - 1.0) * w / (g + 1.0)).ln_1p();
    (x + p.ln()).exp()
}

fn ray_total_propagate<T: Float>(
    kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (g, m) = (values[0], values[1]);
    let plain = if kind == 0 {
        rayleigh_total_temperature_ratio(g, m)
    } else {
        rayleigh_total_pressure_ratio(g, m)
    }?;
    let (gf, mf) = (g.to_f64(), m.to_f64());
    let (gd, md) = (D::<2>::var(gf, 0), D::<2>::var(mf, 1));
    let f = if kind == 0 {
        ray_tt(gd, md, mf > 1.0)
    } else {
        ray_pt(gd, md)
    };
    let mut p = fin(
        plain,
        f.d,
        values,
        std_devs,
        correlation,
        ["gamma", "mach"],
        ([Some((1.0, true)), Some((0.0, false))], [None, None]),
        strict,
    )?;
    let sd = std_devs[1].to_f64();
    if kind == 0 && sd > 0.0 && Float::abs(mf - 1.0) <= 2.0 * sd {
        // The seam M = 1: the step of the value between the two expressions, at run time.
        let (a, b) = (
            ray_tt(D::c(gf), D::c(1.0), false).v,
            ray_tt(D::c(gf), D::c(1.0), true).v,
        );
        let s = Float::abs(a - b);
        let s = if s <= 8.0 * f64::EPSILON * Float::abs(a) {
            0.0
        } else {
            s
        };
        apply_corner(&mut p, s, "mach")?;
    }
    Ok(p)
}

forms!(
    2,
    rayleigh_total_temperature_ratio_u,
    rayleigh_total_temperature_ratio_propagate,
    rayleigh_total_temperature_ratio,
    "the total temperature ratio T0/T0*",
    ray_total_propagate,
    0,
    (gamma, mach),
    (1.4, 2.0),
    [1.4_f64, 2.0],
    [0.0, 0.0],
    "The formula changes its expression at Mach 1; the value does not jump, and within 2 standard deviations of Mach 1 the result carries the warning. Mach must stay at or above 0."
);
forms!(
    2,
    rayleigh_total_pressure_ratio_u,
    rayleigh_total_pressure_ratio_propagate,
    rayleigh_total_pressure_ratio,
    "the total pressure ratio p0/p0*",
    ray_total_propagate,
    1,
    (gamma, mach),
    (1.4, 2.0),
    [1.4_f64, 2.0],
    [0.0, 0.0],
    "The formula has no seam. Mach must stay at or above 0; nearer than 2 standard deviations gives the warning."
);

// ---------------------------------------------------------------- Rayleigh inverses

fn rinv_propagate<T: Float>(
    kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    regime: Regime,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (g, r) = (values[0], values[1]);
    let plain = match kind {
        0 => rayleigh_mach_from_total_temperature_ratio(g, r, regime),
        1 => rayleigh_mach_from_total_pressure_ratio(g, r, regime),
        _ => rayleigh_mach_from_pressure_ratio(g, r),
    }?;
    let (gf, rf) = (g.to_f64(), r.to_f64());
    // The Mach number in `f64`, so that a rounded `f32` result does not enter the derivative.
    let mf = match kind {
        0 => rayleigh_mach_from_total_temperature_ratio(gf, rf, regime),
        1 => rayleigh_mach_from_total_pressure_ratio(gf, rf, regime),
        _ => rayleigh_mach_from_pressure_ratio(gf, rf),
    }?;
    let (gd, md) = (D::<2>::var(gf, 0), D::<2>::var(mf, 1));
    let f = match kind {
        0 => ray_tt(gd, md, mf > 1.0),
        1 => ray_pt(gd, md),
        _ => ray_p(gd, md),
    };
    let (fg, fx) = (f.d[0], f.d[1]);
    let is = |a: f64, b: f64| a.partial_cmp(&b) == Some(core::cmp::Ordering::Equal);
    let at_one = is(mf, 1.0) && kind < 2;
    let edge = at_one || is(mf, 0.0) || !fx.is_finite() || is(fx, 0.0);
    let grad = if edge {
        let gamma_free = at_one || (is(mf, 0.0) && kind == 0);
        if strict {
            return Err(unavailable(
                "the slope of the result is infinite at the end of the range of the input",
            ));
        }
        if std_devs[1].to_f64() > 0.0 {
            return Err(unavailable(slope_reason("ratio")));
        }
        if !gamma_free && std_devs[0].to_f64() > 0.0 {
            return Err(unavailable(slope_reason("gamma")));
        }
        [0.0, 0.0]
    } else {
        [-fg / fx, 1.0 / fx]
    };
    let top = (gf + 1.0) * Float::exp(gf / (gf - 1.0) * Float::ln(2.0 / (gf + 1.0)));
    let (rlo, rhi): (Edge, Edge) = match kind {
        0 => (
            if regime == Regime::Subsonic {
                Some((0.0, false))
            } else {
                Some((((gf - 1.0) / gf) * ((gf + 1.0) / gf), true))
            },
            Some((1.0, false)),
        ),
        1 => (
            Some((1.0, false)),
            if regime == Regime::Subsonic {
                Some((top, false))
            } else {
                None
            },
        ),
        _ => (Some((0.0, true)), Some((gf + 1.0, false))),
    };
    fin(
        plain,
        grad,
        values,
        std_devs,
        correlation,
        ["gamma", "ratio"],
        ([Some((1.0, true)), rlo], [None, rhi]),
        false,
    )
}

macro_rules! rinv_forms {
    ($kind:expr, $u:ident, $prop:ident, $plain:ident, $what:expr, $ex:expr, $branch:literal) => {
        #[doc = concat!("The uncertain form of [`", stringify!($plain), "`]: ", $what, " with a standard deviation.")]
        ///
        /// One [`Measured`] for each real input, in the order of the plain function; the regime stays
        /// plain. The value has the same bits as the plain result. The derivative is implicit (of
        /// the equation that the plain call solves). At the end of the range the slope is
        /// infinite: with an exact ratio the plain value with `std_dev` 0 comes back, otherwise
        /// the call gives an error. Nearer than 2 standard deviations to a limit gives the warning
        /// `near_limit`.
        #[doc = $branch]
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`]
        /// for a standard deviation that is negative, infinite or NaN, and
        /// [`UncertainError::Unavailable`] where the slope is not finite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_compressible::{", stringify!($u), ", Regime, uncertain::Measured};")]
        /// let g = Measured::new(1.4_f64, 0.01).unwrap();
        #[doc = concat!("let r = Measured::new(", $ex, "_f64, 0.001).unwrap();")]
        #[doc = concat!("let m = ", stringify!($u), "(g, r, Regime::Subsonic).unwrap();")]
        /// assert!(m.std_dev > 0.0);
        /// ```
        pub fn $u<T: Float>(
            gamma: Measured<T>,
            ratio: Measured<T>,
            regime: Regime,
        ) -> Result<Uncertain<T>, UncertainError> {
            Ok(rinv_propagate(
                $kind,
                [gamma.value(), ratio.value()],
                [gamma.std_dev(), ratio.std_dev()],
                None,
                regime,
                false,
            )?
            .output)
        }

        #[doc = concat!("The lower-level form of [`", stringify!($u), "`]: arrays `[gamma, ratio]` of values and standard deviations, an optional correlation matrix, and the full gradient. It gives an error where a slope is not finite, also when the inputs are exact.")]
        ///
        /// # Errors
        ///
        /// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not
        /// symmetric, has a diagonal other than 1, or is not positive semidefinite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_compressible::{", stringify!($prop), ", Regime};")]
        #[doc = concat!("let p = ", stringify!($prop), "([1.4_f64, ", $ex, "], [0.0, 0.0], None, Regime::Subsonic).unwrap();")]
        /// assert_eq!(p.output.std_dev, 0.0);
        /// ```
        pub fn $prop<T: Float>(
            values: [T; 2],
            std_devs: [T; 2],
            correlation: Option<&[[T; 2]; 2]>,
            regime: Regime,
        ) -> Result<Propagated<T, 2>, UncertainError> {
            rinv_propagate($kind, values, std_devs, correlation, regime, true)
        }
    };
}
rinv_forms!(
    0,
    rayleigh_mach_from_total_temperature_ratio_u,
    rayleigh_mach_from_total_temperature_ratio_propagate,
    rayleigh_mach_from_total_temperature_ratio,
    "the Mach number from the total temperature ratio",
    0.8,
    "At ratio 1 the two branches meet with infinite slopes; at ratio 0 (subsonic) the slope is infinite too."
);
rinv_forms!(
    1,
    rayleigh_mach_from_total_pressure_ratio_u,
    rayleigh_mach_from_total_pressure_ratio_propagate,
    rayleigh_mach_from_total_pressure_ratio,
    "the Mach number from the total pressure ratio",
    1.05,
    "At ratio 1 the two branches meet with infinite slopes; the subsonic maximum ratio is the Mach 0 end."
);

fn rinv_p_propagate<T: Float>(
    kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    rinv_propagate(
        kind,
        values,
        std_devs,
        correlation,
        Regime::Subsonic,
        strict,
    )
}
forms!(
    2,
    rayleigh_mach_from_pressure_ratio_u,
    rayleigh_mach_from_pressure_ratio_propagate,
    rayleigh_mach_from_pressure_ratio,
    "the Mach number from the pressure ratio p/p*",
    rinv_p_propagate,
    2,
    (gamma, ratio),
    (1.4, 0.5),
    [1.4_f64, 0.5],
    [0.0, 0.0],
    "The ratio must stay in (0, gamma + 1]; at the upper end the slope is infinite and the call gives an error unless all inputs with a standard deviation have a finite slope."
);

// ---------------------------------------------------------------- reflections and polar

/// `p2/p1` of a normal shock at the Mach number `mn` (a value below 1 is clamped to 1).
fn normal_p(g: D<3>, mn: D<3>) -> D<3> {
    if mn.v < 1.0 {
        D::c(1.0)
    } else {
        1.0 + 2.0 * g / (g + 1.0) * ((mn - 1.0) * (mn + 1.0))
    }
}

fn end_wall_propagate<T: Float>(
    _kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (g, m) = (values[0], values[1]);
    let plain = end_wall_reflected_shock_pressure_ratio(g, m)?;
    let (gd, md) = (D::<2>::var(g.to_f64(), 0), D::<2>::var(m.to_f64(), 1));
    let w = (md - 1.0) * (md + 1.0);
    let r = 1.0 + 2.0 * gd / (gd + 1.0) * w;
    let f = ((3.0 * gd - 1.0) * r - (gd - 1.0)) / ((gd - 1.0) * r + gd + 1.0);
    fin(
        plain,
        f.d,
        values,
        std_devs,
        correlation,
        ["gamma", "incident_mach"],
        ([Some((1.0, true)), Some((1.0, false))], [None, None]),
        strict,
    )
}
forms!(
    2,
    end_wall_reflected_shock_pressure_ratio_u,
    end_wall_reflected_shock_pressure_ratio_propagate,
    end_wall_reflected_shock_pressure_ratio,
    "the pressure ratio p5/p2 at the closed end",
    end_wall_propagate,
    0,
    (gamma, incident_mach),
    (1.4, 2.0),
    [1.4_f64, 2.0],
    [0.0, 0.0],
    "The formula has no seam. The incident Mach number must stay at or above 1; nearer than 2 standard deviations gives the warning."
);

fn polar_limits<T: Float>(values: [T; 3]) -> (Lim<3>, Lim<3>) {
    let mu = Float::asin(1.0 / values[1].to_f64());
    (
        [Some((1.0, true)), Some((1.0, false)), Some((mu, false))],
        [None, None, Some((FRAC_PI_2, false))],
    )
}

const NAMES3: [&str; 3] = ["gamma", "mach", "beta"];

/// The output of `shock_polar_velocity_u`: the two values of the pair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShockPolarVelocityUncertain<T> {
    /// The first value of the plain pair.
    pub u: Field<T>,
    /// The second value of the plain pair.
    pub v: Field<T>,
}

/// The output of `shock_polar_velocity_propagate`, with gradients in `(gamma, mach, beta)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShockPolarVelocityPropagated<T> {
    /// The first value of the plain pair.
    pub u: Propagated<T, 3>,
    /// The second value of the plain pair.
    pub v: Propagated<T, 3>,
}

/// The output of `shock_polar_pressure_u`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShockPolarPressureUncertain<T> {
    /// Deflection in radians.
    pub deflection: Field<T>,
    /// Static pressure ratio `p2/p1`.
    pub pressure_ratio: Field<T>,
}

/// The output of `shock_polar_pressure_propagate`, with gradients in `(gamma, mach, beta)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShockPolarPressurePropagated<T> {
    /// Deflection in radians.
    pub deflection: Propagated<T, 3>,
    /// Static pressure ratio `p2/p1`.
    pub pressure_ratio: Propagated<T, 3>,
}

fn polar_vel_all<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    strict: bool,
) -> Result<[Result<Propagated<T, 3>, UncertainError>; 2], UncertainError> {
    let (plain_u, plain_v) = shock_polar_velocity(values[0], values[1], values[2])?;
    let g = D::<3>::var(values[0].to_f64(), 0);
    let m = D::<3>::var(values[1].to_f64(), 1);
    let b = D::<3>::var(values[2].to_f64(), 2);
    let (s, c) = (b.sin(), b.cos());
    let mn = m * s;
    let mn = if mn.v < 1.0 { D::c(1.0) } else { mn };
    let rho = (g + 1.0) * (mn * mn) / ((g - 1.0) * (mn * mn) + 2.0);
    let loss = 1.0 - 1.0 / rho;
    let u = 1.0 - loss * s * s;
    let v = loss * s * c;
    let (lo, hi) = polar_limits(values);
    let run = |plain, f: D<3>| {
        fin(
            plain,
            f.d,
            values,
            std_devs,
            correlation,
            NAMES3,
            (lo, hi),
            strict,
        )
    };
    Ok([run(plain_u, u), run(plain_v, v)])
}

fn polar_p_all<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    strict: bool,
) -> Result<[Result<Propagated<T, 3>, UncertainError>; 2], UncertainError> {
    let (plain_t, plain_p) = shock_polar_pressure(values[0], values[1], values[2])?;
    let g = D::<3>::var(values[0].to_f64(), 0);
    let m = D::<3>::var(values[1].to_f64(), 1);
    let b = D::<3>::var(values[2].to_f64(), 2);
    let theta = ob_dual(0, g, m, b);
    let p = normal_p(g, m * b.sin());
    let (lo, hi) = polar_limits(values);
    let run = |plain, f: D<3>| {
        fin(
            plain,
            f.d,
            values,
            std_devs,
            correlation,
            NAMES3,
            (lo, hi),
            strict,
        )
    };
    Ok([run(plain_t, theta), run(plain_p, p)])
}

/// The uncertain form of [`shock_polar_velocity`]: the two velocity values, each with a standard
/// deviation or unavailable with a reason.
///
/// One [`Measured`] for each real input (`gamma`, `mach`, `beta`), in the order of the plain
/// function. The values have the same bits as the plain result. The formula has no seam. A
/// warning `near_limit` names an input whose value plus or minus 2 standard deviations leaves its
/// range (`mach` below 1, `beta` outside the Mach angle to pi/2).
///
/// # Errors
///
/// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`] for a
/// standard deviation that is negative, infinite or NaN, and [`UncertainError::Unavailable`]
/// when no output is available.
///
/// # Usage
///
/// Pass one [`Measured`] for each real input and read each output's value and standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{shock_polar_velocity_u, uncertain::Measured};
/// let g = Measured::new(1.4_f64, 0.01).unwrap();
/// let m = Measured::new(2.0_f64, 0.02).unwrap();
/// let b = Measured::new(1.0_f64, 0.01).unwrap();
/// let r = shock_polar_velocity_u(g, m, b).unwrap();
/// assert!(r.u.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`shock_polar_velocity_propagate`] and the plain function [`shock_polar_velocity`].
///
/// # References
///
/// - Same method as `shock_polar_velocity`.
pub fn shock_polar_velocity_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    beta: Measured<T>,
) -> Result<ShockPolarVelocityUncertain<T>, UncertainError> {
    let all = polar_vel_all(
        [gamma.value(), mach.value(), beta.value()],
        [gamma.std_dev(), mach.std_dev(), beta.std_dev()],
        None,
        false,
    )?;
    let [u, v] = fields(&all)?;
    Ok(ShockPolarVelocityUncertain { u, v })
}

/// The lower-level form of [`shock_polar_velocity_u`]: arrays `[gamma, mach, beta]` of values and
/// standard deviations, an optional correlation matrix, and the full gradient of each output.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1, or is not positive semidefinite.
///
/// # Usage
///
/// Pass arrays of values and standard deviations; read the gradient from each output.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::shock_polar_velocity_propagate;
/// let p = shock_polar_velocity_propagate([1.4_f64, 2.0, 1.0], [0.0; 3], None).unwrap();
/// assert_eq!(p.u.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// [`shock_polar_velocity_u`] and the plain function [`shock_polar_velocity`].
///
/// # References
///
/// - Same method as `shock_polar_velocity`.
pub fn shock_polar_velocity_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<ShockPolarVelocityPropagated<T>, UncertainError> {
    let [u, v] = polar_vel_all(values, std_devs, correlation, true)?;
    Ok(ShockPolarVelocityPropagated { u: u?, v: v? })
}

/// The uncertain form of [`shock_polar_pressure`]: the deflection and the pressure ratio, each
/// with a standard deviation or unavailable with a reason.
///
/// One [`Measured`] for each real input (`gamma`, `mach`, `beta`). The values have the same bits
/// as the plain result. The formula has no seam. A warning `near_limit` names an input whose value
/// plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`] for a
/// standard deviation that is negative, infinite or NaN, and [`UncertainError::Unavailable`]
/// when no output is available.
///
/// # Usage
///
/// Pass one [`Measured`] for each real input and read each output's value and standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{shock_polar_pressure_u, uncertain::Measured};
/// let g = Measured::new(1.4_f64, 0.01).unwrap();
/// let m = Measured::new(2.0_f64, 0.02).unwrap();
/// let b = Measured::new(1.0_f64, 0.01).unwrap();
/// let r = shock_polar_pressure_u(g, m, b).unwrap();
/// assert!(r.pressure_ratio.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`shock_polar_pressure_propagate`] and the plain function [`shock_polar_pressure`].
///
/// # References
///
/// - Same method as `shock_polar_pressure`.
pub fn shock_polar_pressure_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    beta: Measured<T>,
) -> Result<ShockPolarPressureUncertain<T>, UncertainError> {
    let all = polar_p_all(
        [gamma.value(), mach.value(), beta.value()],
        [gamma.std_dev(), mach.std_dev(), beta.std_dev()],
        None,
        false,
    )?;
    let [deflection, pressure_ratio] = fields(&all)?;
    Ok(ShockPolarPressureUncertain {
        deflection,
        pressure_ratio,
    })
}

/// The lower-level form of [`shock_polar_pressure_u`]: arrays `[gamma, mach, beta]` of values and
/// standard deviations, an optional correlation matrix, and the full gradient of each output.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1, or is not positive semidefinite.
///
/// # Usage
///
/// Pass arrays of values and standard deviations; read the gradient from each output.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::shock_polar_pressure_propagate;
/// let p = shock_polar_pressure_propagate([1.4_f64, 2.0, 1.0], [0.0; 3], None).unwrap();
/// assert_eq!(p.pressure_ratio.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// [`shock_polar_pressure_u`] and the plain function [`shock_polar_pressure`].
///
/// # References
///
/// - Same method as `shock_polar_pressure`.
pub fn shock_polar_pressure_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<ShockPolarPressurePropagated<T>, UncertainError> {
    let [deflection, pressure_ratio] = polar_p_all(values, std_devs, correlation, true)?;
    Ok(ShockPolarPressurePropagated {
        deflection: deflection?,
        pressure_ratio: pressure_ratio?,
    })
}

// ---------------------------------------------------------------- regular reflection

/// The six outputs of [`oblique_shock_regular_reflection_u`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegularReflectionUncertain<T> {
    /// Flow deflection at each of the two shocks, in radians.
    pub deflection: Field<T>,
    /// Mach number in region 2.
    pub intermediate_mach: Field<T>,
    /// Wave angle of the reflected shock relative to the flow of region 2, in radians.
    pub reflected_wave_angle: Field<T>,
    /// Angle between the reflected shock and the wall, in radians.
    pub wall_angle: Field<T>,
    /// Mach number in region 3.
    pub downstream_mach: Field<T>,
    /// Static pressure ratio `p3/p1`.
    pub pressure_ratio: Field<T>,
}

/// The six outputs of [`oblique_shock_regular_reflection_propagate`], with gradients in
/// `(gamma, mach, incident_beta)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegularReflectionPropagated<T> {
    /// Flow deflection at each of the two shocks, in radians.
    pub deflection: Propagated<T, 3>,
    /// Mach number in region 2.
    pub intermediate_mach: Propagated<T, 3>,
    /// Wave angle of the reflected shock relative to the flow of region 2, in radians.
    pub reflected_wave_angle: Propagated<T, 3>,
    /// Angle between the reflected shock and the wall, in radians.
    pub wall_angle: Propagated<T, 3>,
    /// Mach number in region 3.
    pub downstream_mach: Propagated<T, 3>,
    /// Static pressure ratio `p3/p1`.
    pub pressure_ratio: Propagated<T, 3>,
}

type Six<T> = [Result<Propagated<T, 3>, UncertainError>; 6];

fn refl_all<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    branch: ShockBranch,
    strict: bool,
) -> Result<Six<T>, UncertainError> {
    let plain: RegularReflection<T> =
        oblique_shock_regular_reflection(values[0], values[1], values[2], branch)?;
    let (gf, mf, bf) = (values[0].to_f64(), values[1].to_f64(), values[2].to_f64());
    // The state in `f64`, so that a rounded `f32` angle does not enter the derivative.
    let st = oblique_shock_regular_reflection(gf, mf, bf, branch)?;
    let (g, m, b) = (D::<3>::var(gf, 0), D::<3>::var(mf, 1), D::<3>::var(bf, 2));
    let delta = ob_dual(0, g, m, b);
    let m2 = ob_dual(1, g, m, b);
    // The reflected wave angle is the root of theta(gamma, M2, beta2) = delta: implicit slope.
    let b2f = st.reflected_wave_angle;
    let p = ob_dual(
        0,
        D::<3>::var(gf, 0),
        D::<3>::var(st.intermediate_mach, 1),
        D::<3>::var(b2f, 2),
    )
    .d;
    let mut db2 = [0.0; 3];
    for (((x, dd), gd), md) in db2.iter_mut().zip(delta.d).zip(g.d).zip(m2.d) {
        *x = (dd - p[0] * gd - p[1] * md) / p[2];
    }
    let b2 = D { v: b2f, d: db2 };
    let m3 = ob_dual(1, g, m2, b2);
    let pr = normal_p(g, m * b.sin()) * normal_p(g, m2 * b2.sin());
    let wall = b2 - delta;
    let (mu, names) = (Float::asin(1.0 / mf), NAMES3);
    let lo: Lim<3> = [Some((1.0, true)), Some((1.0, false)), Some((mu, false))];
    let hi: Lim<3> = [None, None, Some((FRAC_PI_2, false))];
    let run = |pv: T, f: D<3>| {
        fin(
            pv,
            f.d,
            values,
            std_devs,
            correlation,
            names,
            (lo, hi),
            strict,
        )
    };
    let mut out: Six<T> = [
        run(plain.deflection, delta),
        run(plain.intermediate_mach, m2),
        run(plain.reflected_wave_angle, b2),
        run(plain.wall_angle, wall),
        run(plain.downstream_mach, m3),
        run(plain.pressure_ratio, pr),
    ];
    // The intermediate Mach number must stay at or above 1: nearer than 2 standard deviations
    // gives the warning on every output.
    if let Ok(p2) = &out[1] {
        let sd2 = p2.output.std_dev.to_f64();
        if sd2 > 0.0 && st.intermediate_mach - 2.0 * sd2 < 1.0 {
            for p in out.iter_mut().flatten() {
                p.output.warning.get_or_insert(crate::uncertain::Warning {
                    kind: crate::uncertain::WarningKind::NearLimit,
                    input: "mach",
                });
            }
        }
    }
    Ok(out)
}

/// The uncertain form of [`oblique_shock_regular_reflection`]: the six outputs, each with a
/// standard deviation or unavailable with a reason.
///
/// One [`Measured`] for each real input (`gamma`, `mach`, `incident_beta`); the branch stays
/// plain. The values have the same bits as the plain result. The reflected wave angle uses the
/// implicit derivative of the deflection equation. At the peak of the second shock the slope is
/// infinite: those outputs are unavailable with a reason, and the others stay. A warning
/// `near_limit` names an input whose value plus or minus 2 standard deviations leaves its range,
/// or `mach` when the intermediate Mach number comes within 2 standard deviations of 1.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`] for a
/// standard deviation that is negative, infinite or NaN, and [`UncertainError::Unavailable`]
/// when no output is available.
///
/// # Usage
///
/// Pass one [`Measured`] for each real input and read each output's value and standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{ShockBranch, oblique_shock_regular_reflection_u, uncertain::Measured};
/// let g = Measured::new(1.4_f64, 0.01).unwrap();
/// let m = Measured::new(3.0_f64, 0.02).unwrap();
/// let b = Measured::new(0.65_f64, 0.01).unwrap();
/// let r = oblique_shock_regular_reflection_u(g, m, b, ShockBranch::Weak).unwrap();
/// assert!(r.pressure_ratio.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`oblique_shock_regular_reflection_propagate`] and the plain function [`oblique_shock_regular_reflection`].
///
/// # References
///
/// - Same method as `oblique_shock_regular_reflection`.
pub fn oblique_shock_regular_reflection_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    incident_beta: Measured<T>,
    branch: ShockBranch,
) -> Result<RegularReflectionUncertain<T>, UncertainError> {
    let all = refl_all(
        [gamma.value(), mach.value(), incident_beta.value()],
        [gamma.std_dev(), mach.std_dev(), incident_beta.std_dev()],
        None,
        branch,
        false,
    )?;
    let [
        deflection,
        intermediate_mach,
        reflected_wave_angle,
        wall_angle,
        downstream_mach,
        pressure_ratio,
    ] = fields(&all)?;
    Ok(RegularReflectionUncertain {
        deflection,
        intermediate_mach,
        reflected_wave_angle,
        wall_angle,
        downstream_mach,
        pressure_ratio,
    })
}

/// The lower-level form of [`oblique_shock_regular_reflection_u`]: arrays `[gamma, mach,
/// incident_beta]` of values and standard deviations, an optional correlation matrix, and the
/// full gradient of each output. An output without a finite slope gives an error.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1, or is not positive semidefinite.
///
/// # Usage
///
/// Pass arrays of values and standard deviations; read the gradient from each output.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{ShockBranch, oblique_shock_regular_reflection_propagate};
/// let p = oblique_shock_regular_reflection_propagate([1.4_f64, 3.0, 0.65], [0.0; 3], None, ShockBranch::Weak).unwrap();
/// assert_eq!(p.pressure_ratio.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// [`oblique_shock_regular_reflection_u`] and the plain function [`oblique_shock_regular_reflection`].
///
/// # References
///
/// - Same method as `oblique_shock_regular_reflection`.
pub fn oblique_shock_regular_reflection_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    branch: ShockBranch,
) -> Result<RegularReflectionPropagated<T>, UncertainError> {
    let [a, b, c, d, e, f] = refl_all(values, std_devs, correlation, branch, true)?;
    Ok(RegularReflectionPropagated {
        deflection: a?,
        intermediate_mach: b?,
        reflected_wave_angle: c?,
        wall_angle: d?,
        downstream_mach: e?,
        pressure_ratio: f?,
    })
}

// ---------------------------------------------------------------- vibrational gas

fn vcp<const N: usize>(g: D<N>, th: D<N>, t: D<N>) -> D<N> {
    let nx = th / t * -1.0;
    let ratio = nx / nx.exp_m1();
    g / (g - 1.0) + ratio * ratio * nx.exp()
}

fn venthalpy<const N: usize>(g: D<N>, th: D<N>, t: D<N>) -> D<N> {
    let nx = th / t * -1.0;
    g / (g - 1.0) * t + th * nx.exp() / (nx.exp_m1() * -1.0)
}

fn ventropy<const N: usize>(g: D<N>, th: D<N>, t: D<N>) -> D<N> {
    let nx = th / t * -1.0;
    let rest = nx.exp_m1() * -1.0;
    g / (g - 1.0) * t.ln() + (nx * -1.0) * nx.exp() / rest - rest.ln()
}

fn vib_gamma_propagate<T: Float>(
    _kind: u8,
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = vibrational_gamma(values[0], values[1], values[2])?;
    let g = D::<3>::var(values[0].to_f64(), 0);
    let th = D::<3>::var(values[1].to_f64(), 1);
    let t = D::<3>::var(values[2].to_f64(), 2);
    let c = vcp(g, th, t);
    let f = c / (c - 1.0);
    fin(
        plain,
        f.d,
        values,
        std_devs,
        correlation,
        ["gamma", "theta_v", "temperature"],
        (
            [Some((1.0, true)), Some((0.0, true)), Some((0.0, true))],
            [None, None, None],
        ),
        strict,
    )
}
forms!(
    3,
    vibrational_gamma_u,
    vibrational_gamma_propagate,
    vibrational_gamma,
    "the ratio of specific heats of the vibrating gas",
    vib_gamma_propagate,
    0,
    (gamma, theta_v, temperature),
    (1.4, 3000.0, 300.0),
    [1.4_f64, 3000.0, 300.0],
    [0.0, 0.0, 0.0],
    "The formula has no seam. `theta_v` and `temperature` must stay above 0; nearer than 2 standard deviations gives the warning."
);

fn vib_states_warning<T: Float>(p: &mut Propagated<T, 4>, values: [T; 4], std_devs: [T; 4]) {
    // `temperature` must not pass `total_temperature`.
    let (t0, t) = (values[2].to_f64(), values[3].to_f64());
    let (s0, s) = (std_devs[2].to_f64(), std_devs[3].to_f64());
    if p.output.warning.is_none() && (s > 0.0 || s0 > 0.0) && t + 2.0 * s >= t0 - 2.0 * s0 {
        p.output.warning = Some(crate::uncertain::Warning {
            kind: crate::uncertain::WarningKind::NearLimit,
            input: "temperature",
        });
    }
}

fn vib_states_propagate<T: Float>(
    kind: u8,
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
    strict: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [g0, th0, t0, t1] = values;
    let plain = if kind == 0 {
        vibrational_isentropic_mach(g0, th0, t0, t1)
    } else {
        vibrational_isentropic_pressure_ratio(g0, th0, t0, t1)
    }?;
    let g = D::<4>::var(g0.to_f64(), 0);
    let th = D::<4>::var(th0.to_f64(), 1);
    let big = D::<4>::var(t0.to_f64(), 2);
    let t = D::<4>::var(t1.to_f64(), 3);
    let grad = if kind == 0 {
        let c = vcp(g, th, t);
        let drop = venthalpy(g, th, big) - venthalpy(g, th, t);
        let arg = 2.0 * drop / (c / (c - 1.0) * t);
        if arg.v <= 0.0 {
            // The square root at 0: a slope is infinite where the argument changes.
            let mut gr = [0.0; 4];
            for (x, a) in gr.iter_mut().zip(arg.d) {
                *x = if a == 0.0 { 0.0 } else { f64::INFINITY };
            }
            gr
        } else {
            arg.sqrt().d
        }
    } else {
        (ventropy(g, th, big) - ventropy(g, th, t)).exp().d
    };
    let mut p = fin(
        plain,
        grad,
        values,
        std_devs,
        correlation,
        ["gamma", "theta_v", "total_temperature", "temperature"],
        (
            [
                Some((1.0, true)),
                Some((0.0, true)),
                Some((0.0, true)),
                Some((0.0, true)),
            ],
            [None, None, None, None],
        ),
        strict,
    )?;
    vib_states_warning(&mut p, values, std_devs);
    Ok(p)
}
forms!(
    4,
    vibrational_isentropic_mach_u,
    vibrational_isentropic_mach_propagate,
    vibrational_isentropic_mach,
    "the Mach number from the static and the total temperature",
    vib_states_propagate,
    0,
    (gamma, theta_v, total_temperature, temperature),
    (1.4, 3000.0, 600.0, 300.0),
    [1.4_f64, 3000.0, 600.0, 300.0],
    [0.0, 0.0, 0.0, 0.0],
    "The formula has no seam. The temperature must stay at or below the total temperature; at equal temperatures the Mach number is 0 and its slope is infinite: `_u` gives the plain value with `std_dev` 0 when all inputs are exact and an error that names an input with a standard deviation, and `_propagate` gives an error."
);
forms!(
    4,
    vibrational_isentropic_pressure_ratio_u,
    vibrational_isentropic_pressure_ratio_propagate,
    vibrational_isentropic_pressure_ratio,
    "the isentropic pressure ratio p0/p",
    vib_states_propagate,
    1,
    (gamma, theta_v, total_temperature, temperature),
    (1.4, 3000.0, 600.0, 300.0),
    [1.4_f64, 3000.0, 600.0, 300.0],
    [0.0, 0.0, 0.0, 0.0],
    "The formula has no seam. The temperature must stay at or below the total temperature; nearer than 2 standard deviations gives the warning."
);

/// The three outputs of [`vibrational_normal_shock_u`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VibrationalShockUncertain<T> {
    /// Static pressure ratio `p2/p1`.
    pub pressure_ratio: Field<T>,
    /// Density ratio `rho2/rho1`.
    pub density_ratio: Field<T>,
    /// Static temperature ratio `T2/T1`.
    pub temperature_ratio: Field<T>,
}

/// The three outputs of [`vibrational_normal_shock_propagate`], with gradients in
/// `(gamma, theta_v, mach, temperature)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VibrationalShockPropagated<T> {
    /// Static pressure ratio `p2/p1`.
    pub pressure_ratio: Propagated<T, 4>,
    /// Density ratio `rho2/rho1`.
    pub density_ratio: Propagated<T, 4>,
    /// Static temperature ratio `T2/T1`.
    pub temperature_ratio: Propagated<T, 4>,
}

type Three4<T> = [Result<Propagated<T, 4>, UncertainError>; 3];

fn vshock_all<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
    strict: bool,
) -> Result<Three4<T>, UncertainError> {
    let [g0, th0, m0, t0] = values;
    let plain: VibrationalShock<T> = vibrational_normal_shock(g0, th0, m0, t0)?;
    let (gf, thf, mf, tf) = (g0.to_f64(), th0.to_f64(), m0.to_f64(), t0.to_f64());
    let st = vibrational_normal_shock(gf, thf, mf, tf)?;
    let (g, th, m, t) = (
        D::<4>::var(gf, 0),
        D::<4>::var(thf, 1),
        D::<4>::var(mf, 2),
        D::<4>::var(tf, 3),
    );
    let (dp, dr, dt) = if mf.partial_cmp(&1.0) == Some(core::cmp::Ordering::Equal) {
        // The physical right derivative at the endpoint: the weak-shock limit.
        let c = vcp(g, th, t);
        let ge = (c / (c - 1.0)).v;
        let (dp, dr) = (4.0 * ge / (ge + 1.0), 4.0 / (ge + 1.0));
        let mk = |x: f64| D::<4> {
            v: 1.0,
            d: [0.0, 0.0, x, 0.0],
        };
        (mk(dp), mk(dr), mk(dp - dr))
    } else {
        // The root e = u2/u1 of the energy residual: implicit slope.
        let e = 1.0 / st.density_ratio;
        let w = |n: usize| -> [D<5>; 4] {
            let _ = n;
            [
                D::<5>::var(gf, 0),
                D::<5>::var(thf, 1),
                D::<5>::var(mf, 2),
                D::<5>::var(tf, 3),
            ]
        };
        let [g5, th5, m5, t5] = w(0);
        let e5 = D::<5>::var(e, 4);
        let c5 = vcp(g5, th5, t5);
        let speed5 = c5 / (c5 - 1.0) * (m5 * m5);
        let tt5 = (1.0 + speed5 * (1.0 - e5)) * e5;
        let rise = venthalpy(g5, th5, t5 * tt5) - venthalpy(g5, th5, t5);
        let res = rise - 0.5 * speed5 * t5 * (1.0 - e5) * (1.0 + e5);
        let mut de = [0.0; 4];
        for (x, rd) in de.iter_mut().zip(res.d) {
            *x = -rd / res.d[4];
        }
        let e4 = D::<4> { v: e, d: de };
        let c = vcp(g, th, t);
        let speed = c / (c - 1.0) * (m * m);
        let pressure = 1.0 + speed * (1.0 - e4);
        (pressure, 1.0 / e4, pressure * e4)
    };
    let names = ["gamma", "theta_v", "mach", "temperature"];
    let lo: Lim<4> = [
        Some((1.0, true)),
        Some((0.0, true)),
        Some((1.0, false)),
        Some((0.0, true)),
    ];
    let run = |pv: T, f: D<4>| {
        fin(
            pv,
            f.d,
            values,
            std_devs,
            correlation,
            names,
            (lo, [None; 4]),
            strict,
        )
    };
    Ok([
        run(plain.pressure_ratio, dp),
        run(plain.density_ratio, dr),
        run(plain.temperature_ratio, dt),
    ])
}

/// The uncertain form of [`vibrational_normal_shock`]: the three ratios, each with a standard
/// deviation or unavailable with a reason.
///
/// One [`Measured`] for each real input (`gamma`, `theta_v`, `mach`, `temperature`), in the order
/// of the plain function. The values have the same bits as the plain result. The ratios are the
/// root of an energy equation: the derivative is implicit. At Mach 1 the plain function gives
/// the endpoint (1, 1, 1); the derivative there is the physical right derivative. A warning
/// `near_limit` names an input whose value plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`] for a
/// standard deviation that is negative, infinite or NaN, and [`UncertainError::Unavailable`]
/// when no output is available.
///
/// # Usage
///
/// Pass one [`Measured`] for each real input and read each output's value and standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{vibrational_normal_shock_u, uncertain::Measured};
/// let g = Measured::new(1.4_f64, 0.01).unwrap();
/// let th = Measured::new(3000.0_f64, 10.0).unwrap();
/// let m = Measured::new(3.0_f64, 0.02).unwrap();
/// let t = Measured::new(300.0_f64, 1.0).unwrap();
/// let r = vibrational_normal_shock_u(g, th, m, t).unwrap();
/// assert!(r.pressure_ratio.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`vibrational_normal_shock_propagate`] and the plain function [`vibrational_normal_shock`].
///
/// # References
///
/// - Same method as `vibrational_normal_shock`.
pub fn vibrational_normal_shock_u<T: Float>(
    gamma: Measured<T>,
    theta_v: Measured<T>,
    mach: Measured<T>,
    temperature: Measured<T>,
) -> Result<VibrationalShockUncertain<T>, UncertainError> {
    let all = vshock_all(
        [
            gamma.value(),
            theta_v.value(),
            mach.value(),
            temperature.value(),
        ],
        [
            gamma.std_dev(),
            theta_v.std_dev(),
            mach.std_dev(),
            temperature.std_dev(),
        ],
        None,
        false,
    )?;
    let [pressure_ratio, density_ratio, temperature_ratio] = fields(&all)?;
    Ok(VibrationalShockUncertain {
        pressure_ratio,
        density_ratio,
        temperature_ratio,
    })
}

/// The lower-level form of [`vibrational_normal_shock_u`]: arrays `[gamma, theta_v, mach,
/// temperature]` of values and standard deviations, an optional correlation matrix, and the full
/// gradient of each output.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1, or is not positive semidefinite.
///
/// # Usage
///
/// Pass arrays of values and standard deviations; read the gradient from each output.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::vibrational_normal_shock_propagate;
/// let p = vibrational_normal_shock_propagate([1.4_f64, 3000.0, 3.0, 300.0], [0.0; 4], None).unwrap();
/// assert_eq!(p.pressure_ratio.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// [`vibrational_normal_shock_u`] and the plain function [`vibrational_normal_shock`].
///
/// # References
///
/// - Same method as `vibrational_normal_shock`.
pub fn vibrational_normal_shock_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<VibrationalShockPropagated<T>, UncertainError> {
    let [a, b, c] = vshock_all(values, std_devs, correlation, true)?;
    Ok(VibrationalShockPropagated {
        pressure_ratio: a?,
        density_ratio: b?,
        temperature_ratio: c?,
    })
}

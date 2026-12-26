//! Uncertain forms (`_u`, `_propagate`) of the Taylor-Maccoll conical shock functions (part 3).
//!
//! The plain code marches a Runge-Kutta scheme from the shock to the cone surface, where the
//! velocity component `Vt` is 0. The derivatives come from the same scheme in a private
//! value-with-derivatives type (the variables are gamma, Mach, the wave angle). The surface is
//! the root of `Vt(theta) = 0`: its derivatives are implicit, `d h/d x = -Vt_x / Vt_h`, never a
//! derivative of the bisection loop. The largest cone angle is a maximum over the wave angle, so
//! its derivative in gamma and Mach is the partial derivative at the peak (envelope theorem). The
//! wave angle for a cone angle is the root of `cone(gamma, M, beta) = theta`: implicit again.
//! The event cell of the march and the peak search are parts of the method, not seams of the
//! formula: the result is smooth across them. Where the slope of the cone angle in the wave angle
//! is 0 (the largest cone) the slope of the wave angle is infinite and the output is unavailable.

#![expect(
    clippy::indexing_slicing,
    reason = "fixed-size arrays indexed by loops of their own length"
)]

use crate::conical::{
    conical_shock_flow_taylor_maccoll, conical_shock_max_cone_angle_taylor_maccoll,
    conical_shock_wave_angle_taylor_maccoll, peak,
};
use crate::float::Float;
use crate::regime::ShockBranch;
use crate::uncertain::{
    Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, finish,
};
use crate::uncertain_ops::{D, add_range_warnings, forms};
use crate::uncertain_shock::ob_dual;
use crate::uncertain_wave::lenient;

type D4 = D<4>;

fn widen(a: D<3>) -> D4 {
    let mut d = [0.0; 4];
    d[..3].copy_from_slice(&a.d);
    D { v: a.v, d }
}

fn slope(a: D4, theta: D4, vr: D4, vt: D4) -> (D4, D4) {
    let c = a * (1.0 - vr * vr - vt * vt);
    let cot = theta.cos() / theta.sin();
    (
        vt,
        (vt * vt * vr - c * (2.0 * vr + vt * cot)) / (c - vt * vt),
    )
}

fn step(a: D4, theta: D4, vr: D4, vt: D4, h: D4) -> (D4, D4) {
    let d = D::c(0.0) - h;
    let mid = theta + 0.5 * d;
    let k1 = slope(a, theta, vr, vt);
    let k2 = slope(a, mid, vr + 0.5 * d * k1.0, vt + 0.5 * d * k1.1);
    let k3 = slope(a, mid, vr + 0.5 * d * k2.0, vt + 0.5 * d * k2.1);
    let k4 = slope(a, theta + d, vr + d * k3.0, vt + d * k3.1);
    let sixth = d * (1.0 / 6.0);
    (
        vr + sixth * (k1.0 + 2.0 * (k2.0 + k3.0) + k4.0),
        vt + sixth * (k1.1 + 2.0 * (k2.1 + k3.1) + k4.1),
    )
}

/// `p0/p` of an isentropic flow, with derivatives.
fn pressure_ratio(g: D4, m: D4) -> D4 {
    (g / (g - 1.0) * ((g - 1.0) * 0.5 * m * m).ln_1p()).exp()
}

/// `[cone angle, surface Mach, surface pressure ratio]` with derivatives in `(gamma, M, beta)`,
/// or `None` when no cone surface is found.
fn flow_dual(gf: f64, mf: f64, bf: f64) -> Option<[D<3>; 3]> {
    let (g3, m3, b3) = (D::<3>::var(gf, 0), D::<3>::var(mf, 1), D::<3>::var(bf, 2));
    let deflection = widen(ob_dual(0, g3, m3, b3));
    let behind = widen(ob_dual(1, g3, m3, b3));
    let (g, m, b) = (widen(g3), widen(m3), widen(b3));
    let a = 0.5 * (g - 1.0);
    let speed = (1.0 / (1.0 + 1.0 / (a * behind * behind))).sqrt();
    let steps = 4000_u32;
    let h = b * (1.0 / f64::from(steps));
    let mut theta = b;
    let mut vr = speed * (b - deflection).cos();
    let mut vt = D::c(0.0) - speed * (b - deflection).sin();
    if vt.v >= 0.0 {
        return None;
    }
    for _ in 1..steps {
        let next = step(a, theta, vr, vt, h);
        if next.1.v >= 0.0 {
            let (mut low, mut high) = (0.0_f64, h.v);
            for _ in 0..53 {
                let mid = f64::midpoint(low, high);
                if step(a, theta, vr, vt, D::c(mid)).1.v < 0.0 {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            let hv = D4::var(high, 3);
            let (radial_end, tangent_end) = step(a, theta, vr, vt, hv);
            let mut dh = [0.0; 3];
            for (i, x) in dh.iter_mut().enumerate() {
                *x = -tangent_end.d[i] / tangent_end.d[3];
            }
            let fold = |x: D4| -> D4 {
                let mut d = x.d;
                for i in 0..3 {
                    d[i] += x.d[3] * dh[i];
                }
                d[3] = 0.0;
                D { v: x.v, d }
            };
            let surface = fold(radial_end);
            // The step length of the root: value `high`, derivative `dh`.
            let root = D {
                v: high,
                d: [dh[0], dh[1], dh[2], 0.0],
            };
            let cone = theta - root;
            let squared = surface * surface;
            let mc = (squared / (a * (1.0 - squared))).sqrt();
            let mn = m * b.sin();
            let w = if mn.v > 1.0 {
                (mn - 1.0) * (mn + 1.0)
            } else {
                D::c(0.0)
            };
            let jump = 1.0 + 2.0 * g / (g + 1.0) * w;
            let rise = pressure_ratio(g, behind) / pressure_ratio(g, mc);
            let narrow = |x: D4| D::<3> {
                v: x.v,
                d: [x.d[0], x.d[1], x.d[2]],
            };
            return Some([narrow(cone), narrow(mc), narrow(jump * rise)]);
        }
        theta = theta - h;
        (vr, vt) = next;
    }
    None
}

fn no_surface() -> UncertainError {
    UncertainError::Unavailable(Unavailable {
        reason: "no cone surface for this wave angle",
    })
}

// ---------------------------------------------------------------- flow at a wave angle

/// The uncertain flow of a cone with an attached conical shock: each output has its own
/// standard deviation, or is unavailable with a reason.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConeFlowUncertain<T> {
    /// Half angle of the cone, in radians.
    pub cone_angle: Field<T>,
    /// Mach number on the cone surface.
    pub surface_mach: Field<T>,
    /// Static pressure on the cone divided by the free-stream static pressure.
    pub surface_pressure_ratio: Field<T>,
}

/// The three outputs of the conical flow with their gradients in `(gamma, mach, beta)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConeFlowPropagated<T> {
    /// Half angle of the cone, in radians.
    pub cone_angle: Propagated<T, 3>,
    /// Mach number on the cone surface.
    pub surface_mach: Propagated<T, 3>,
    /// Static pressure on the cone divided by the free-stream static pressure.
    pub surface_pressure_ratio: Propagated<T, 3>,
}

type Three<T> = [Result<Propagated<T, 3>, UncertainError>; 3];

fn flow_all<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    strict: bool,
) -> Result<Three<T>, UncertainError> {
    let (g, m, b) = (values[0], values[1], values[2]);
    let plain = conical_shock_flow_taylor_maccoll(g, m, b)?;
    let outs = flow_dual(g.to_f64(), m.to_f64(), b.to_f64()).ok_or_else(no_surface)?;
    let names = ["gamma", "mach", "beta"];
    let mach_angle = Float::asin(1.0 / m.to_f64());
    let vals = [
        plain.cone_angle,
        plain.surface_mach,
        plain.surface_pressure_ratio,
    ];
    let one = |k: usize| {
        finish(
            vals[k],
            lenient(outs[k].d, &std_devs, strict),
            values,
            std_devs,
            correlation,
            names,
            [None, None, None],
        )
        .map(|mut p| {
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
            p
        })
    };
    Ok([one(0), one(1), one(2)])
}

fn keep_hard<T>(r: &Result<Propagated<T, 3>, UncertainError>) -> Result<(), UncertainError> {
    match r {
        Err(e @ (UncertainError::BadStdDev { .. } | UncertainError::BadCorrelation { .. })) => {
            Err(*e)
        }
        _ => Ok(()),
    }
}

fn field<T: Copy>(r: &Result<Propagated<T, 3>, UncertainError>) -> Field<T> {
    match r {
        Ok(p) => Ok(p.output),
        Err(UncertainError::Unavailable(u)) => Err(*u),
        Err(_) => Err(Unavailable {
            reason: "the output is not available",
        }),
    }
}

/// The uncertain form of [`conical_shock_flow_taylor_maccoll`]: the cone angle, the surface Mach
/// number and the surface pressure ratio, each with a standard deviation.
///
/// One [`Measured`] for each real input (`gamma`, `mach`, `beta`). The values have the same bits
/// as the plain result. The surface is the root of `Vt = 0`: its derivative is implicit. A warning
/// `near_limit` names an input whose value plus or minus 2 standard deviations leaves its range
/// (`beta` between the Mach angle and pi/2). An output whose slope is not finite is unavailable
/// with a reason; the other outputs stay. When all three are unavailable the call gives an error.
///
/// # Usage
///
/// Use it when the shock angle, the Mach number or gamma is a measured number and you need the
/// standard deviation of the cone state.
///
/// # See also
///
/// - [`conical_shock_flow_taylor_maccoll`]: the plain call.
/// - [`conical_shock_flow_taylor_maccoll_propagate`]: the form with arrays and a correlation matrix.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`] for a
/// standard deviation that is negative, infinite or NaN, and [`UncertainError::Unavailable`] when
/// no output is available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{conical_shock_flow_taylor_maccoll_u, uncertain::Measured};
/// let g = Measured::new(1.4_f64, 0.01).unwrap();
/// let m = Measured::new(2.0_f64, 0.02).unwrap();
/// let b = Measured::new(0.7_f64, 0.005).unwrap();
/// let r = conical_shock_flow_taylor_maccoll_u(g, m, b).unwrap();
/// assert!(r.cone_angle.unwrap().std_dev > 0.0);
/// ```
///
/// # References
///
/// - Same method as `conical_shock_flow_taylor_maccoll`.
/// - Gap: the Taylor-Maccoll paper was not read; steps not written.
pub fn conical_shock_flow_taylor_maccoll_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    beta: Measured<T>,
) -> Result<ConeFlowUncertain<T>, UncertainError> {
    let all = flow_all(
        [gamma.value(), mach.value(), beta.value()],
        [gamma.std_dev(), mach.std_dev(), beta.std_dev()],
        None,
        false,
    )?;
    for r in &all {
        keep_hard(r)?;
    }
    let out = ConeFlowUncertain {
        cone_angle: field(&all[0]),
        surface_mach: field(&all[1]),
        surface_pressure_ratio: field(&all[2]),
    };
    if let (Err(u), Err(_), Err(_)) = (out.cone_angle, out.surface_mach, out.surface_pressure_ratio)
    {
        return Err(UncertainError::Unavailable(u));
    }
    Ok(out)
}

/// The lower-level form of [`conical_shock_flow_taylor_maccoll_u`]: arrays `[gamma, mach, beta]`
/// of values and standard deviations, an optional correlation matrix, and the full gradient of
/// each output.
///
/// # Usage
///
/// Use it when the inputs are linked, or when you need the gradient. The gradient holds the
/// full partial derivative of every input, also of an exact input. An output without a finite
/// slope gives an error also when the inputs are exact.
///
/// # See also
///
/// - [`conical_shock_flow_taylor_maccoll_u`]: the form with one measured number for each input.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::conical_shock_flow_taylor_maccoll_propagate;
/// let p = conical_shock_flow_taylor_maccoll_propagate([1.4_f64, 2.0, 0.7], [0.0; 3], None).unwrap();
/// assert_eq!(p.cone_angle.output.std_dev, 0.0);
/// ```
///
/// # References
///
/// - Same method as `conical_shock_flow_taylor_maccoll`.
/// - Gap: the Taylor-Maccoll paper was not read; steps not written.
pub fn conical_shock_flow_taylor_maccoll_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<ConeFlowPropagated<T>, UncertainError> {
    let [a, b, c] = flow_all(values, std_devs, correlation, true)?;
    Ok(ConeFlowPropagated {
        cone_angle: a?,
        surface_mach: b?,
        surface_pressure_ratio: c?,
    })
}

// ---------------------------------------------------------------- largest cone angle

fn max_propagate<T: Float>(
    _kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (g, m) = (values[0], values[1]);
    let plain = conical_shock_max_cone_angle_taylor_maccoll(g, m)?;
    let beta = peak(g, m)?.0;
    // Envelope theorem: the wave angle is at the maximum, so only the partial derivatives count.
    let outs = flow_dual(g.to_f64(), m.to_f64(), beta.to_f64()).ok_or_else(no_surface)?;
    let grad = [outs[0].d[0], outs[0].d[1]];
    let names = ["gamma", "mach"];
    let mut p = finish(
        plain,
        lenient(grad, &std_devs, strict),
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
        [Some((1.0, true)), Some((1.0, true))],
        [None, None],
    );
    Ok(p)
}

forms!(
    2,
    conical_shock_max_cone_angle_taylor_maccoll_u,
    conical_shock_max_cone_angle_taylor_maccoll_propagate,
    conical_shock_max_cone_angle_taylor_maccoll,
    "the largest attached cone half angle (radians)",
    max_propagate,
    0,
    (gamma, mach),
    (1.4, 2.0),
    [1.4_f64, 2.0],
    [0.0, 0.0],
    "The derivative is the partial derivative at the peak wave angle. The peak search is not a seam of the formula."
);

// ---------------------------------------------------------------- wave angle for a cone angle

fn wave_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    branch: ShockBranch,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let (g, m, th) = (values[0], values[1], values[2]);
    let plain = conical_shock_wave_angle_taylor_maccoll(g, m, th, branch)?;
    let outs = flow_dual(g.to_f64(), m.to_f64(), plain.to_f64()).ok_or_else(no_surface)?;
    // Variables of the cone angle: gamma, M, beta. The implicit derivative uses its slope in beta.
    let c = outs[0].d;
    let grad = [-c[0] / c[2], -c[1] / c[2], 1.0 / c[2]];
    let names = ["gamma", "mach", "cone_angle"];
    let mut p = finish(
        plain,
        lenient(grad, &std_devs, strict),
        values,
        std_devs,
        correlation,
        names,
        [None, None, None],
    )?;
    let theta_max = conical_shock_max_cone_angle_taylor_maccoll(g, m)?.to_f64();
    add_range_warnings(
        &mut p,
        names,
        values,
        std_devs,
        [Some((1.0, true)), Some((1.0, true)), Some((0.0, true))],
        [None, None, Some((theta_max, false))],
    );
    Ok(p)
}

/// The uncertain form of [`conical_shock_wave_angle_taylor_maccoll`]: the wave angle (radians)
/// for a cone angle, with a standard deviation.
///
/// One [`Measured`] for each real input (`gamma`, `mach`, `cone_angle`); the branch stays plain.
/// The value has the same bits as the plain result. The derivative is the implicit derivative of
/// the equation that is solved. A warning `near_limit` names an input whose value plus or minus 2
/// standard deviations leaves its range; for `cone_angle` the range ends at the largest attached
/// cone. At the largest cone the slope is infinite and the output is unavailable.
///
/// # Usage
///
/// Use it when the cone angle, the Mach number or gamma is a measured number and you need the
/// standard deviation of the shock angle. Pass the branch as for the plain function.
///
/// # See also
///
/// - [`conical_shock_wave_angle_taylor_maccoll`]: the plain call.
/// - [`conical_shock_wave_angle_taylor_maccoll_propagate`]: the form with arrays and a correlation matrix.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`] for a
/// standard deviation that is negative, infinite or NaN, and [`UncertainError::Unavailable`] where
/// the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{ShockBranch, conical_shock_wave_angle_taylor_maccoll_u, uncertain::Measured};
/// let g = Measured::new(1.4_f64, 0.01).unwrap();
/// let m = Measured::new(2.0_f64, 0.02).unwrap();
/// let t = Measured::new(0.2_f64, 0.005).unwrap();
/// let r = conical_shock_wave_angle_taylor_maccoll_u(g, m, t, ShockBranch::Weak).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// - Same method as `conical_shock_wave_angle_taylor_maccoll`.
/// - Gap: the Taylor-Maccoll paper was not read; steps not written.
pub fn conical_shock_wave_angle_taylor_maccoll_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    cone_angle: Measured<T>,
    branch: ShockBranch,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(wave_propagate(
        [gamma.value(), mach.value(), cone_angle.value()],
        [gamma.std_dev(), mach.std_dev(), cone_angle.std_dev()],
        None,
        branch,
        false,
    )?
    .output)
}

/// The lower-level form of [`conical_shock_wave_angle_taylor_maccoll_u`]: arrays
/// `[gamma, mach, cone_angle]` of values and standard deviations, an optional correlation matrix,
/// and the full gradient.
///
/// # Usage
///
/// Use it when the inputs are linked, or when you need the gradient. The gradient holds the
/// full partial derivative of every input, also of an exact input.
///
/// # See also
///
/// - [`conical_shock_wave_angle_taylor_maccoll_u`]: the form with one measured number for each input.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{ShockBranch, conical_shock_wave_angle_taylor_maccoll_propagate};
/// let p = conical_shock_wave_angle_taylor_maccoll_propagate([1.4_f64, 2.0, 0.2], [0.0; 3], None, ShockBranch::Weak)
///     .unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # References
///
/// - Same method as `conical_shock_wave_angle_taylor_maccoll`.
/// - Gap: the Taylor-Maccoll paper was not read; steps not written.
pub fn conical_shock_wave_angle_taylor_maccoll_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    branch: ShockBranch,
) -> Result<Propagated<T, 3>, UncertainError> {
    wave_propagate(values, std_devs, correlation, branch, true)
}

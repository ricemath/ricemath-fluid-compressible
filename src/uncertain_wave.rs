//! Uncertain forms (`_u`, `_propagate`) of the oblique shock critical-angle functions and of
//! `oblique_shock_wave_angle` (part 3).
//!
//! The critical angles have a closed formula in the plain code: the derivatives come from the same
//! formula in a private value-with-derivatives type. The wave angle for a given deflection is the
//! root of `theta(gamma, M, beta) = theta`: its derivatives are implicit,
//! `d beta/d x = -theta_x / theta_beta`, never a derivative of the root search. The formulas have no
//! seam; at Mach 1 the slope of a wave angle in Mach is infinite and the output is unavailable
//! where Mach has a standard deviation.

#![expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "exact tests of a range edge; a NaN std_dev must fail the test u > 0"
)]

use crate::float::Float;
use crate::oblique::{
    oblique_shock_max_deflection_wave_angle, oblique_shock_sonic_deflection,
    oblique_shock_sonic_wave_angle,
};
use crate::oblique_wave::oblique_shock_wave_angle;
use crate::regime::ShockBranch;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, finish};
use crate::uncertain_ops::{D, add_range_warnings, forms};
use crate::uncertain_shock::ob_dual;

/// The `_u` rule for an input without a finite slope: the slope of an exact input is not used.
pub(crate) fn lenient<const N: usize, T: Float>(
    mut grad: [f64; N],
    std_devs: &[T; N],
    strict: bool,
) -> [f64; N] {
    if !strict {
        for (g, s) in grad.iter_mut().zip(std_devs) {
            if !g.is_finite() && !(s.to_f64() > 0.0) {
                *g = 0.0;
            }
        }
    }
    grad
}

/// `(wave angle, deflection)` of the critical point (`sonic`: the flow behind is at Mach 1;
/// otherwise the maximum deflection), with derivatives in `(gamma, M)`.
fn crit_dual(sonic: bool, g: D<2>, m: D<2>) -> (D<2>, D<2>) {
    let x = m * m;
    let w = (m - 1.0) * (m + 1.0);
    let gm1 = g - 1.0;
    let gp1 = g + 1.0;
    let (root, a) = if sonic {
        (
            (gp1 * ((gp1 * x - 2.0 * (3.0 - g)) * x + g + 9.0)).sqrt(),
            (3.0 * g - 1.0) * x + (3.0 - g),
        )
    } else {
        (
            (gp1 * ((gp1 * x + 8.0 * gm1) * x + 16.0)).sqrt(),
            (3.0 * g - 1.0) * x + 4.0,
        )
    };
    let frac = 2.0 * (gm1 * x + 2.0) / (a + root);
    let om = w * frac / x;
    let s2 = 1.0 - om;
    let beta = s2.sqrt().atan2(om.sqrt());
    let ms1 = w * (1.0 - frac);
    let theta = (2.0 * om.sqrt() * ms1).atan2(s2.sqrt() * (x * (gm1 + 2.0 * om) + 2.0));
    (beta, theta)
}

/// `kind`: 0 wave angle of the maximum deflection, 1 sonic wave angle, 2 sonic deflection.
fn crit_propagate<T: Float>(
    kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (g, m) = (values[0], values[1]);
    let plain = match kind {
        0 => oblique_shock_max_deflection_wave_angle(g, m),
        1 => oblique_shock_sonic_wave_angle(g, m),
        _ => oblique_shock_sonic_deflection(g, m),
    }?;
    let (gf, mf) = (g.to_f64(), m.to_f64());
    let grad = if mf.to_bits() == 1.0_f64.to_bits() {
        // At Mach 1 the wave angle is pi/2 with an infinite slope in Mach (a square root);
        // the deflection is 0 and grows like (M - 1)^(3/2).
        if kind == 2 {
            [0.0, 0.0]
        } else {
            [0.0, f64::INFINITY]
        }
    } else {
        let (b, t) = crit_dual(kind >= 1, D::var(gf, 0), D::var(mf, 1));
        if kind == 2 { t.d } else { b.d }
    };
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
        [Some((1.0, true)), Some((1.0, false))],
        [None, None],
    );
    Ok(p)
}

macro_rules! crit_forms {
    ($kind:expr, $u:ident, $prop:ident, $plain:ident, $what:expr, $note:literal) => {
        forms!(
            2,
            $u,
            $prop,
            $plain,
            $what,
            crit_propagate,
            $kind,
            (gamma, mach),
            (1.4, 2.0),
            [1.4_f64, 2.0],
            [0.0, 0.0],
            $note
        );
    };
}
crit_forms!(
    0,
    oblique_shock_max_deflection_wave_angle_u,
    oblique_shock_max_deflection_wave_angle_propagate,
    oblique_shock_max_deflection_wave_angle,
    "the wave angle of the largest attached deflection (radians)",
    "The formula has no seam. At Mach 1 the slope in Mach is infinite: with a standard deviation of Mach above 0 the output is unavailable."
);
crit_forms!(
    1,
    oblique_shock_sonic_wave_angle_u,
    oblique_shock_sonic_wave_angle_propagate,
    oblique_shock_sonic_wave_angle,
    "the wave angle at which the flow behind the shock is at Mach 1 (radians)",
    "The formula has no seam. At Mach 1 the slope in Mach is infinite: with a standard deviation of Mach above 0 the output is unavailable."
);
crit_forms!(
    2,
    oblique_shock_sonic_deflection_u,
    oblique_shock_sonic_deflection_propagate,
    oblique_shock_sonic_deflection,
    "the deflection at which the flow behind the shock is at Mach 1 (radians)",
    "The formula has no seam; at Mach 1 the slope is 0."
);

// ---------------------------------------------------------------- wave angle for a deflection

fn wave_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    branch: ShockBranch,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let (g, m, th) = (values[0], values[1], values[2]);
    let plain = oblique_shock_wave_angle(g, m, th, branch)?;
    let (gf, mf) = (g.to_f64(), m.to_f64());
    let bf = plain.to_f64();
    let d = ob_dual(0, D::var(gf, 0), D::var(mf, 1), D::var(bf, 2));
    // Variables of `d`: gamma, M, beta. The implicit derivative uses theta_beta at the root.
    let tb = d.d[2];
    let grad = [-d.d[0] / tb, -d.d[1] / tb, 1.0 / tb];
    let names = ["gamma", "mach", "theta"];
    let mut p = finish(
        plain,
        lenient(grad, &std_devs, strict),
        values,
        std_devs,
        correlation,
        names,
        [None, None, None],
    )?;
    let theta_max = crate::oblique::oblique_shock_max_deflection(g, m)?.to_f64();
    add_range_warnings(
        &mut p,
        names,
        values,
        std_devs,
        [Some((1.0, true)), Some((1.0, false)), Some((0.0, false))],
        [None, None, Some((theta_max, false))],
    );
    Ok(p)
}

/// The uncertain form of [`oblique_shock_wave_angle`]: the wave angle (radians) for a deflection,
/// with a standard deviation.
///
/// One [`Measured`] for each real input (`gamma`, `mach`, `theta`); the branch stays plain. The
/// value has the same bits as the plain result. The derivative is the implicit derivative of the
/// equation that is solved. A warning `near_limit` names an input whose value plus or minus 2
/// standard deviations leaves its range; for `theta` the range ends at the largest attached
/// deflection. At the largest deflection the slope is infinite and the output is unavailable.
///
/// # Usage
///
/// Use it when the deflection, the Mach number or gamma is a measured number and you need the
/// standard deviation of the wave angle. Pass the branch as for the plain function.
///
/// # See also
///
/// - [`oblique_shock_wave_angle`]: the plain call.
/// - [`oblique_shock_wave_angle_propagate`]: the form with arrays and a correlation matrix.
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
/// use ricemath_fluid_compressible::{ShockBranch, oblique_shock_wave_angle_u, uncertain::Measured};
/// let g = Measured::new(1.4_f64, 0.01).unwrap();
/// let m = Measured::new(2.0_f64, 0.02).unwrap();
/// let t = Measured::new(0.2_f64, 0.005).unwrap();
/// let r = oblique_shock_wave_angle_u(g, m, t, ShockBranch::Weak).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// - Same method as `oblique_shock_wave_angle`.
/// - Gap: numeric root whose bracket needs the maximum-deflection angle (not derived); no source read.
pub fn oblique_shock_wave_angle_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    theta: Measured<T>,
    branch: ShockBranch,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(wave_propagate(
        [gamma.value(), mach.value(), theta.value()],
        [gamma.std_dev(), mach.std_dev(), theta.std_dev()],
        None,
        branch,
        false,
    )?
    .output)
}

/// The lower-level form of [`oblique_shock_wave_angle_u`]: arrays `[gamma, mach, theta]` of values
/// and standard deviations, an optional correlation matrix, and the full gradient.
///
/// # Usage
///
/// Use it when the inputs are linked, or when you need the gradient. The gradient holds the
/// full partial derivative of every input, also of an exact input.
///
/// # See also
///
/// - [`oblique_shock_wave_angle_u`]: the form with one measured number for each input.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1, or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::{ShockBranch, oblique_shock_wave_angle_propagate};
/// let p = oblique_shock_wave_angle_propagate([1.4_f64, 2.0, 0.2], [0.0; 3], None, ShockBranch::Weak)
///     .unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # References
///
/// - Same method as `oblique_shock_wave_angle`.
/// - Gap: numeric root whose bracket needs the maximum-deflection angle (not derived); no source read.
pub fn oblique_shock_wave_angle_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    branch: ShockBranch,
) -> Result<Propagated<T, 3>, UncertainError> {
    wave_propagate(values, std_devs, correlation, branch, true)
}

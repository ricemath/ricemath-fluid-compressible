//! Uncertain forms (`_u`, `_propagate`) of the Rayleigh ratio and Prandtl-Meyer functions (part 3).
//!
//! Derivatives are exact. Rayleigh ratios use a private value-with-derivatives type. The
//! Prandtl-Meyer angle uses its closed derivatives; the two inverse functions use the implicit
//! derivative of `nu(gamma, M) = nu`, never a derivative of the root search. The plain function
//! `prandtl_meyer_angle` changes its expression at `sqrt(M^2 - 1) = 1/2`; the step of the value
//! across that seam is calculated at run time. All derivative work is in `f64`.

use crate::float::Float;
use crate::prandtl_meyer::{
    expansion_fan_mach, mach_angle, prandtl_meyer_angle, prandtl_meyer_mach,
    prandtl_meyer_max_angle,
};
use crate::rayleigh::{
    rayleigh_density_ratio, rayleigh_pressure_ratio, rayleigh_temperature_ratio,
    rayleigh_velocity_ratio,
};
use crate::uncertain::{Propagated, UncertainError, finish};
use crate::uncertain_ops::{D, add_range_warnings, apply_corner, forms};

type Lim<const N: usize> = [Option<(f64, bool)>; N];

/// The `_u` rule for an input without a finite slope: the slope of an exact input is not used.
/// `_propagate` (`strict`) keeps the non-finite slope, and `finish` then gives an error.
fn lenient<const N: usize, T: Float>(
    mut grad: [f64; N],
    std_devs: &[T; N],
    strict: bool,
) -> [f64; N] {
    if !strict {
        for (g, s) in grad.iter_mut().zip(std_devs) {
            if !g.is_finite()
                && !matches!(
                    s.to_f64().partial_cmp(&0.0),
                    Some(core::cmp::Ordering::Greater)
                )
            {
                *g = 0.0;
            }
        }
    }
    grad
}

// ---------------------------------------------------------------- Rayleigh

fn ray_propagate<T: Float>(
    kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (g, m) = (values[0], values[1]);
    let plain = match kind {
        0 => rayleigh_pressure_ratio(g, m),
        1 => rayleigh_temperature_ratio(g, m),
        2 => rayleigh_density_ratio(g, m),
        _ => rayleigh_velocity_ratio(g, m),
    }?;
    let (gf, mf) = (g.to_f64(), m.to_f64());
    let (gd, md) = (D::<2>::var(gf, 0), D::<2>::var(mf, 1));
    let grad = if mf == 0.0 {
        // Pressure: dp/dM = 0 at M = 0. Temperature and velocity ratios vanish like M^2.
        match kind {
            0 => (D::c(1.0) * (gd + 1.0) / (gd * (md * md) + 1.0)).d,
            _ => [0.0, 0.0],
        }
    } else {
        let r = 1.0 / (md * md);
        match kind {
            0 => ((gd + 1.0) / (gd * (md * md) + 1.0)).d,
            1 => {
                let t = (gd + 1.0) / (1.0 / md + gd * md);
                (t * t).d
            }
            2 => ((r + gd) / (gd + 1.0)).d,
            _ => ((gd + 1.0) / (r + gd)).d,
        }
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
    let lo: Lim<2> = [Some((1.0, true)), Some((0.0, kind == 2))];
    add_range_warnings(&mut p, names, values, std_devs, lo, [None, None]);
    Ok(p)
}

macro_rules! ray_forms {
    ($kind:expr, $u:ident, $prop:ident, $plain:ident, $what:expr) => {
        forms!(
            2,
            $u,
            $prop,
            $plain,
            $what,
            ray_propagate,
            $kind,
            (gamma, mach),
            (1.4, 2.0),
            [1.4_f64, 2.0],
            [0.0, 0.0],
            "The formula has no seam. Mach must stay at or above 0 (above 0 for the density ratio); nearer than 2 standard deviations gives the warning."
        );
    };
}
ray_forms!(
    0,
    rayleigh_pressure_ratio_u,
    rayleigh_pressure_ratio_propagate,
    rayleigh_pressure_ratio,
    "the pressure ratio p/p*"
);
ray_forms!(
    1,
    rayleigh_temperature_ratio_u,
    rayleigh_temperature_ratio_propagate,
    rayleigh_temperature_ratio,
    "the temperature ratio T/T*"
);
ray_forms!(
    2,
    rayleigh_density_ratio_u,
    rayleigh_density_ratio_propagate,
    rayleigh_density_ratio,
    "the density ratio rho/rho*"
);
ray_forms!(
    3,
    rayleigh_velocity_ratio_u,
    rayleigh_velocity_ratio_propagate,
    rayleigh_velocity_ratio,
    "the velocity ratio V/V*"
);

// ---------------------------------------------------------------- Prandtl-Meyer

/// `[d nu/d gamma, d nu/d M]` of the Prandtl-Meyer angle at `mach >= 1`.
fn nu_grad(g: f64, m: f64) -> [f64; 2] {
    let x2 = (m - 1.0) * (m + 1.0);
    let x = Float::sqrt(x2);
    let k = (g + 1.0) / (g - 1.0);
    let dk = -2.0 / ((g - 1.0) * (g - 1.0));
    let dm = x / (m * (1.0 + (g - 1.0) / 2.0 * m * m));
    let dg = if x <= 0.5 {
        // Series in x, differentiated term by term (no cancellation near M = 1).
        let ik = 1.0 / k;
        let dik = -dk / (k * k);
        let mut ikp = 1.0; // ik^n
        let mut xp = x2 * x;
        let mut sum = 0.0;
        for n in 0..200 {
            let nn = f64::from(n);
            let term = -(nn + 1.0) * ikp * dik * xp / (2.0 * nn + 3.0);
            sum += term;
            if Float::abs(term) <= 1e-18 * Float::abs(sum) {
                break;
            }
            ikp *= ik;
            xp = -xp * x2;
        }
        sum
    } else {
        let rk = Float::sqrt(k);
        let dnu_dk = Float::atan(x / rk) / (2.0 * rk) - x / (2.0 * (k + x2));
        dnu_dk * dk
    };
    [dg, dm]
}

/// The step of `prandtl_meyer_angle` across its seam `sqrt(M^2 - 1) = 1/2`, in the precision `T`.
fn nu_seam_step<T: Float>(gamma: T) -> f64 {
    let k = (gamma + T::ONE) / (gamma - T::ONE);
    let x = T::HALF;
    let inv_k = T::ONE / k;
    let mut k_power = inv_k;
    let x_squared = x * x;
    let mut x_power = x_squared * x;
    let mut sum = T::ZERO;
    for n in 0..80 {
        let term = (T::ONE - k_power) * x_power / T::from_f64(f64::from(2 * n + 3));
        sum = sum + term;
        if term.abs() <= T::EPSILON * sum.abs() {
            break;
        }
        k_power = k_power * inv_k;
        x_power = -x_power * x_squared;
    }
    let root_k = k.sqrt();
    let closed = root_k * (x / root_k).atan() - x.atan();
    Float::abs((sum - closed).to_f64())
}

const SEAM_X: f64 = 0.5;

/// The Mach number of the seam `sqrt(M^2 - 1) = 1/2`.
fn seam_mach() -> f64 {
    Float::sqrt(1.25)
}

/// True when `mach` is within 2 standard deviations (of the branch variable `x`) of the seam.
fn near_seam(mach: f64, sd_mach: f64) -> bool {
    if !matches!(
        sd_mach.partial_cmp(&0.0),
        Some(core::cmp::Ordering::Greater)
    ) || mach <= 1.0
    {
        return false;
    }
    let x = Float::sqrt((mach - 1.0) * (mach + 1.0));
    let sd_x = mach / x * sd_mach;
    Float::abs(x - SEAM_X) <= 2.0 * sd_x
}

fn pm_angle_propagate<T: Float>(
    _kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (g, m) = (values[0], values[1]);
    let plain = prandtl_meyer_angle(g, m)?;
    let grad = nu_grad(g.to_f64(), m.to_f64());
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
    if near_seam(m.to_f64(), std_devs[1].to_f64()) {
        apply_corner(&mut p, nu_seam_step(g), "mach")?;
    }
    Ok(p)
}

forms!(
    2,
    prandtl_meyer_angle_u,
    prandtl_meyer_angle_propagate,
    prandtl_meyer_angle,
    "the Prandtl-Meyer angle (radians)",
    pm_angle_propagate,
    0,
    (gamma, mach),
    (1.4, 2.0),
    [1.4_f64, 2.0],
    [0.0, 0.0],
    "The plain function changes its expression at Mach sqrt(5)/2; within 2 standard deviations the result has the warning and the standard deviation grows by the step of the value (a corner), or the output is unavailable if the step is larger than 0.01 times the standard deviation (a jump)."
);

fn pm_max_propagate<T: Float>(
    _kind: u8,
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
    _strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let g = values[0];
    let plain = prandtl_meyer_max_angle(g)?;
    let gf = g.to_f64();
    let k = (gf + 1.0) / (gf - 1.0);
    let dk = -2.0 / ((gf - 1.0) * (gf - 1.0));
    let grad = [core::f64::consts::FRAC_PI_2 * 0.5 / Float::sqrt(k) * dk];
    let names = ["gamma"];
    let mut p = finish(plain, grad, values, std_devs, correlation, names, [None])?;
    add_range_warnings(&mut p, names, values, std_devs, [Some((1.0, true))], [None]);
    Ok(p)
}

forms!(
    1,
    prandtl_meyer_max_angle_u,
    prandtl_meyer_max_angle_propagate,
    prandtl_meyer_max_angle,
    "the largest Prandtl-Meyer angle (radians)",
    pm_max_propagate,
    0,
    (gamma),
    (1.4),
    [1.4_f64],
    [0.0],
    "The formula has no seam. Gamma must stay above 1; nearer than 2 standard deviations gives the warning."
);

fn pm_mach_propagate<T: Float>(
    _kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (g, nu) = (values[0], values[1]);
    let plain = prandtl_meyer_mach(g, nu)?;
    let (gf, mf) = (g.to_f64(), plain.to_f64());
    let grad = if mf.partial_cmp(&1.0) == Some(core::cmp::Ordering::Equal) {
        // M(gamma, 0) = 1 for every gamma; the slope in nu is infinite.
        [0.0, f64::INFINITY]
    } else {
        let [fg, fm] = nu_grad(gf, mf);
        [-fg / fm, 1.0 / fm]
    };
    let names = ["gamma", "nu"];
    let mut p = finish(
        plain,
        lenient(grad, &std_devs, strict),
        values,
        std_devs,
        correlation,
        names,
        [None, None],
    )?;
    let nu_max = prandtl_meyer_max_angle(g)?.to_f64();
    add_range_warnings(
        &mut p,
        names,
        values,
        std_devs,
        [Some((1.0, true)), Some((0.0, false))],
        [None, Some((nu_max, true))],
    );
    // The solver compares the angle at the seam: the output Mach number near the seam.
    let sd = p.output.std_dev.to_f64();
    if near_seam(mf, sd) {
        let [_, fm] = nu_grad(gf, seam_mach());
        apply_corner(&mut p, nu_seam_step(g) / fm, "nu")?;
    }
    Ok(p)
}

forms!(
    2,
    prandtl_meyer_mach_u,
    prandtl_meyer_mach_propagate,
    prandtl_meyer_mach,
    "the Mach number for a Prandtl-Meyer angle",
    pm_mach_propagate,
    0,
    (gamma, nu),
    (1.4, 0.3),
    [1.4_f64, 0.3],
    [0.0, 0.0],
    "The derivative is the implicit derivative of the equation that is solved. At nu = 0 the slope in nu is infinite: with a standard deviation of nu above 0 the output is unavailable. The angle formula has a seam at Mach sqrt(5)/2: near it the result is a corner or a jump as for the angle."
);

fn fan_propagate<T: Float>(
    _kind: u8,
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let (g, m, turn) = (values[0], values[1], values[2]);
    let plain = expansion_fan_mach(g, m, turn)?;
    let (gf, m1, m2) = (g.to_f64(), m.to_f64(), plain.to_f64());
    let grad = if m2.partial_cmp(&1.0) == Some(core::cmp::Ordering::Equal) {
        // M = 1 and no turn: the output follows M with slope 1; the slope in turn is infinite.
        [0.0, 1.0, f64::INFINITY]
    } else {
        let [g1, d1] = nu_grad(gf, m1);
        let [g2, d2] = nu_grad(gf, m2);
        [(g1 - g2) / d2, d1 / d2, 1.0 / d2]
    };
    let names = ["gamma", "mach", "turn"];
    let mut p = finish(
        plain,
        lenient(grad, &std_devs, strict),
        values,
        std_devs,
        correlation,
        names,
        [None, None, None],
    )?;
    let nu_max = prandtl_meyer_max_angle(g)?.to_f64();
    let nu_in = prandtl_meyer_angle(g, m)?.to_f64();
    add_range_warnings(
        &mut p,
        names,
        values,
        std_devs,
        [Some((1.0, true)), Some((1.0, false)), Some((0.0, false))],
        [None, None, Some((nu_max - nu_in, true))],
    );
    // Two seams: the angle of the input Mach number, and the angle of the output Mach number.
    let mut s = 0.0;
    let mut seam_input = "mach";
    let [_, d2] = nu_grad(gf, m2);
    if near_seam(m1, std_devs[1].to_f64()) {
        s += nu_seam_step(g) / d2;
    }
    if near_seam(m2, p.output.std_dev.to_f64()) {
        s += nu_seam_step(g) / nu_grad(gf, seam_mach())[1];
        seam_input = "mach";
    }
    if s > 0.0 {
        apply_corner(&mut p, s, seam_input)?;
    }
    Ok(p)
}

forms!(
    3,
    expansion_fan_mach_u,
    expansion_fan_mach_propagate,
    expansion_fan_mach,
    "the Mach number after an expansion turn",
    fan_propagate,
    0,
    (gamma, mach, turn),
    (1.4, 2.0, 0.1),
    [1.4_f64, 2.0, 0.1],
    [0.0, 0.0, 0.0],
    "The derivative is the implicit derivative of the equation that is solved. The angle formula has a seam at Mach sqrt(5)/2, for the input and for the output Mach number: near a seam the result is a corner or a jump as for the angle. At Mach 1 with no turn the slope in turn is infinite."
);

fn mu_propagate<T: Float>(
    _kind: u8,
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let m = values[0];
    let plain = mach_angle(m)?;
    let mf = m.to_f64();
    let grad = [-1.0 / (mf * Float::sqrt((mf - 1.0) * (mf + 1.0)))];
    let names = ["mach"];
    let mut p = finish(
        plain,
        lenient(grad, &std_devs, strict),
        values,
        std_devs,
        correlation,
        names,
        [None],
    )?;
    add_range_warnings(
        &mut p,
        names,
        values,
        std_devs,
        [Some((1.0, false))],
        [None],
    );
    Ok(p)
}

forms!(
    1,
    mach_angle_u,
    mach_angle_propagate,
    mach_angle,
    "the Mach angle (radians)",
    mu_propagate,
    0,
    (mach),
    (2.0),
    [2.0_f64],
    [0.0],
    "The formula has no seam. At Mach 1 the slope is infinite: with a standard deviation above 0 the output is unavailable; nearer than 2 standard deviations above 1 gives the warning."
);

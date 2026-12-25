//! Writes the validation report: one JSON object per public function and each of `f64` and `f32`.
//!
//! Order: modules as declared in `src/lib.rs`, then functions as declared in each module,
//! `f64` before `f32`. Keys: `name`, `type`, `rows`, `error_rows`, `x_rows`, `worst`.
//! `worst` uses the format `{:.3e}`.

#[path = "../tests/common/mod.rs"]
mod common;

use core::fmt::Write as _;
use std::io::Write as _;

#[rustfmt::skip] // generated file
#[path = "../tests/expansion_x28/refs.rs"]
mod x28_refs;
#[rustfmt::skip] // generated file
#[path = "../tests/pipe_flow/refs.rs"]
mod pipe_refs;

use ricemath_fluid_compressible::{
    Error, Float, expansion_fan_mach, fanno_density_ratio, fanno_friction_parameter,
    fanno_mach_from_friction_parameter, fanno_mach_from_pressure_ratio,
    fanno_mach_from_temperature_ratio, fanno_mach_from_total_pressure_ratio, fanno_pressure_ratio,
    fanno_temperature_ratio, fanno_total_pressure_ratio, fanno_velocity_ratio,
    isentropic_area_ratio, isentropic_density_ratio, isentropic_mach_from_area_ratio,
    isentropic_mach_from_density_ratio, isentropic_mach_from_pressure_ratio,
    isentropic_mach_from_temperature_ratio, isentropic_pressure_ratio,
    isentropic_temperature_ratio, mach_angle, normal_shock_density_ratio, normal_shock_mach,
    normal_shock_mach_from_density_ratio, normal_shock_mach_from_downstream_mach,
    normal_shock_mach_from_pressure_ratio, normal_shock_mach_from_temperature_ratio,
    normal_shock_mach_from_total_pressure_ratio, normal_shock_pitot_ratio,
    normal_shock_pressure_ratio, normal_shock_temperature_ratio, normal_shock_total_pressure_ratio,
    oblique_shock_deflection, oblique_shock_downstream_mach, oblique_shock_max_deflection,
    oblique_shock_max_deflection_wave_angle, oblique_shock_sonic_deflection,
    oblique_shock_sonic_wave_angle, oblique_shock_wave_angle, prandtl_meyer_angle,
    prandtl_meyer_mach, prandtl_meyer_max_angle, rayleigh_density_ratio,
    rayleigh_mach_from_pressure_ratio, rayleigh_mach_from_total_pressure_ratio,
    rayleigh_mach_from_total_temperature_ratio, rayleigh_pressure_ratio,
    rayleigh_temperature_ratio, rayleigh_total_pressure_ratio, rayleigh_total_temperature_ratio,
    rayleigh_velocity_ratio,
};

fn push_entry(out: &mut String, name: &str, ty: &str, report: &common::Report) {
    let rows = report.rows;
    let error_rows = report.error_rows;
    let x_rows = report.x_rows;
    let worst = format!("{:.3e}", report.worst);
    let written = writeln!(
        out,
        "{{\"name\":\"{name}\",\"type\":\"{ty}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{worst}}},"
    );
    assert!(written.is_ok(), "writing to a String cannot fail");
}

fn argument<T: Float>(args: &[T], index: usize) -> Result<T, Error> {
    args.get(index).copied().ok_or(Error::InvalidInput {
        name: "args",
        reason: "missing replay argument",
    })
}

macro_rules! replay_both {
    ($out:ident, $name:ident, |$branch:tt, $args:ident| $call:expr) => {
        replay_both!($out, $name, stringify!($name), |$branch, $args| $call);
    };
    ($out:ident, $name:ident, $label:expr, |$branch:tt, $args:ident| $call:expr) => {{
        let name = stringify!($name);
        let report_f64 = common::replay::<f64, _>(name, |$branch, $args| $call);
        let report_f32 = common::replay::<f32, _>(name, |$branch, $args| $call);
        push_entry(&mut $out, $label, "f64", &report_f64);
        push_entry(&mut $out, $label, "f32", &report_f32);
    }};
}

macro_rules! two {
    ($out:ident, $name:ident) => {
        replay_both!($out, $name, |_, a| $name(argument(a, 0)?, argument(a, 1)?));
    };
}

macro_rules! three {
    ($out:ident, $name:ident) => {
        replay_both!($out, $name, |_, a| $name(
            argument(a, 0)?,
            argument(a, 1)?,
            argument(a, 2)?
        ));
    };
}

macro_rules! one {
    ($out:ident, $name:ident) => {
        replay_both!($out, $name, |_, a| $name(argument(a, 0)?));
    };
}

macro_rules! regime {
    ($out:ident, $name:ident) => {
        replay_both!($out, $name, |b, a| $name(
            argument(a, 0)?,
            argument(a, 1)?,
            common::regime(b)
        ));
    };
}

macro_rules! wave {
    ($out:ident, $name:ident) => {
        replay_both!($out, $name, |b, a| $name(
            argument(a, 0)?,
            argument(a, 1)?,
            argument(a, 2)?,
            common::shock_branch(b)
        ));
    };
}

// Replay the scalar oracle keys through batch calls, with batch report names.
fn append_batch(body: &mut String) {
    let mut entries = String::new();
    macro_rules! batch {
        ($scalar:ident, $batch:ident) => {
            replay_both!(entries, $scalar, stringify!($batch), |_, a| {
                let mut out = [Ok(0.0)];
                let result = ricemath_fluid_compressible::$batch(
                    &[argument(a, 0)?],
                    &[argument(a, 1)?],
                    &mut out,
                );
                assert!(result.is_ok());
                out.into_iter().next().unwrap_or(Ok(0.0))
            });
        };
    }
    batch!(
        isentropic_temperature_ratio,
        isentropic_temperature_ratio_batch
    );
    batch!(
        normal_shock_pressure_ratio,
        normal_shock_pressure_ratio_batch
    );
    body.push_str(&entries);
}

// ---- Entries of the functions with reference rows of their own test files ----
//
// Keys are the same as above. `rows` counts the reference rows read, `error_rows` is 0 (these rows
// have no error rows), `x_rows` is 0 (no second route of the row is replayed here) and `worst` is the
// largest error as a multiple of the tolerance of the row (it must be at most 1). The `f32` entries
// use the tolerance 1e-3 when the row tolerance is smaller.

const NOZZLE: &str = include_str!("../tests/data/nozzle_reference.tsv");

#[derive(Clone, Copy, Default)]
struct Tally {
    rows: usize,
    worst: f64,
}

impl Tally {
    fn note(&mut self, ratio: f64) {
        let ratio = if ratio.is_nan() { f64::INFINITY } else { ratio };
        self.worst = self.worst.max(ratio);
    }
    /// Relative error against `want`, as a multiple of `tol`.
    fn rel<T: Float>(&mut self, got: T, want: f64, tol: f64) {
        let err = (got.to_f64() - want).abs();
        self.note(err / (tol_of::<T>(tol) * want.abs().max(1e-300)));
    }
    /// Absolute error against `want`, as a multiple of `tol`.
    fn abs<T: Float>(&mut self, got: T, want: f64, tol: f64) {
        self.note((got.to_f64() - want).abs() / tol_of::<T>(tol));
    }
    fn exact(&mut self, same: bool) {
        self.note(if same { 0.0 } else { f64::INFINITY });
    }
    /// A call that must give a value: an error is an infinite error.
    fn value<T, E>(&mut self, result: Result<T, E>) -> Option<T> {
        if result.is_err() {
            self.note(f64::INFINITY);
        }
        result.ok()
    }
}

fn tol_of<T>(tol: f64) -> f64 {
    if size_of::<T>() == 4 {
        tol.max(1e-3)
    } else {
        tol
    }
}

fn from<T: Float>(x: f64) -> T {
    T::from_f64(x)
}

fn nozzle_rows<const N: usize>(name: &str) -> Vec<[f64; N]> {
    NOZZLE
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut f = l.split('\t');
            (f.next() == Some(name)).then(|| {
                let mut row = [f64::NAN; N];
                for (slot, x) in row.iter_mut().zip(f) {
                    *slot = x.parse().unwrap_or(f64::NAN);
                }
                row
            })
        })
        .collect()
}

fn regime_code(v: ricemath_fluid_compressible::nozzle::NozzleRegime) -> f64 {
    use ricemath_fluid_compressible::nozzle::NozzleRegime as R;
    match v {
        R::Subsonic => 0.0,
        R::ShockInside => 1.0,
        R::Overexpanded => 2.0,
        R::Design => 3.0,
        _ => 4.0,
    }
}

fn is_code(x: f64, code: f64) -> bool {
    (x - code).abs() < 0.5
}

fn nozzle_group<T: Float>() -> Vec<(&'static str, Tally)> {
    let mut all = nozzle_parameters::<T>();
    all.extend(nozzle_regimes::<T>());
    all.extend(nozzle_flows::<T>());
    all
}

fn nozzle_parameters<T: Float>() -> Vec<(&'static str, Tally)> {
    use ricemath_fluid_compressible::nozzle::{
        choked_flow_parameter, critical_pressure_ratio, mass_flow_parameter,
        nozzle_pressure_ratios, thrust_coefficient,
    };
    let mut critical = Tally::default();
    for r in nozzle_rows::<2>("critical") {
        critical.rows += 1;
        if let Some(v) = critical.value(critical_pressure_ratio(from::<T>(r[0]))) {
            critical.rel(v, r[1], 1e-11);
        }
    }
    let mut choked = Tally::default();
    for r in nozzle_rows::<2>("choked_param") {
        choked.rows += 1;
        if let Some(v) = choked.value(choked_flow_parameter(from::<T>(r[0]))) {
            choked.rel(v, r[1], 1e-11);
        }
    }
    let mut param = Tally::default();
    for r in nozzle_rows::<3>("param") {
        param.rows += 1;
        if let Some(v) = param.value(mass_flow_parameter(from::<T>(r[1]), from::<T>(r[0]))) {
            param.rel(v, r[2], 1e-11);
        }
    }
    let mut ratios = Tally::default();
    let mut cf = Tally::default();
    for r in nozzle_rows::<5>("ratios") {
        ratios.rows += 1;
        let tol = if r[1] < 1.01 { 1e-8 } else { 1e-11 };
        if let Some((a, b, c)) =
            ratios.value(nozzle_pressure_ratios(from::<T>(r[1]), from::<T>(r[0])))
        {
            ratios.rel(a, r[2], tol);
            ratios.rel(b, r[3], tol);
            ratios.rel(c, r[4], tol);
        }
    }
    for r in nozzle_rows::<4>("cf") {
        cf.rows += 1;
        let tol = if r[1] < 1.01 { 1e-8 } else { 1e-11 };
        let got = thrust_coefficient(from::<T>(r[1]), from::<T>(r[2]), from::<T>(r[0]));
        if let Some(v) = cf.value(got) {
            cf.rel(v, r[3], tol);
        }
    }
    vec![
        ("critical_pressure_ratio", critical),
        ("choked_flow_parameter", choked),
        ("mass_flow_parameter", param),
        ("nozzle_pressure_ratios", ratios),
        ("thrust_coefficient", cf),
    ]
}

fn nozzle_regimes<T: Float>() -> Vec<(&'static str, Tally)> {
    use ricemath_fluid_compressible::nozzle::{NozzleRegime, nozzle_regime, nozzle_shock_location};
    let mut regime = Tally::default();
    for r in nozzle_rows::<4>("regime") {
        regime.rows += 1;
        let got = nozzle_regime(from::<T>(r[1]), from::<T>(r[2]), from::<T>(r[0]));
        if let Some(v) = regime.value(got) {
            // At the design pressure ratio the row sits on the boundary; a `f32` input rounds it to
            // either side, so `Overexpanded` and `Underexpanded` are accepted for a `Design` row.
            let boundary = is_code(r[3], 3.0) && size_of::<T>() == 4;
            let near = matches!(v, NozzleRegime::Overexpanded | NozzleRegime::Underexpanded);
            regime.exact(is_code(regime_code(v), r[3]) || (boundary && near));
        }
    }
    let mut shock = Tally::default();
    for r in nozzle_rows::<7>("shock") {
        shock.rows += 1;
        let tol = if r[1] < 1.01 { 1e-7 } else { 1e-10 };
        let got = nozzle_shock_location(from::<T>(r[1]), from::<T>(r[2]), from::<T>(r[0]));
        if let Some((ms, a, me, pt)) = shock.value(got) {
            shock.rel(ms, r[3], tol);
            shock.rel(a, r[4], tol);
            shock.rel(me, r[5], tol);
            shock.rel(pt, r[6], tol);
        }
    }
    vec![("nozzle_regime", regime), ("nozzle_shock_location", shock)]
}

fn nozzle_flows<T: Float>() -> Vec<(&'static str, Tally)> {
    use ricemath_fluid_compressible::nozzle::{
        characteristic_velocity, choked_mass_flow, discharge_mass_flow, specific_impulse,
        throat_area_for_mass_flow,
    };
    let mut mdot = Tally::default();
    let mut area = Tally::default();
    for r in nozzle_rows::<6>("choked_mdot") {
        mdot.rows += 1;
        area.rows += 1;
        let f = r.map(from::<T>);
        if let Some(v) = mdot.value(choked_mass_flow(f[0], f[1], f[2], f[3], f[4])) {
            mdot.rel(v, r[5], 1e-11);
        }
        if let Some(v) = area.value(throat_area_for_mass_flow(f[5], f[1], f[2], f[3], f[4])) {
            area.rel(v, r[0], 1e-11);
        }
    }
    let mut discharge = Tally::default();
    for r in nozzle_rows::<9>("discharge") {
        discharge.rows += 1;
        let f = r.map(from::<T>);
        if let Some((m, c)) = discharge.value(discharge_mass_flow(
            f[0], f[1], f[2], f[3], f[4], f[5], f[6],
        )) {
            discharge.rel(m, r[7], 1e-11);
            discharge.exact(c == is_code(r[8], 1.0));
        }
    }
    let mut cstar = Tally::default();
    for r in nozzle_rows::<4>("cstar") {
        cstar.rows += 1;
        let got = characteristic_velocity(from::<T>(r[0]), from::<T>(r[1]), from::<T>(r[2]));
        if let Some(v) = cstar.value(got) {
            cstar.rel(v, r[3], 1e-11);
        }
    }
    let mut isp = Tally::default();
    for r in nozzle_rows::<3>("isp") {
        isp.rows += 1;
        if let Some(v) = isp.value(specific_impulse(from::<T>(r[0]), from::<T>(r[1]))) {
            isp.rel(v, r[2], 1e-11);
        }
    }
    vec![
        ("choked_mass_flow", mdot),
        ("throat_area_for_mass_flow", area),
        ("discharge_mass_flow", discharge),
        ("characteristic_velocity", cstar),
        ("specific_impulse", isp),
    ]
}

fn conical_group<T: Float>() -> Vec<(&'static str, Tally)> {
    use ricemath_fluid_compressible::ShockBranch;
    use ricemath_fluid_compressible::conical::{
        conical_shock_flow_taylor_maccoll, conical_shock_max_cone_angle_taylor_maccoll,
        conical_shock_wave_angle_taylor_maccoll,
    };
    let mut flow = Tally::default();
    let mut wave = Tally::default();
    for &[g, m, beta, angle, mc, pc] in x28_refs::CONE {
        flow.rows += 1;
        wave.rows += 1;
        if let Some(f) = flow.value(conical_shock_flow_taylor_maccoll(
            from::<T>(g),
            from::<T>(m),
            from::<T>(beta),
        )) {
            flow.rel(f.cone_angle, angle, 1e-9);
            flow.rel(f.surface_mach, mc, 1e-9);
            flow.rel(f.surface_pressure_ratio, pc, 1e-9);
        }
        let weak = conical_shock_wave_angle_taylor_maccoll(
            from::<T>(g),
            from::<T>(m),
            from::<T>(angle),
            ShockBranch::Weak,
        );
        let strong = conical_shock_wave_angle_taylor_maccoll(
            from::<T>(g),
            from::<T>(m),
            from::<T>(angle),
            ShockBranch::Strong,
        );
        if let (Some(w), Some(s)) = (wave.value(weak), wave.value(strong)) {
            let best = (w.to_f64() - beta).abs().min((s.to_f64() - beta).abs());
            wave.abs(from::<T>(beta + best), beta, 1e-7);
            wave.exact(w.to_f64() < s.to_f64());
        }
    }
    // One reference row: tests/data/uncertain_reference.tsv, column `value` (50-digit mpmath).
    let mut max = Tally::default();
    max.rows += 1;
    let got = conical_shock_max_cone_angle_taylor_maccoll(from::<T>(1.4), from::<T>(2.0));
    if let Some(v) = max.value(got) {
        max.rel(v, max_cone_angle_reference(), 1e-9);
    }
    vec![
        ("conical_shock_flow_taylor_maccoll", flow),
        ("conical_shock_max_cone_angle_taylor_maccoll", max),
        ("conical_shock_wave_angle_taylor_maccoll", wave),
    ]
}

/// The `value` of the row of `conical_shock_max_cone_angle_taylor_maccoll` (gamma 1.4, Mach 2).
fn max_cone_angle_reference() -> f64 {
    include_str!("../tests/data/uncertain_reference.tsv")
        .lines()
        .find(|l| l.starts_with("conical_shock_max_cone_angle_taylor_maccoll\t"))
        .and_then(|l| l.split('\t').nth(5))
        .and_then(|v| v.parse().ok())
        .unwrap_or(f64::NAN)
}

fn pipe_group<T: Float>() -> Vec<(&'static str, Tally)> {
    use ricemath_fluid_compressible::pipe_flow::{
        adiabatic_mass_flux, isothermal_inlet_pressure, isothermal_mass_flux,
        isothermal_outlet_pressure,
    };
    let mut mass = Tally::default();
    let mut outlet = Tally::default();
    let mut inlet = Tally::default();
    for &[p1, g, t, r, f, l, d, p2] in pipe_refs::ISO {
        for tally in [&mut mass, &mut outlet, &mut inlet] {
            tally.rows += 1;
        }
        let a = |x: f64| from::<T>(x);
        if let Some(flow) = mass.value(isothermal_mass_flux(
            a(p1),
            a(p2),
            a(t),
            a(r),
            a(f),
            a(l),
            a(d),
        )) {
            mass.rel(flow.mass_flux, g, 1e-9);
            mass.exact(!flow.choked);
        }
        if let Some(v) = outlet.value(isothermal_outlet_pressure(
            a(p1),
            a(g),
            a(t),
            a(r),
            a(f),
            a(l),
            a(d),
        )) {
            outlet.rel(v, p2, 1e-9);
        }
        if let Some(v) = inlet.value(isothermal_inlet_pressure(
            a(p2),
            a(g),
            a(t),
            a(r),
            a(f),
            a(l),
            a(d),
        )) {
            inlet.rel(v, p1, 1e-9);
        }
    }
    let mut adi = Tally::default();
    let (r, t1, p1) = (287.05_f64, 300.0_f64, 3.0e5_f64);
    for &[gamma, m1, n, m2, pr, tr] in pipe_refs::ADI {
        adi.rows += 1;
        let (d, f) = (0.05, 0.02);
        let loss = f * (n * d / f) / d;
        let a = |x: f64| from::<T>(x);
        if let Some(flow) = adi.value(adiabatic_mass_flux(
            a(gamma),
            a(p1),
            a(t1),
            a(p1 * pr),
            a(r),
            a(loss),
        )) {
            adi.exact(!flow.choked);
            adi.rel(flow.mach1, m1, 1e-8);
            adi.rel(flow.mach2, m2, 1e-8);
            adi.rel(flow.temperature2, t1 * tr, 1e-9);
            adi.rel(flow.mass_flux, p1 * m1 * (gamma / (r * t1)).sqrt(), 1e-8);
        }
    }
    vec![
        ("adiabatic_mass_flux", adi),
        ("isothermal_inlet_pressure", inlet),
        ("isothermal_mass_flux", mass),
        ("isothermal_outlet_pressure", outlet),
    ]
}

fn wave_group<T: Float>() -> Vec<(&'static str, Tally)> {
    let mut all = reflection_group::<T>();
    all.extend(vibrational_group::<T>());
    all
}

fn reflection_group<T: Float>() -> Vec<(&'static str, Tally)> {
    use ricemath_fluid_compressible::ShockBranch;
    use ricemath_fluid_compressible::reflection::{
        end_wall_reflected_shock_pressure_ratio, oblique_shock_regular_reflection,
    };
    use ricemath_fluid_compressible::shock_polar::{shock_polar_pressure, shock_polar_velocity};
    let a = |x: f64| from::<T>(x);
    let mut end_wall = Tally::default();
    let mut regular = Tally::default();
    let mut polar_p = Tally::default();
    let mut polar_v = Tally::default();
    for &[g, ms, p52] in x28_refs::END_WALL {
        end_wall.rows += 1;
        if let Some(v) = end_wall.value(end_wall_reflected_shock_pressure_ratio(a(g), a(ms))) {
            end_wall.rel(v, p52, 1e-12);
        }
    }
    for &[g, m, beta, theta, m2, beta2, m3, p31] in x28_refs::REFL {
        regular.rows += 1;
        let got = oblique_shock_regular_reflection(a(g), a(m), a(beta), ShockBranch::Weak);
        if let Some(r) = regular.value(got) {
            regular.rel(r.deflection, theta, 1e-12);
            regular.rel(r.intermediate_mach, m2, 1e-12);
            regular.rel(r.reflected_wave_angle, beta2, 1e-11);
            regular.rel(r.wall_angle, beta2 - theta, 1e-11);
            regular.rel(r.downstream_mach, m3, 1e-11);
            regular.rel(r.pressure_ratio, p31, 1e-11);
        }
    }
    for &[g, m, beta, theta, density, p, _] in x28_refs::POLAR {
        polar_p.rows += 1;
        polar_v.rows += 1;
        if let Some((t, pr)) = polar_p.value(shock_polar_pressure(a(g), a(m), a(beta))) {
            polar_p.rel(t, theta, 1e-12);
            polar_p.rel(pr, p, 1e-12);
        }
        if let Some((u, v)) = polar_v.value(shock_polar_velocity(a(g), a(m), a(beta))) {
            let (s, c) = beta.sin_cos();
            polar_v.abs(from::<T>(v.to_f64() / u.to_f64()), theta.tan(), 1e-12);
            polar_v.rel(u, c * c + s * s / density, 1e-12);
        }
    }
    vec![
        ("end_wall_reflected_shock_pressure_ratio", end_wall),
        ("oblique_shock_regular_reflection", regular),
        ("shock_polar_pressure", polar_p),
        ("shock_polar_velocity", polar_v),
    ]
}

fn vibrational_group<T: Float>() -> Vec<(&'static str, Tally)> {
    use ricemath_fluid_compressible::vibrational::{
        vibrational_gamma, vibrational_isentropic_mach, vibrational_isentropic_pressure_ratio,
        vibrational_normal_shock,
    };
    let a = |x: f64| from::<T>(x);
    let mut gamma = Tally::default();
    let mut mach = Tally::default();
    let mut ratio = Tally::default();
    let mut shock = Tally::default();
    for &[g, tv, t0, t, gt, m, p] in x28_refs::VIB {
        gamma.rows += 1;
        mach.rows += 1;
        ratio.rows += 1;
        if let Some(v) = gamma.value(vibrational_gamma(a(g), a(tv), a(t))) {
            gamma.rel(v, gt, 1e-12);
        }
        if let Some(v) = mach.value(vibrational_isentropic_mach(a(g), a(tv), a(t0), a(t))) {
            mach.rel(v, m, 1e-12);
        }
        if let Some(v) = ratio.value(vibrational_isentropic_pressure_ratio(
            a(g),
            a(tv),
            a(t0),
            a(t),
        )) {
            ratio.rel(v, p, 1e-12);
        }
    }
    for &[g, tv, m1, t1, p, r, t] in x28_refs::VIB_SHOCK {
        shock.rows += 1;
        if let Some(s) = shock.value(vibrational_normal_shock(a(g), a(tv), a(m1), a(t1))) {
            shock.rel(s.pressure_ratio, p, 1e-11);
            shock.rel(s.density_ratio, r, 1e-11);
            shock.rel(s.temperature_ratio, t, 1e-11);
        }
    }
    vec![
        ("vibrational_gamma", gamma),
        ("vibrational_isentropic_mach", mach),
        ("vibrational_isentropic_pressure_ratio", ratio),
        ("vibrational_normal_shock", shock),
    ]
}

/// Appends the entries of both types, `f64` before `f32`, and returns the names that are outside
/// the tolerance (an open fault: the tolerance is not made larger).
fn append_reference_groups(body: &mut String) -> Vec<String> {
    let mut faults = Vec::new();
    let groups = [
        (nozzle_group::<f64>(), nozzle_group::<f32>()),
        (conical_group::<f64>(), conical_group::<f32>()),
        (pipe_group::<f64>(), pipe_group::<f32>()),
        (wave_group::<f64>(), wave_group::<f32>()),
    ];
    for (wide, narrow) in groups {
        for ((name, a), (_, b)) in wide.into_iter().zip(narrow) {
            for (ty, t) in [("f64", a), ("f32", b)] {
                let report = common::Report {
                    rows: t.rows,
                    worst: t.worst,
                    ..common::Report::default()
                };
                if t.rows == 0 || t.worst > 1.0 {
                    faults.push(format!(
                        "{name} {ty}: rows {} worst {:.3e}",
                        t.rows, t.worst
                    ));
                } else {
                    push_entry(body, name, ty, &report);
                }
            }
        }
    }
    faults
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| {
        let _ = writeln!(
            std::io::stderr().lock(),
            "usage: validation_report <output.json>"
        );
        std::process::exit(2);
    });
    let mut body = String::new();

    append_batch(&mut body);

    // Module order of src/lib.rs, then the order of the functions in each module.
    two!(body, fanno_temperature_ratio);
    two!(body, fanno_pressure_ratio);
    two!(body, fanno_density_ratio);
    two!(body, fanno_velocity_ratio);
    two!(body, fanno_total_pressure_ratio);
    two!(body, fanno_friction_parameter);
    regime!(body, fanno_mach_from_friction_parameter);
    regime!(body, fanno_mach_from_total_pressure_ratio);
    two!(body, fanno_mach_from_temperature_ratio);
    two!(body, fanno_mach_from_pressure_ratio);

    two!(body, isentropic_temperature_ratio);
    two!(body, isentropic_pressure_ratio);
    two!(body, isentropic_density_ratio);
    two!(body, isentropic_area_ratio);
    two!(body, isentropic_mach_from_temperature_ratio);
    two!(body, isentropic_mach_from_pressure_ratio);
    two!(body, isentropic_mach_from_density_ratio);
    regime!(body, isentropic_mach_from_area_ratio);

    two!(body, normal_shock_mach);
    two!(body, normal_shock_pressure_ratio);
    two!(body, normal_shock_density_ratio);
    two!(body, normal_shock_temperature_ratio);
    two!(body, normal_shock_total_pressure_ratio);
    two!(body, normal_shock_pitot_ratio);
    two!(body, normal_shock_mach_from_pressure_ratio);
    two!(body, normal_shock_mach_from_density_ratio);
    two!(body, normal_shock_mach_from_temperature_ratio);
    two!(body, normal_shock_mach_from_downstream_mach);
    two!(body, normal_shock_mach_from_total_pressure_ratio);

    three!(body, oblique_shock_deflection);
    three!(body, oblique_shock_downstream_mach);
    two!(body, oblique_shock_max_deflection);
    two!(body, oblique_shock_max_deflection_wave_angle);
    two!(body, oblique_shock_sonic_wave_angle);
    two!(body, oblique_shock_sonic_deflection);
    wave!(body, oblique_shock_wave_angle);

    two!(body, prandtl_meyer_angle);
    one!(body, prandtl_meyer_max_angle);
    two!(body, prandtl_meyer_mach);
    three!(body, expansion_fan_mach);
    one!(body, mach_angle);

    two!(body, rayleigh_pressure_ratio);
    two!(body, rayleigh_temperature_ratio);
    two!(body, rayleigh_density_ratio);
    two!(body, rayleigh_velocity_ratio);
    two!(body, rayleigh_total_temperature_ratio);
    two!(body, rayleigh_total_pressure_ratio);
    regime!(body, rayleigh_mach_from_total_temperature_ratio);
    regime!(body, rayleigh_mach_from_total_pressure_ratio);
    two!(body, rayleigh_mach_from_pressure_ratio);

    let faults = append_reference_groups(&mut body);
    if !faults.is_empty() {
        return Err(format!("outside the tolerance: {faults:?}").into());
    }

    assert!(body.ends_with(",\n"), "report body");
    body.truncate(body.len() - 2);
    body.push('\n');
    let mut text = String::from("[\n");
    text.push_str(&body);
    text.push_str("]\n");
    let entries = text.lines().filter(|line| line.starts_with('{')).count();
    assert_eq!(
        entries, 158,
        "one entry for each of 52 + 27 computing functions and f64, f32"
    );
    std::fs::write(&path, text)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::argument;
    use ricemath_fluid_compressible::Error;

    #[test]
    fn replay_arguments_preserve_bits_and_reject_missing_values() {
        let inputs = [-0.0_f64, 1.5];
        assert_eq!(
            argument(&inputs, 0).unwrap().to_bits(),
            (-0.0_f64).to_bits()
        );
        assert_eq!(argument(&inputs, 1).unwrap().to_bits(), 1.5_f64.to_bits());
        for index in [2, usize::MAX] {
            assert!(matches!(
                argument(&inputs, index),
                Err(Error::InvalidInput { name: "args", .. })
            ));
        }
        assert!(argument::<f32>(&[], 0).is_err());
    }
}

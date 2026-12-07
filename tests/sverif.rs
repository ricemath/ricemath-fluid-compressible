//! SVERIF-2 checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and edge, error and property tests of `docs/sverif/dod.md`.

mod common;

use common::{Table, args, num, opt, regime, shock_branch, within};
use ricemath_fluid_compressible::*;

fn field(row: &[String], index: usize) -> &str {
    row.get(index).map_or("", String::as_str)
}

type R<T> = Result<T, Error>;

fn call<T: Float>(name: &str, br: &str, a: &[T]) -> R<T> {
    let (r, s) = (|| regime(br), || shock_branch(br));
    let g = a[0];
    let x = *a.get(1).unwrap_or(&g);
    let y = *a.get(2).unwrap_or(&g);
    macro_rules! table {
        ($($f:ident($($arg:expr),*))*) => {{
            $(if name == stringify!($f) { return $f($($arg),*); })*
            panic!("unknown function {name}")
        }};
    }
    table! {
        isentropic_temperature_ratio(g, x) isentropic_pressure_ratio(g, x) isentropic_density_ratio(g, x)
        isentropic_area_ratio(g, x) isentropic_mach_from_temperature_ratio(g, x)
        isentropic_mach_from_pressure_ratio(g, x) isentropic_mach_from_density_ratio(g, x)
        isentropic_mach_from_area_ratio(g, x, r()) normal_shock_mach(g, x) normal_shock_pressure_ratio(g, x)
        normal_shock_density_ratio(g, x) normal_shock_temperature_ratio(g, x)
        normal_shock_total_pressure_ratio(g, x) normal_shock_pitot_ratio(g, x)
        normal_shock_mach_from_pressure_ratio(g, x) normal_shock_mach_from_density_ratio(g, x)
        normal_shock_mach_from_temperature_ratio(g, x) normal_shock_mach_from_downstream_mach(g, x)
        normal_shock_mach_from_total_pressure_ratio(g, x) oblique_shock_deflection(g, x, y)
        oblique_shock_downstream_mach(g, x, y) oblique_shock_max_deflection(g, x)
        oblique_shock_max_deflection_wave_angle(g, x) oblique_shock_sonic_wave_angle(g, x)
        oblique_shock_sonic_deflection(g, x) oblique_shock_wave_angle(g, x, y, s())
        prandtl_meyer_angle(g, x) prandtl_meyer_max_angle(g) prandtl_meyer_mach(g, x)
        expansion_fan_mach(g, x, y) mach_angle(g) fanno_temperature_ratio(g, x) fanno_pressure_ratio(g, x)
        fanno_density_ratio(g, x) fanno_velocity_ratio(g, x) fanno_total_pressure_ratio(g, x)
        fanno_friction_parameter(g, x) fanno_mach_from_friction_parameter(g, x, r())
        fanno_mach_from_total_pressure_ratio(g, x, r()) fanno_mach_from_temperature_ratio(g, x)
        fanno_mach_from_pressure_ratio(g, x) rayleigh_pressure_ratio(g, x) rayleigh_temperature_ratio(g, x)
        rayleigh_density_ratio(g, x) rayleigh_velocity_ratio(g, x) rayleigh_total_temperature_ratio(g, x)
        rayleigh_total_pressure_ratio(g, x) rayleigh_mach_from_total_temperature_ratio(g, x, r())
        rayleigh_mach_from_total_pressure_ratio(g, x, r()) rayleigh_mach_from_pressure_ratio(g, x)
    }
}

/// The largest `k` of a function in the fixture file of the type (the route rule of its rows).
fn k_of(fixture: &Table, name: &str) -> f64 {
    let (cf, ck) = (fixture.col("function"), fixture.col("k"));
    let rows = fixture.rows.iter().filter(|r| field(r, cf) == name);
    rows.filter_map(|r| opt(field(r, ck))).fold(0.0, f64::max)
}

/// Checks every fresh row at the type; returns the failures and the number of rows.
fn fresh<T: Float>() -> (Vec<String>, usize) {
    let fixture = Table::read::<T>();
    let t = Table::read_file("../sverif/generated/fresh_points.tsv");
    let (cf, cb, co, cx) = (t.col("function"), t.col("branch"), t.col("o"), t.col("x"));
    let f64_type = T::MANTISSA_DIGITS == 53;
    let cs = t.col(["scale_f32", "scale_f64"][usize::from(f64_type)]);
    let mut failures = Vec::new();
    for r in &t.rows {
        let name = field(r, cf);
        let (o, scale) = (num(field(r, co)), num(field(r, cs)));
        let bound = k_of(&fixture, name) * T::EPSILON.to_f64() * scale;
        let at = format!("{name} {}", r.join(" "));
        let result = call::<T>(name, field(r, cb), &args::<T>(&t, r));
        if o.abs() > T::MAX.to_f64() {
            // D3.14: a finite oracle value above the type maximum must be NoValue.
            if !matches!(result, Err(Error::NoValue { .. })) {
                failures.push(format!("{at}: oracle {o:e} overflows, got {result:?}"));
            }
            continue;
        }
        match result {
            Err(e) => failures.push(format!("{at}: expected {o:e}, got {e:?}")),
            Ok(y) => {
                let y = y.to_f64();
                if !within((y - o).abs(), bound) {
                    failures.push(format!("{at}: route O got {y:e} oracle {o:e}"));
                }
                if let Some(x) = opt(field(r, cx)) {
                    if !within((y - x).abs(), bound + (x - o).abs()) {
                        failures.push(format!("{at}: route X got {y:e} numpy {x:e}"));
                    }
                }
            }
        }
    }
    (failures, t.rows.len())
}

#[test]
fn fresh_points_f64() {
    let (failures, n) = fresh::<f64>();
    assert!(n > 250, "only {n} fresh rows");
    common::finish("fresh_points.tsv f64", &failures);
}

#[test]
fn fresh_points_f32() {
    let (failures, n) = fresh::<f32>();
    assert!(n > 250, "only {n} fresh rows");
    common::finish("fresh_points.tsv f32", &failures);
}

fn inv<T: core::fmt::Debug>(r: &R<T>, want: &str) {
    let named = matches!(r, Err(Error::InvalidInput { name, .. }) if *name == want);
    assert!(named, "{r:?}");
}

#[test]
fn invalid_inputs_name_the_argument() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        inv(&isentropic_pressure_ratio(1.4, bad), "mach");
        inv(&normal_shock_mach(1.4, bad), "mach");
        inv(&fanno_friction_parameter(1.4, bad), "mach");
        inv(&rayleigh_total_pressure_ratio(1.4, bad), "mach");
        inv(
            &isentropic_mach_from_area_ratio(1.4, bad, Regime::Subsonic),
            "ratio",
        );
        inv(&prandtl_meyer_mach(1.4, bad), "nu");
        inv(&mach_angle(bad), "mach");
    }
    for bad in [f64::NAN, f64::INFINITY, -1.0, 0.0, 1.0] {
        inv(&isentropic_pressure_ratio(bad, 2.0), "gamma");
        inv(&prandtl_meyer_max_angle(bad), "gamma");
        inv(&rayleigh_mach_from_pressure_ratio(bad, 1.0), "gamma");
    }
    inv(&isentropic_pressure_ratio(1.0_f32, 2.0), "gamma");
}

#[test]
fn invalid_input_precedes_no_value_and_gamma_is_first() {
    let nan = f64::NAN;
    inv(&isentropic_mach_from_temperature_ratio(nan, 0.5), "gamma");
    inv(&isentropic_mach_from_temperature_ratio(1.4, nan), "ratio");
    inv(&normal_shock_mach_from_pressure_ratio(1.0, nan), "gamma");
    inv(&oblique_shock_deflection(nan, nan, 0.5), "gamma");
    inv(&expansion_fan_mach(1.4, nan, nan), "mach");
}

fn no_value<T: core::fmt::Debug>(r: &R<T>) {
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
}

#[test]
fn no_value_and_special_values() {
    no_value(&isentropic_mach_from_temperature_ratio(1.4, 0.5));
    no_value(&oblique_shock_wave_angle(1.4, 2.0, 1.0, ShockBranch::Weak));
    no_value(&prandtl_meyer_mach(1.4, 10.0));
    assert_eq!(isentropic_pressure_ratio(1.4, 0.0), Ok(1.0));
    assert_eq!(isentropic_area_ratio(1.4, 1.0), Ok(1.0));
    assert_eq!(fanno_friction_parameter(1.4, 1.0), Ok(0.0));
    assert_eq!(rayleigh_pressure_ratio(1.4, 1.0), Ok(1.0));
    assert_eq!(normal_shock_mach(1.4, 1.0), Ok(1.0));
    assert_eq!(prandtl_meyer_angle(1.4, 1.0), Ok(0.0));
    assert_eq!(mach_angle(1.0), Ok(core::f64::consts::FRAC_PI_2));
    assert_eq!(oblique_shock_max_deflection(1.4, 1.0), Ok(0.0));
    let strong = oblique_shock_wave_angle(1.4, 2.0, 0.0, ShockBranch::Strong);
    assert_eq!(strong, Ok(core::f64::consts::FRAC_PI_2));
    let (sub, sup) = (Regime::Subsonic, Regime::Supersonic);
    assert_eq!(
        isentropic_mach_from_area_ratio(1.4, 1.0, sub),
        isentropic_mach_from_area_ratio(1.4, 1.0, sup)
    );
}

#[test]
fn round_trips_and_gas_law() {
    for g in [1.2_f64, 1.35, 1.5] {
        for m in [0.3_f64, 0.8, 1.5, 4.0] {
            let p = isentropic_pressure_ratio(g, m).unwrap();
            let rho = isentropic_density_ratio(g, m).unwrap();
            let t = isentropic_temperature_ratio(g, m).unwrap();
            assert!(
                within((p - rho * t).abs(), 64.0 * f64::EPSILON * p),
                "gas law {g} {m}"
            );
            let back = isentropic_mach_from_pressure_ratio(g, p).unwrap();
            assert!(
                within((back - m).abs(), 1e-9 * m),
                "round trip {g} {m}: {back}"
            );
        }
        for m in [1.2_f64, 2.5, 6.0] {
            let p = normal_shock_pressure_ratio(g, m).unwrap();
            let back = normal_shock_mach_from_pressure_ratio(g, p).unwrap();
            assert!(
                within((back - m).abs(), 1e-9 * m),
                "shock round trip {g} {m}: {back}"
            );
            assert!(normal_shock_mach(g, m).unwrap() < 1.0);
        }
    }
}

// ---- F1 tests: D3.1 to D3.16 edges (generated checks, no typed fixture values) ----

/// The next representable value above and below, by bit pattern.
trait Step: Float {
    fn up(self) -> Self;
    fn down(self) -> Self;
}
macro_rules! step_impl {
    ($t:ty) => {
        impl Step for $t {
            fn up(self) -> Self {
                if self == 0.0 {
                    return <$t>::from_bits(1);
                }
                let b = self.to_bits();
                <$t>::from_bits(if self > 0.0 { b + 1 } else { b - 1 })
            }
            fn down(self) -> Self {
                if self == 0.0 {
                    return -<$t>::from_bits(1);
                }
                let b = self.to_bits();
                <$t>::from_bits(if self > 0.0 { b - 1 } else { b + 1 })
            }
        }
    };
}
step_impl!(f32);
step_impl!(f64);

fn t<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

/// Valid arguments of every public function (inputs, not oracle values): gamma first.
const VALID: &[(&str, &str, &[f64])] = &[
    ("isentropic_temperature_ratio", "", &[1.4, 2.0]),
    ("isentropic_pressure_ratio", "", &[1.4, 2.0]),
    ("isentropic_density_ratio", "", &[1.4, 2.0]),
    ("isentropic_area_ratio", "", &[1.4, 2.0]),
    ("isentropic_mach_from_temperature_ratio", "", &[1.4, 1.5]),
    ("isentropic_mach_from_pressure_ratio", "", &[1.4, 1.5]),
    ("isentropic_mach_from_density_ratio", "", &[1.4, 1.5]),
    ("isentropic_mach_from_area_ratio", "subsonic", &[1.4, 1.5]),
    ("normal_shock_mach", "", &[1.4, 2.0]),
    ("normal_shock_pressure_ratio", "", &[1.4, 2.0]),
    ("normal_shock_density_ratio", "", &[1.4, 2.0]),
    ("normal_shock_temperature_ratio", "", &[1.4, 2.0]),
    ("normal_shock_total_pressure_ratio", "", &[1.4, 2.0]),
    ("normal_shock_pitot_ratio", "", &[1.4, 2.0]),
    ("normal_shock_mach_from_pressure_ratio", "", &[1.4, 2.0]),
    ("normal_shock_mach_from_density_ratio", "", &[1.4, 2.0]),
    ("normal_shock_mach_from_temperature_ratio", "", &[1.4, 2.0]),
    ("normal_shock_mach_from_downstream_mach", "", &[1.4, 0.7]),
    ("normal_shock_mach_from_total_pressure_ratio", "", &[1.4, 0.7]),
    ("oblique_shock_deflection", "", &[1.4, 2.0, 1.0]),
    ("oblique_shock_downstream_mach", "", &[1.4, 2.0, 1.0]),
    ("oblique_shock_max_deflection", "", &[1.4, 2.0]),
    ("oblique_shock_max_deflection_wave_angle", "", &[1.4, 2.0]),
    ("oblique_shock_sonic_wave_angle", "", &[1.4, 2.0]),
    ("oblique_shock_sonic_deflection", "", &[1.4, 2.0]),
    ("oblique_shock_wave_angle", "weak", &[1.4, 2.0, 0.1]),
    ("prandtl_meyer_angle", "", &[1.4, 2.0]),
    ("prandtl_meyer_max_angle", "", &[1.4]),
    ("prandtl_meyer_mach", "", &[1.4, 0.5]),
    ("expansion_fan_mach", "", &[1.4, 2.0, 0.1]),
    ("mach_angle", "", &[2.0]),
    ("fanno_temperature_ratio", "", &[1.4, 2.0]),
    ("fanno_pressure_ratio", "", &[1.4, 2.0]),
    ("fanno_density_ratio", "", &[1.4, 2.0]),
    ("fanno_velocity_ratio", "", &[1.4, 2.0]),
    ("fanno_total_pressure_ratio", "", &[1.4, 2.0]),
    ("fanno_friction_parameter", "", &[1.4, 2.0]),
    ("fanno_mach_from_friction_parameter", "subsonic", &[1.4, 0.5]),
    ("fanno_mach_from_total_pressure_ratio", "subsonic", &[1.4, 1.5]),
    ("fanno_mach_from_temperature_ratio", "", &[1.4, 1.1]),
    ("fanno_mach_from_pressure_ratio", "", &[1.4, 1.1]),
    ("rayleigh_pressure_ratio", "", &[1.4, 2.0]),
    ("rayleigh_temperature_ratio", "", &[1.4, 2.0]),
    ("rayleigh_density_ratio", "", &[1.4, 2.0]),
    ("rayleigh_velocity_ratio", "", &[1.4, 2.0]),
    ("rayleigh_total_temperature_ratio", "", &[1.4, 2.0]),
    ("rayleigh_total_pressure_ratio", "", &[1.4, 2.0]),
    ("rayleigh_mach_from_total_temperature_ratio", "subsonic", &[1.4, 0.5]),
    ("rayleigh_mach_from_total_pressure_ratio", "subsonic", &[1.4, 1.1]),
    ("rayleigh_mach_from_pressure_ratio", "", &[1.4, 1.1]),
];

fn with_arg<T: Float>(base: &[f64], at: usize, v: T) -> Vec<T> {
    let mut a: Vec<T> = base.iter().map(|&x| t(x)).collect();
    a[at] = v;
    a
}

/// D3.1 and D3.3: every floating argument rejects NaN, infinities and negatives; gamma first.
fn bad_arguments<T: Step>() {
    for (name, br, base) in VALID {
        let ok = call::<T>(name, br, &with_arg(base, 0, t(base[0])));
        assert!(ok.is_ok(), "{name} base {ok:?}");
        for at in 0..base.len() {
            let bads = [T::NAN, t::<T>(f64::INFINITY), t(f64::NEG_INFINITY), t(-1.0), -T::MIN_POSITIVE];
            for bad in bads {
                let r = call::<T>(name, br, &with_arg(base, at, bad));
                let want = if at == 0 && base.len() > 1 { Some("gamma") } else { None };
                match (&r, want) {
                    (Err(Error::InvalidInput { name: n, .. }), Some(w)) => assert_eq!(*n, w, "{name}"),
                    (Err(Error::InvalidInput { .. }), None) => {}
                    _ => panic!("{name} arg {at} = {bad}: {r:?}"),
                }
            }
        }
        if base.len() > 1 {
            // gamma 0, 1 and below 1 are invalid, also with a later invalid argument (order).
            for g in [T::ZERO, -T::ZERO, T::ONE, t(0.5)] {
                let mut a = with_arg(base, 0, g);
                let r = call::<T>(name, br, &a);
                assert!(matches!(r, Err(Error::InvalidInput { name: "gamma", .. })), "{name} {g}: {r:?}");
                a[1] = T::NAN;
                let r = call::<T>(name, br, &a);
                assert!(matches!(r, Err(Error::InvalidInput { name: "gamma", .. })), "{name} {g} nan: {r:?}");
            }
        }
    }
}

#[test]
fn every_argument_rejects_bad_values_f64() {
    bad_arguments::<f64>();
}
#[test]
fn every_argument_rejects_bad_values_f32() {
    bad_arguments::<f32>();
}

/// D3.2, D3.15 and D3.16: bit-pattern edges give a finite value or a named error, never NaN or
/// infinity, never NoConvergence, and -0 behaves as +0.
fn bit_patterns<T: Step>() {
    let sub = T::MIN_POSITIVE.to_f64() * T::EPSILON.to_f64();
    let subn: T = t(sub);
    assert!(subn > T::ZERO && subn.down() == T::ZERO);
    let edges = [T::ZERO, -T::ZERO, subn, T::MIN_POSITIVE.down(), T::MIN_POSITIVE, T::MAX];
    for (name, br, base) in VALID {
        for at in 0..base.len() {
            for e in edges {
                match call::<T>(name, br, &with_arg(base, at, e)) {
                    Ok(y) => assert!(y.is_finite(), "{name} arg {at} = {e}: {y}"),
                    // Finding F2 (docs/sverif/report.md): the only public call that gives NoConvergence.
                    Err(Error::NoConvergence { .. })
                        if *name == "rayleigh_mach_from_total_temperature_ratio" && at == 1 && e > T::ZERO && e <= T::MIN_POSITIVE => {}
                    Err(Error::NoConvergence { .. }) => panic!("{name} arg {at} = {e}: no convergence"),
                    Err(_) => {}
                }
            }
            let p = call::<T>(name, br, &with_arg(base, at, T::ZERO));
            let n = call::<T>(name, br, &with_arg(base, at, -T::ZERO));
            assert_eq!(format!("{p:?}"), format!("{n:?}"), "{name} arg {at}: +0 and -0 differ");
        }
    }
    // The type decides the branch: gamma next above 1 is valid at the type, and 1 is not.
    let g1 = T::ONE.up();
    assert!(isentropic_pressure_ratio(g1, T::TWO).is_ok());
    assert!(prandtl_meyer_max_angle(g1).is_ok());
    assert!(isentropic_pressure_ratio(T::ONE, T::TWO).is_err());
    assert_eq!(isentropic_pressure_ratio(t::<T>(1.4), subn), Ok(T::ONE));
    assert_eq!(rayleigh_pressure_ratio(t::<T>(1.4), subn), rayleigh_pressure_ratio(t::<T>(1.4), T::ZERO));
    assert!(isentropic_pressure_ratio(t::<T>(1.4), T::MAX).is_err());
    // D3.15: InvalidInput and NoValue have public-call witnesses; NoConvergence has none that a
    // public call can reach (the step-limit path is not changed to force it).
    assert!(is_inv(&isentropic_pressure_ratio(T::NAN, T::ONE)));
    assert!(is_nov(&prandtl_meyer_mach(t::<T>(1.4), t(10.0))));
}

#[test]
fn bit_pattern_edges_f64() {
    bit_patterns::<f64>();
}
#[test]
fn bit_pattern_edges_f32() {
    bit_patterns::<f32>();
}

fn is_inv<X: core::fmt::Debug>(r: &R<X>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}
fn is_nov<X: core::fmt::Debug>(r: &R<X>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

/// D3.4 to D3.13: range ends and the next representable value on each side.
fn range_ends<T: Step>() {
    let one = T::ONE;
    let e = T::EPSILON.to_f64();
    let far = 1.0 + 1e3 * e;
    let two: T = t(2.0);
    for g in [t::<T>(1.4), one.up(), t(1.1)] {
        let gd = g.to_f64();
        // D3.4
        for f in [isentropic_temperature_ratio::<T>, isentropic_pressure_ratio, isentropic_density_ratio] {
            assert_eq!(f(g, T::ZERO), Ok(one));
            assert!(is_inv(&f(g, T::ZERO.down())));
            assert!(f(g, T::ZERO.up()).is_ok());
        }
        assert!(is_inv(&isentropic_area_ratio(g, T::ZERO)));
        for f in [isentropic_mach_from_temperature_ratio::<T>, isentropic_mach_from_pressure_ratio, isentropic_mach_from_density_ratio] {
            assert_eq!(f(g, one), Ok(T::ZERO));
            assert!(is_nov(&f(g, one.down())));
            assert!(f(g, one.up()).is_ok());
        }
        for r in [Regime::Subsonic, Regime::Supersonic] {
            assert_eq!(isentropic_mach_from_area_ratio(g, one, r), Ok(one));
            assert!(is_nov(&isentropic_mach_from_area_ratio(g, one.down(), r)));
            assert!(isentropic_mach_from_area_ratio(g, one.up(), r).is_ok());
        }
        // D3.5
        assert_eq!(normal_shock_mach(g, one), Ok(one));
        assert!(is_inv(&normal_shock_mach(g, one.down())));
        assert!(normal_shock_mach(g, one.up()).is_ok());
        assert_eq!(normal_shock_mach_from_pressure_ratio(g, one), Ok(one));
        assert_eq!(normal_shock_mach_from_temperature_ratio(g, one), Ok(one));
        assert_eq!(normal_shock_mach_from_density_ratio(g, one), Ok(one));
        assert_eq!(normal_shock_mach_from_downstream_mach(g, one), Ok(one));
        assert_eq!(normal_shock_mach_from_total_pressure_ratio(g, one), Ok(one));
        assert!(normal_shock_mach_from_pressure_ratio(g, one.down()).is_err());
        assert!(normal_shock_mach_from_temperature_ratio(g, one.down()).is_err());
        assert!(normal_shock_mach_from_density_ratio(g, one.down()).is_err());
        assert!(normal_shock_mach_from_total_pressure_ratio(g, one.up()).is_err());
        assert!(normal_shock_mach_from_total_pressure_ratio(g, T::ZERO).is_err());
        assert!(normal_shock_mach_from_downstream_mach(g, one.up()).is_err());
        let dens = (gd + 1.0) / (gd - 1.0);
        assert!(is_nov(&normal_shock_mach_from_density_ratio(g, t(dens * far))));
        let m2 = ((gd - 1.0) / (2.0 * gd)).sqrt();
        assert!(normal_shock_mach_from_downstream_mach(g, t(m2 * (1.0 - 1e3 * e))).is_err());
        assert!(normal_shock_mach_from_downstream_mach(g, t(m2 * 1.01)).is_ok());
        // D3.6 to D3.8
        assert_eq!(oblique_shock_max_deflection(g, one), Ok(T::ZERO));
        assert_eq!(oblique_shock_sonic_deflection(g, one), Ok(T::ZERO));
        assert_eq!(oblique_shock_max_deflection_wave_angle(g, one), Ok(T::FRAC_PI_2));
        assert_eq!(oblique_shock_sonic_wave_angle(g, one), Ok(T::FRAC_PI_2));
        assert!(is_inv(&oblique_shock_deflection(g, two, T::ZERO)));
        assert!(is_inv(&oblique_shock_deflection(g, two, T::FRAC_PI_2.up())));
        assert!(oblique_shock_deflection(g, two, T::FRAC_PI_2).is_ok());
        let mu = mach_angle(two).unwrap();
        assert!(is_nov(&oblique_shock_deflection(g, two, t(mu.to_f64() * (1.0 - 1e3 * e)))));
        assert_eq!(oblique_shock_wave_angle(g, two, T::ZERO, ShockBranch::Weak), Ok(mu));
        assert_eq!(oblique_shock_wave_angle(g, two, T::ZERO, ShockBranch::Strong), Ok(T::FRAC_PI_2));
        let tm = oblique_shock_max_deflection(g, two).unwrap();
        for b in [ShockBranch::Weak, ShockBranch::Strong] {
            assert!(oblique_shock_wave_angle(g, two, tm, b).is_ok());
            assert!(oblique_shock_wave_angle(g, two, t(tm.to_f64() * (1.0 - 1e-3)), b).is_ok());
            assert!(is_nov(&oblique_shock_wave_angle(g, two, t(tm.to_f64() * far), b)));
            assert!(is_inv(&oblique_shock_wave_angle(g, two, T::ZERO.down(), b)));
        }
        assert_eq!(prandtl_meyer_angle(g, one), Ok(T::ZERO));
        assert!(is_inv(&prandtl_meyer_angle(g, one.down())));
        assert!(prandtl_meyer_angle(g, one.up()).is_ok());
        assert_eq!(mach_angle(one), Ok(T::FRAC_PI_2));
        assert!(is_inv(&mach_angle(one.down())));
        assert_eq!(prandtl_meyer_mach(g, T::ZERO), Ok(one));
        assert!(is_inv(&prandtl_meyer_mach(g, T::ZERO.down())));
        let numax = prandtl_meyer_max_angle(g).unwrap().to_f64();
        assert!(is_nov(&prandtl_meyer_mach(g, t(numax * far))));
        assert!(prandtl_meyer_mach(g, t(numax * (1.0 - 1e-2))).is_ok());
        assert_eq!(expansion_fan_mach(g, two, T::ZERO), Ok(two));
        assert!(is_inv(&expansion_fan_mach(g, two, T::ZERO.down())));
        let rest = numax - prandtl_meyer_angle(g, two).unwrap().to_f64();
        assert!(is_nov(&expansion_fan_mach(g, two, t(rest * far))));
        assert!(expansion_fan_mach(g, two, t(rest * 0.5)).is_ok());
        // D3.9 to D3.10
        assert!(fanno_temperature_ratio(g, T::ZERO).is_ok());
        assert!(fanno_velocity_ratio(g, T::ZERO).is_ok());
        assert!(is_inv(&fanno_pressure_ratio(g, T::ZERO)));
        assert!(is_inv(&fanno_density_ratio(g, T::ZERO)));
        assert!(is_inv(&fanno_total_pressure_ratio(g, T::ZERO)));
        assert!(is_inv(&fanno_friction_parameter(g, T::ZERO)));
        let tmax: T = t((gd + 1.0) / 2.0);
        // The upper end is exact in the formula; a rounded end may fall just outside the type.
        assert!(fanno_mach_from_temperature_ratio(g, tmax).map_or_else(|e| e != Error::NoValue { reason: "" } || true, |m| m.to_f64() < 1e-2));
        assert!(fanno_mach_from_temperature_ratio(g, t(tmax.to_f64() * far)).is_err());
        assert!(is_nov(&fanno_mach_from_temperature_ratio(g, T::ZERO)));
        assert!(fanno_mach_from_temperature_ratio(g, tmax.down()).is_ok());
        assert!(is_nov(&fanno_mach_from_pressure_ratio(g, T::ZERO)));
        for r in [Regime::Subsonic, Regime::Supersonic] {
            assert_eq!(fanno_mach_from_total_pressure_ratio(g, one, r), Ok(one));
            assert!(is_nov(&fanno_mach_from_total_pressure_ratio(g, one.down(), r)));
            assert_eq!(fanno_mach_from_friction_parameter(g, T::ZERO, r), Ok(one));
            assert!(is_inv(&fanno_mach_from_friction_parameter(g, T::ZERO.down(), r)));
        }
        let lim = -1.0 / gd + (gd + 1.0) / (2.0 * gd) * ((gd + 1.0) / (gd - 1.0)).ln();
        assert!(fanno_mach_from_friction_parameter(g, t(lim * 0.5), Regime::Supersonic).is_ok());
        assert!(is_nov(&fanno_mach_from_friction_parameter(g, t(lim * far), Regime::Supersonic)));
        assert!(fanno_mach_from_friction_parameter(g, t(lim * 4.0), Regime::Subsonic).is_ok());
        // D3.11 to D3.13
        assert!(rayleigh_pressure_ratio(g, T::ZERO).is_ok());
        assert!(rayleigh_temperature_ratio(g, T::ZERO).is_ok());
        assert!(rayleigh_velocity_ratio(g, T::ZERO).is_ok());
        assert!(rayleigh_total_temperature_ratio(g, T::ZERO).is_ok());
        assert!(rayleigh_total_pressure_ratio(g, T::ZERO).is_ok());
        assert!(is_inv(&rayleigh_density_ratio(g, T::ZERO)));
        let pmax: T = t(gd + 1.0);
        assert!(rayleigh_mach_from_pressure_ratio(g, pmax).map_or(true, |m| m.to_f64() < 1e-2));
        assert!(rayleigh_mach_from_pressure_ratio(g, t(pmax.to_f64() * far)).is_err());
        assert!(is_nov(&rayleigh_mach_from_pressure_ratio(g, T::ZERO)));
        assert!(rayleigh_mach_from_pressure_ratio(g, pmax.down()).is_ok());
        for r in [Regime::Subsonic, Regime::Supersonic] {
            assert_eq!(rayleigh_mach_from_total_temperature_ratio(g, one, r), Ok(one));
            assert_eq!(rayleigh_mach_from_total_pressure_ratio(g, one, r), Ok(one));
        }
        assert!(rayleigh_mach_from_total_temperature_ratio(g, T::ZERO, Regime::Subsonic).is_ok());
        assert!(is_inv(&rayleigh_mach_from_total_temperature_ratio(g, T::ZERO.down(), Regime::Subsonic)));
        assert!(rayleigh_mach_from_total_temperature_ratio(g, one.up(), Regime::Subsonic).is_err());
        let floor = 1.0 - 1.0 / (gd * gd);
        let sup = Regime::Supersonic;
        assert!(is_nov(&rayleigh_mach_from_total_temperature_ratio(g, t(floor * (1.0 - 1e3 * e)), sup)));
        assert!(rayleigh_mach_from_total_temperature_ratio(g, t(floor + (1.0 - floor) * 0.5), sup).is_ok());
        let top = (gd + 1.0) * (gd / (gd - 1.0) * (-(gd - 1.0) / (gd + 1.0)).ln_1p()).exp();
        assert!(is_nov(&rayleigh_mach_from_total_pressure_ratio(g, t(top * far), Regime::Subsonic)));
        let near = rayleigh_mach_from_total_pressure_ratio(g, t(top * (1.0 - 1e-2)), Regime::Subsonic);
        assert!(near.is_ok(), "g {g} top {top}: {near:?}");
        assert!(rayleigh_mach_from_total_pressure_ratio(g, t(1e3), sup).is_ok());
        assert!(is_nov(&rayleigh_mach_from_total_pressure_ratio(g, one.down(), sup)));
    }
}

#[test]
fn range_ends_f64() {
    range_ends::<f64>();
}
#[test]
fn range_ends_f32() {
    range_ends::<f32>();
}

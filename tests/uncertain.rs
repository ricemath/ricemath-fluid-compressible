//! Given / When / Then tests of the uncertain forms of part 2: isentropic inverse, normal shock,
//! normal shock inverse and oblique shock. Also replays `tests/data/uncertain_reference.tsv`
//! (made by `tools/oracle/uncertain_reference.py` with mpmath at 50 digits).

use ricemath_fluid_compressible::uncertain::{Measured, UncertainError};
use ricemath_fluid_compressible::*;

type P2 = Result<uncertain::Propagated<f64, 2>, UncertainError>;
type P3 = Result<uncertain::Propagated<f64, 3>, UncertainError>;

fn prop2(name: &str, regime: &str, v: [f64; 2], s: [f64; 2]) -> P2 {
    let c = None;
    match name {
        "normal_shock_mach" => normal_shock_mach_propagate(v, s, c),
        "normal_shock_pressure_ratio" => normal_shock_pressure_ratio_propagate(v, s, c),
        "normal_shock_density_ratio" => normal_shock_density_ratio_propagate(v, s, c),
        "normal_shock_temperature_ratio" => normal_shock_temperature_ratio_propagate(v, s, c),
        "normal_shock_total_pressure_ratio" => normal_shock_total_pressure_ratio_propagate(v, s, c),
        "normal_shock_pitot_ratio" => normal_shock_pitot_ratio_propagate(v, s, c),
        "isentropic_mach_from_density_ratio" => {
            isentropic_mach_from_density_ratio_propagate(v, s, c)
        }
        "isentropic_mach_from_area_ratio" => {
            let r = if regime == "sub" {
                Regime::Subsonic
            } else {
                Regime::Supersonic
            };
            isentropic_mach_from_area_ratio_propagate(v, s, c, r)
        }
        "normal_shock_mach_from_pressure_ratio" => {
            normal_shock_mach_from_pressure_ratio_propagate(v, s, c)
        }
        "normal_shock_mach_from_density_ratio" => {
            normal_shock_mach_from_density_ratio_propagate(v, s, c)
        }
        "normal_shock_mach_from_temperature_ratio" => {
            normal_shock_mach_from_temperature_ratio_propagate(v, s, c)
        }
        "normal_shock_mach_from_downstream_mach" => {
            normal_shock_mach_from_downstream_mach_propagate(v, s, c)
        }
        "normal_shock_mach_from_total_pressure_ratio" => {
            normal_shock_mach_from_total_pressure_ratio_propagate(v, s, c)
        }
        "oblique_shock_max_deflection" => oblique_shock_max_deflection_propagate(v, s, c),
        _ => panic!("unknown function {name}"),
    }
}

fn prop3(name: &str, v: [f64; 3], s: [f64; 3]) -> P3 {
    match name {
        "oblique_shock_deflection" => oblique_shock_deflection_propagate(v, s, None),
        "oblique_shock_downstream_mach" => oblique_shock_downstream_mach_propagate(v, s, None),
        _ => panic!("unknown function {name}"),
    }
}

fn plain2(name: &str, regime: &str, v: [f64; 2]) -> Result<f64, Error> {
    let (g, x) = (v[0], v[1]);
    match name {
        "normal_shock_mach" => normal_shock_mach(g, x),
        "normal_shock_pressure_ratio" => normal_shock_pressure_ratio(g, x),
        "normal_shock_density_ratio" => normal_shock_density_ratio(g, x),
        "normal_shock_temperature_ratio" => normal_shock_temperature_ratio(g, x),
        "normal_shock_total_pressure_ratio" => normal_shock_total_pressure_ratio(g, x),
        "normal_shock_pitot_ratio" => normal_shock_pitot_ratio(g, x),
        "isentropic_mach_from_density_ratio" => isentropic_mach_from_density_ratio(g, x),
        "isentropic_mach_from_area_ratio" => {
            let r = if regime == "sub" {
                Regime::Subsonic
            } else {
                Regime::Supersonic
            };
            isentropic_mach_from_area_ratio(g, x, r)
        }
        "normal_shock_mach_from_pressure_ratio" => normal_shock_mach_from_pressure_ratio(g, x),
        "normal_shock_mach_from_density_ratio" => normal_shock_mach_from_density_ratio(g, x),
        "normal_shock_mach_from_temperature_ratio" => {
            normal_shock_mach_from_temperature_ratio(g, x)
        }
        "normal_shock_mach_from_downstream_mach" => normal_shock_mach_from_downstream_mach(g, x),
        "normal_shock_mach_from_total_pressure_ratio" => {
            normal_shock_mach_from_total_pressure_ratio(g, x)
        }
        "oblique_shock_max_deflection" => oblique_shock_max_deflection(g, x),
        _ => panic!("unknown function {name}"),
    }
}

fn close(a: f64, b: f64, what: &str) {
    assert!(
        (a - b).abs() <= 1e-9 * b.abs() + 1e-13,
        "{what}: {a} vs reference {b}"
    );
}

// Scenario: replay of the mpmath reference (feature: reference derivatives).
#[test]
fn reference_tsv_replay() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/uncertain_reference.tsv"
    ))
    .unwrap();
    let mut rows = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let c: Vec<&str> = line.split('\t').collect();
        // Rows of part 1 (isentropic, Fanno) are replayed by tests/uncertain_inverse.rs.
        // Rows of part 3 (Rayleigh, Prandtl-Meyer) are replayed by tests/uncertain_flow.rs.
        // Rows of the conical shock are replayed by tests/uncertain_conical.rs.
        // Rows of part 4 (reflection, shock polar, vibrational) are replayed by
        // tests/uncertain_part4.rs.
        if c[0].starts_with("conical_")
            || c[0].starts_with("end_wall_")
            || c[0].starts_with("oblique_shock_regular_reflection")
            || c[0].starts_with("shock_polar_")
            || c[0].starts_with("vibrational_")
            || c[0].starts_with("rayleigh_")
            || c[0].starts_with("prandtl_meyer_")
            || c[0] == "expansion_fan_mach"
            || c[0] == "mach_angle"
            || c[0] == "oblique_shock_max_deflection_wave_angle"
            || c[0] == "oblique_shock_sonic_wave_angle"
            || c[0] == "oblique_shock_sonic_deflection"
            || c[0] == "oblique_shock_wave_angle"
        {
            continue;
        }
        if c[0].starts_with("fanno_")
            || (c[0].starts_with("isentropic_")
                && c[0] != "isentropic_mach_from_density_ratio"
                && c[0] != "isentropic_mach_from_area_ratio")
        {
            continue;
        }
        let num = |i: usize| c[i].parse::<f64>().ok();
        let (name, regime) = (c[0], c[1]);
        let what = format!("{name} {regime} {line}");
        if let Some(x2) = num(4) {
            let (v, r) = (
                [num(2).unwrap(), num(3).unwrap(), x2],
                [
                    num(5).unwrap(),
                    num(6).unwrap(),
                    num(7).unwrap(),
                    num(8).unwrap(),
                ],
            );
            let p = prop3(name, v, [0.0; 3]).unwrap();
            close(p.output.value, r[0], &what);
            for i in 0..3 {
                close(p.gradient[i], r[i + 1], &what);
            }
            // Given a std_dev for each input, the variance is the sum of (g u)^2.
            let u = [0.01, 0.02, 0.003];
            let q = prop3(name, v, u).unwrap();
            let var: f64 = (0..3).map(|i| (r[i + 1] * u[i]).powi(2)).sum();
            close(q.output.std_dev, var.sqrt(), &what);
        } else {
            let v = [num(2).unwrap(), num(3).unwrap()];
            let r = [num(5).unwrap(), num(6).unwrap(), num(7).unwrap()];
            let p = prop2(name, regime, v, [0.0; 2]).unwrap();
            close(p.output.value, r[0], &what);
            close(p.gradient[0], r[1], &what);
            close(p.gradient[1], r[2], &what);
            // Value bits equal the plain result; zero std_dev gives zero.
            assert_eq!(
                p.output.value.to_bits(),
                plain2(name, regime, v).unwrap().to_bits(),
                "{what}"
            );
            assert_eq!(p.output.std_dev, 0.0);
            let u = [0.002, 0.004];
            let q = prop2(name, regime, v, u).unwrap();
            let var = (r[1] * u[0]).powi(2) + (r[2] * u[1]).powi(2);
            close(q.output.std_dev, var.sqrt(), &what);
        }
        rows += 1;
    }
    assert_eq!(rows, 144);
}

// Tiny deterministic normal generator for the Monte Carlo tests.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        // The top 42 bits are exact in f64.
        (f64::from(u32::try_from(self.0 >> 43).unwrap_or(0)) * 2_097_152.0
            + f64::from(u32::try_from((self.0 >> 22) & 0x1F_FFFF).unwrap_or(0))
            + 0.5)
            / 4_398_046_511_104.0
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * self.unit().ln()).sqrt() * (2.0 * core::f64::consts::PI * self.unit()).cos()
    }
}

fn mc_std(f: impl Fn(f64, f64) -> Result<f64, Error>, v: [f64; 2], s: [f64; 2], rho: f64) -> f64 {
    let mut rng = Rng(12345);
    let (mut sum, mut sq, mut n) = (0.0, 0.0, 0.0);
    for _ in 0..40000 {
        let (z1, z2) = (rng.normal(), rng.normal());
        let z2 = rho * z1 + (1.0 - rho * rho).sqrt() * z2;
        if let Ok(y) = f(v[0] + s[0] * z1, v[1] + s[1] * z2) {
            sum += y;
            sq += y * y;
            n += 1.0;
        }
    }
    let mean = sum / n;
    (sq / n - mean * mean).sqrt()
}

// Scenario: five functions against a fixed-seed Monte Carlo, one with correlated inputs.
#[test]
fn monte_carlo_agrees() {
    type Case<'a> = (&'a str, &'a str, [f64; 2], [f64; 2], f64);
    let cases: [Case<'_>; 5] = [
        (
            "normal_shock_pressure_ratio",
            "",
            [1.4, 2.5],
            [0.01, 0.02],
            0.8,
        ),
        (
            "normal_shock_total_pressure_ratio",
            "",
            [1.4, 3.0],
            [0.01, 0.03],
            0.0,
        ),
        (
            "normal_shock_mach_from_total_pressure_ratio",
            "",
            [1.4, 0.6],
            [0.01, 0.01],
            0.0,
        ),
        (
            "isentropic_mach_from_area_ratio",
            "sup",
            [1.4, 2.0],
            [0.01, 0.02],
            0.0,
        ),
        (
            "normal_shock_mach_from_density_ratio",
            "",
            [1.4, 3.0],
            [0.01, 0.03],
            0.0,
        ),
    ];
    for (name, regime, v, s, rho) in cases {
        let corr = [[1.0, rho], [rho, 1.0]];
        let c = Some(&corr);
        let p = match name {
            "normal_shock_pressure_ratio" => normal_shock_pressure_ratio_propagate(v, s, c),
            "normal_shock_total_pressure_ratio" => {
                normal_shock_total_pressure_ratio_propagate(v, s, c)
            }
            "normal_shock_mach_from_total_pressure_ratio" => {
                normal_shock_mach_from_total_pressure_ratio_propagate(v, s, c)
            }
            "isentropic_mach_from_area_ratio" => {
                isentropic_mach_from_area_ratio_propagate(v, s, c, Regime::Supersonic)
            }
            _ => normal_shock_mach_from_density_ratio_propagate(v, s, c),
        }
        .unwrap();
        let mc = mc_std(|a, b| plain2(name, regime, [a, b]), v, s, rho);
        let r = p.output.std_dev / mc;
        assert!(
            (0.97..1.03).contains(&r),
            "{name}: {} vs Monte Carlo {mc}",
            p.output.std_dev
        );
    }
    // Oblique deflection, three inputs.
    let (v, s) = ([1.4, 3.0, 1.0], [0.01, 0.03, 0.01]);
    let p = oblique_shock_deflection_propagate(v, s, None).unwrap();
    let mut rng = Rng(7);
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..40000 {
        let y = oblique_shock_deflection(
            v[0] + s[0] * rng.normal(),
            v[1] + s[1] * rng.normal(),
            v[2] + s[2] * rng.normal(),
        )
        .unwrap();
        sum += y;
        sq += y * y;
    }
    let mean = sum / 40000.0;
    let mc = (sq / 40000.0 - mean * mean).sqrt();
    assert!((0.97..1.03).contains(&(p.output.std_dev / mc)));
}

// Scenario: the `_u` form gives the plain bits, for f64 and f32.
#[test]
fn u_forms_keep_plain_bits() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = normal_shock_pitot_ratio_u(m(1.4, 0.0), m(2.2, 0.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        normal_shock_pitot_ratio(1.4_f64, 2.2).unwrap().to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
    let r = oblique_shock_downstream_mach_u(m(1.4, 0.01), m(2.0, 0.01), m(0.9, 0.01)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        oblique_shock_downstream_mach(1.4_f64, 2.0, 0.9)
            .unwrap()
            .to_bits()
    );
    let f = |v: f32, s: f32| Measured::new(v, s).unwrap();
    let r = normal_shock_mach_from_pressure_ratio_u(f(1.4, 0.01), f(3.0, 0.1)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        normal_shock_mach_from_pressure_ratio(1.4_f32, 3.0)
            .unwrap()
            .to_bits()
    );
    assert!(r.std_dev > 0.0);
}

// Scenario: a nominal value within 2 standard deviations of a limit gives near_limit.
#[test]
fn near_limit_names_the_input() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = normal_shock_mach_u(m(1.4, 0.0), m(1.01, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "mach");
    let r = normal_shock_mach_u(m(1.02, 0.01), m(2.0, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "gamma");
    let r = normal_shock_mach_from_downstream_mach_u(m(1.4, 0.0), m(0.99, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "mach2");
    let r = normal_shock_mach_from_density_ratio_u(m(1.4, 0.0), m(5.92, 0.05)).unwrap();
    assert_eq!(r.warning.unwrap().input, "ratio");
    let r = oblique_shock_deflection_u(m(1.4, 0.0), m(2.0, 0.0), m(1.57, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "beta");
    let r = oblique_shock_max_deflection_u(m(1.4, 0.0), m(1.05, 0.05)).unwrap();
    assert_eq!(r.warning.unwrap().input, "mach");
    let r = normal_shock_mach_u(m(1.4, 0.01), m(2.0, 0.01)).unwrap();
    assert!(r.warning.is_none());
}

// Scenario: seams of the total pressure ratio are corners, not jumps.
#[test]
fn total_pressure_seams_are_corners() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = normal_shock_total_pressure_ratio_u(m(1.4, 0.0), m(1.0e6, 1.0e3)).unwrap();
    assert_eq!(r.warning.unwrap().input, "mach");
    let g = 1.01;
    let r = normal_shock_total_pressure_ratio_u(m(g, 0.002), m(2.0, 0.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "gamma");
    let mc = mc_std(
        normal_shock_total_pressure_ratio,
        [g, 2.0],
        [0.002, 0.0],
        0.0,
    );
    assert!(r.std_dev >= 0.99 * mc, "{} vs {mc}", r.std_dev);
}

// Scenario: infinite slope at ratio 1 gives no standard deviation, never infinity.
#[test]
fn infinite_slope_edges() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = normal_shock_mach_from_total_pressure_ratio_u(m(1.4, 0.01), m(1.0, 0.0)).unwrap();
    assert_eq!((r.value, r.std_dev), (1.0, 0.0));
    let e = normal_shock_mach_from_total_pressure_ratio_u(m(1.4, 0.0), m(1.0, 0.01));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    let e = normal_shock_mach_from_total_pressure_ratio_propagate([1.4, 1.0], [0.0, 0.0], None);
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    let e = isentropic_mach_from_area_ratio_u(m(1.4, 0.0), m(1.0, 0.01), Regime::Subsonic);
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    let r =
        isentropic_mach_from_area_ratio_u(m(1.4, 0.0), m(1.0, 0.0), Regime::Supersonic).unwrap();
    assert_eq!((r.value, r.std_dev), (1.0, 0.0));
    let p = oblique_shock_max_deflection_propagate([1.4, 1.0], [0.0, 0.0], None).unwrap();
    assert_eq!(p.gradient, [0.0, 0.0]);
}

// Scenario: bad std_dev, bad matrix and plain errors.
#[test]
fn errors_are_reported() {
    let e = normal_shock_mach_propagate([1.4, 2.0], [-1.0, 0.0], None);
    assert!(matches!(
        e,
        Err(UncertainError::BadStdDev { input: "gamma" })
    ));
    let bad = [[1.0, 2.0], [2.0, 1.0]];
    let e = normal_shock_mach_propagate([1.4, 2.0], [0.1, 0.1], Some(&bad));
    assert!(matches!(e, Err(UncertainError::BadCorrelation { .. })));
    let e = normal_shock_mach_propagate([1.4, 0.5], [0.1, 0.1], None);
    assert!(matches!(e, Err(UncertainError::Plain(_))));
}

//! Given / When / Then tests of the uncertain forms: the replay of `tests/data/uncertain_reference.tsv`
//! (all `_u` functions of the library), and the inverse Mach functions (value bits, `near_limit`,
//! slope at the edge, Monte Carlo with a fixed seed).

use ricemath_fluid_compressible::uncertain::{Measured, Propagated, UncertainError, WarningKind};
use ricemath_fluid_compressible::*;

type Prop = Result<Propagated<f64, 2>, UncertainError>;

fn regime(b: &str) -> Regime {
    if b == "super" {
        Regime::Supersonic
    } else {
        Regime::Subsonic
    }
}

fn run(name: &str, br: &str, v: [f64; 2], u: [f64; 2]) -> Prop {
    let r = regime(br);
    match name {
        "isentropic_temperature_ratio" => isentropic_temperature_ratio_propagate(v, u, None),
        "isentropic_pressure_ratio" => isentropic_pressure_ratio_propagate(v, u, None),
        "isentropic_density_ratio" => isentropic_density_ratio_propagate(v, u, None),
        "isentropic_area_ratio" => isentropic_area_ratio_propagate(v, u, None),
        "fanno_temperature_ratio" => fanno_temperature_ratio_propagate(v, u, None),
        "fanno_pressure_ratio" => fanno_pressure_ratio_propagate(v, u, None),
        "fanno_density_ratio" => fanno_density_ratio_propagate(v, u, None),
        "fanno_velocity_ratio" => fanno_velocity_ratio_propagate(v, u, None),
        "fanno_total_pressure_ratio" => fanno_total_pressure_ratio_propagate(v, u, None),
        "fanno_friction_parameter" => fanno_friction_parameter_propagate(v, u, None),
        "isentropic_mach_from_temperature_ratio" => {
            isentropic_mach_from_temperature_ratio_propagate(v, u, None)
        }
        "fanno_mach_from_friction_parameter" => {
            fanno_mach_from_friction_parameter_propagate(v, u, None, r)
        }
        "fanno_mach_from_total_pressure_ratio" => {
            fanno_mach_from_total_pressure_ratio_propagate(v, u, None, r)
        }
        "fanno_mach_from_temperature_ratio" => {
            fanno_mach_from_temperature_ratio_propagate(v, u, None)
        }
        "fanno_mach_from_pressure_ratio" => fanno_mach_from_pressure_ratio_propagate(v, u, None),
        other => panic!("unknown function {other}"),
    }
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * a.abs().max(b.abs()).max(1e-300)
}

// Given each row of the mpmath reference, when the _propagate function runs, then the value,
// the two derivatives and the std_dev agree at the relative tolerance 1e-9.
#[test]
fn reference_replay() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut names = std::collections::BTreeSet::new();
    let mut n = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        // Rows of part 2 (shock and oblique functions) are replayed by tests/uncertain.rs.
        if c[0].starts_with("normal_shock")
            || c[0].starts_with("oblique_shock")
            || c[0] == "isentropic_mach_from_density_ratio"
            || c[0] == "isentropic_mach_from_area_ratio"
            // Rows of part 3 (Rayleigh and Prandtl-Meyer) are replayed by tests/uncertain_flow.rs.
            || c[0].starts_with("conical_")
            || c[0].starts_with("rayleigh")
            || c[0].starts_with("end_wall_")
            || c[0].starts_with("shock_polar_")
            || c[0].starts_with("vibrational_")
            || c[0].starts_with("prandtl_meyer")
            || c[0] == "expansion_fan_mach"
            || c[0] == "mach_angle"
        {
            continue;
        }
        let f: Vec<f64> = c[2..].iter().map(|s| s.parse().unwrap()).collect();
        let (g, x, ug, ux) = (f[0], f[1], f[2], f[3]);
        let p = run(c[0], c[1], [g, x], [ug, ux]).unwrap();
        let tag = format!("{} {} g={g} x={x}", c[0], c[1]);
        assert!(close(p.output.value, f[4], 1e-12), "{tag}: value");
        assert!(
            close(p.gradient[0], f[5], 1e-9),
            "{tag}: d_gamma {} vs {}",
            p.gradient[0],
            f[5]
        );
        assert!(
            close(p.gradient[1], f[6], 1e-9),
            "{tag}: d_x {} vs {}",
            p.gradient[1],
            f[6]
        );
        assert!(close(p.output.std_dev, f[7], 1e-9), "{tag}: std_dev");
        names.insert(c[0].to_string());
        n += 1;
    }
    assert_eq!(names.len(), 15);
    assert!(n >= 150);
}

// Given a point, when an inverse _u function runs, then the value has the bits of the plain result
// and exact inputs give std_dev 0.
#[test]
fn inverse_value_bits_and_exact() {
    let (g, e) = (Measured::exact(1.4_f64), |x: f64| Measured::exact(x));
    let r = fanno_mach_from_temperature_ratio_u(g, e(0.8)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        fanno_mach_from_temperature_ratio(1.4_f64, 0.8)
            .unwrap()
            .to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
    let r = fanno_mach_from_pressure_ratio_u(g, e(0.5)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        fanno_mach_from_pressure_ratio(1.4_f64, 0.5)
            .unwrap()
            .to_bits()
    );
    let r = isentropic_mach_from_temperature_ratio_u(g, e(1.8)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        isentropic_mach_from_temperature_ratio(1.4_f64, 1.8)
            .unwrap()
            .to_bits()
    );
    for reg in [Regime::Subsonic, Regime::Supersonic] {
        let v = if reg == Regime::Subsonic { 0.3 } else { 0.2 };
        let r = fanno_mach_from_friction_parameter_u(g, e(v), reg).unwrap();
        let p = fanno_mach_from_friction_parameter(1.4_f64, v, reg).unwrap();
        assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
        let r = fanno_mach_from_total_pressure_ratio_u(g, e(1.5), reg).unwrap();
        let p = fanno_mach_from_total_pressure_ratio(1.4_f64, 1.5, reg).unwrap();
        assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
    }
    let r = isentropic_mach_from_temperature_ratio_u(
        Measured::exact(1.4_f32),
        Measured::exact(1.8_f32),
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        isentropic_mach_from_temperature_ratio(1.4_f32, 1.8_f32)
            .unwrap()
            .to_bits()
    );
}

// Given a ratio within 2 standard deviations of its limit, when the _u function runs, then the full
// result and a near_limit warning naming the input come back.
#[test]
fn near_limit_warnings() {
    let m = |v, s| Measured::new(v, s).unwrap();
    let r = isentropic_mach_from_temperature_ratio_u(m(1.4, 0.01), m(1.05, 0.05)).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "ratio"));
    assert!(r.std_dev.is_finite());
    let r = isentropic_mach_from_temperature_ratio_u(m(1.4, 0.01), m(1.8, 0.01)).unwrap();
    assert!(r.warning.is_none());
    // T/T*: the upper limit (g + 1) / 2 = 1.2 gives Mach 0.
    let r = fanno_mach_from_temperature_ratio_u(m(1.4, 0.001), m(1.19, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "ratio");
    let r = fanno_mach_from_temperature_ratio_u(m(1.4, 0.001), m(0.5, 0.01)).unwrap();
    assert!(r.warning.is_none());
    let r = fanno_mach_from_pressure_ratio_u(m(1.4, 0.3), m(0.5, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "gamma");
    let r =
        fanno_mach_from_total_pressure_ratio_u(m(1.4, 0.001), m(1.05, 0.05), Regime::Supersonic)
            .unwrap();
    assert_eq!(r.warning.unwrap().input, "value");
    let lim = 0.8215; // a little below the supersonic limit of gamma 1.4 (about 0.8215)
    let r = fanno_mach_from_friction_parameter_u(
        m(1.4, 0.0001),
        m(lim - 0.01, 0.01),
        Regime::Supersonic,
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "value");
}

// Given a point where the slope is not finite, when called, then an error says so (inputs with
// std_dev > 0), and exact inputs in the _u form give the plain value with std_dev 0.
#[test]
fn no_slope_edges() {
    let m = |v, s| Measured::new(v, s).unwrap();
    assert!(matches!(
        isentropic_mach_from_temperature_ratio_u(m(1.4, 0.01), m(1.0, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        fanno_mach_from_total_pressure_ratio_u(m(1.4, 0.01), m(1.0, 0.01), Regime::Subsonic),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        fanno_mach_from_friction_parameter_u(m(1.4, 0.01), m(0.0, 0.01), Regime::Subsonic),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        isentropic_mach_from_temperature_ratio_propagate([1.4, 1.0], [0.0, 0.0], None),
        Err(UncertainError::Unavailable(_))
    ));
    let r = isentropic_mach_from_temperature_ratio_u(Measured::exact(1.4), Measured::exact(1.0))
        .unwrap();
    assert_eq!((r.value, r.std_dev), (0.0, 0.0));
    assert!(matches!(
        fanno_mach_from_pressure_ratio_u(m(1.4, 0.01), m(0.0, 0.01)),
        Err(UncertainError::Plain(Error::NoValue { .. }))
    ));
}

// A small generator with a fixed seed (xorshift) and a Gaussian from Box-Muller.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    }
    fn gauss(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

fn monte_carlo(plain: impl Fn(f64, f64) -> f64, g: (f64, f64), x: (f64, f64), rho: f64) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 40_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let (a, b) = (rng.gauss(), rng.gauss());
        let gv = g.0 + g.1 * a;
        let xv = x.0 + x.1 * (rho * a + (1.0 - rho * rho).sqrt() * b);
        let y = plain(gv, xv);
        s += y;
        s2 += y * y;
    }
    let mean = s / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

// Given inputs with small standard deviations (one correlated case), when the std_dev is compared
// with a fixed-seed Monte Carlo run through the plain function, then it is not less than 0.99 times
// the Monte Carlo value, and not more than 1.05 times it.
#[test]
fn monte_carlo_agrees() {
    type Case = (&'static str, fn(f64, f64) -> f64, Prop, f64);
    let u = [0.005, 0.005];
    let corr = [[1.0, 0.8], [0.8, 1.0]];
    let cases: [Case; 5] = [
        (
            "temperature",
            |g, x| fanno_mach_from_temperature_ratio(g, x).unwrap(),
            fanno_mach_from_temperature_ratio_propagate([1.4, 0.8], u, None),
            0.0,
        ),
        (
            "pressure_correlated",
            |g, x| fanno_mach_from_pressure_ratio(g, x).unwrap(),
            fanno_mach_from_pressure_ratio_propagate([1.4, 0.5], u, Some(&corr)),
            0.8,
        ),
        (
            "isentropic",
            |g, x| isentropic_mach_from_temperature_ratio(g, x).unwrap(),
            isentropic_mach_from_temperature_ratio_propagate([1.4, 1.8], u, None),
            0.0,
        ),
        (
            "friction",
            |g, x| fanno_mach_from_friction_parameter(g, x, Regime::Subsonic).unwrap(),
            fanno_mach_from_friction_parameter_propagate([1.4, 0.3], u, None, Regime::Subsonic),
            0.0,
        ),
        (
            "total_pressure",
            |g, x| fanno_mach_from_total_pressure_ratio(g, x, Regime::Supersonic).unwrap(),
            fanno_mach_from_total_pressure_ratio_propagate([1.4, 1.5], u, None, Regime::Supersonic),
            0.0,
        ),
    ];
    for (name, plain, prop, rho) in cases {
        let p = prop.unwrap();
        let v: [f64; 2] = match name {
            "temperature" => [1.4, 0.8],
            "pressure_correlated" => [1.4, 0.5],
            "isentropic" => [1.4, 1.8],
            "friction" => [1.4, 0.3],
            _ => [1.4, 1.5],
        };
        let mc = monte_carlo(plain, (v[0], u[0]), (v[1], u[1]), rho);
        let ratio = p.output.std_dev / mc;
        assert!(
            (0.99..1.05).contains(&ratio),
            "{name}: std_dev {} vs Monte Carlo {mc}",
            p.output.std_dev
        );
    }
}

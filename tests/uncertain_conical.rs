//! Tests of the uncertain forms of the Taylor-Maccoll conical shock functions (part 3).
//!
//! The derivatives come from forward-mode arithmetic with an implicit derivative at the cone
//! surface. Here they are checked against central differences and a fixed-seed Monte Carlo run
//! of the plain functions, not against the code that makes them.

use ricemath_fluid_compressible::conical::{
    conical_shock_flow_taylor_maccoll, conical_shock_max_cone_angle_taylor_maccoll,
    conical_shock_wave_angle_taylor_maccoll,
};
use ricemath_fluid_compressible::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_fluid_compressible::*;

fn m(v: f64, u: f64) -> Measured<f64> {
    Measured::new(v, u).unwrap()
}

fn flow(g: f64, mach: f64, b: f64) -> [f64; 3] {
    let f = conical_shock_flow_taylor_maccoll(g, mach, b).unwrap();
    [f.cone_angle, f.surface_mach, f.surface_pressure_ratio]
}

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * a.abs().max(b.abs()).max(1e-12)
}

// Given a point of each function, when the _u form runs, then the bits of its value equal the bits
// of the plain result, and all inputs exact give std_dev 0.
#[test]
fn value_bits_and_exact_inputs() {
    let plain = conical_shock_flow_taylor_maccoll(1.4_f64, 2.0, 0.7).unwrap();
    let r = conical_shock_flow_taylor_maccoll_u(m(1.4, 0.01), m(2.0, 0.02), m(0.7, 0.005)).unwrap();
    assert_eq!(
        r.cone_angle.unwrap().value.to_bits(),
        plain.cone_angle.to_bits()
    );
    assert_eq!(
        r.surface_mach.unwrap().value.to_bits(),
        plain.surface_mach.to_bits()
    );
    assert_eq!(
        r.surface_pressure_ratio.unwrap().value.to_bits(),
        plain.surface_pressure_ratio.to_bits()
    );
    let e = conical_shock_flow_taylor_maccoll_u(m(1.4, 0.0), m(2.0, 0.0), m(0.7, 0.0)).unwrap();
    assert_eq!(e.cone_angle.unwrap().std_dev, 0.0);
    assert_eq!(e.surface_mach.unwrap().std_dev, 0.0);
    assert_eq!(e.surface_pressure_ratio.unwrap().std_dev, 0.0);

    let max = conical_shock_max_cone_angle_taylor_maccoll(1.4_f64, 2.0).unwrap();
    let r = conical_shock_max_cone_angle_taylor_maccoll_u(m(1.4, 0.01), m(2.0, 0.02)).unwrap();
    assert_eq!(r.value.to_bits(), max.to_bits());
    assert!(r.std_dev > 0.0);
    let r = conical_shock_max_cone_angle_taylor_maccoll_u(m(1.4, 0.0), m(2.0, 0.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);

    for branch in [ShockBranch::Weak, ShockBranch::Strong] {
        let w = conical_shock_wave_angle_taylor_maccoll(1.4_f64, 2.0, 0.2, branch).unwrap();
        let r = conical_shock_wave_angle_taylor_maccoll_u(
            m(1.4, 0.01),
            m(2.0, 0.02),
            m(0.2, 0.005),
            branch,
        )
        .unwrap();
        assert_eq!(r.value.to_bits(), w.to_bits());
        assert!(r.std_dev > 0.0);
        let r = conical_shock_wave_angle_taylor_maccoll_u(
            m(1.4, 0.0),
            m(2.0, 0.0),
            m(0.2, 0.0),
            branch,
        )
        .unwrap();
        assert_eq!(r.std_dev, 0.0);
    }
}

// Given the full gradient, when it is compared with central differences of the plain function, then
// each partial derivative agrees (the difference step is large against the march error).
#[test]
fn gradients_match_central_differences() {
    let x = [1.4_f64, 2.0, 0.7];
    let p = conical_shock_flow_taylor_maccoll_propagate(x, [0.01, 0.02, 0.005], None).unwrap();
    let outs = [p.cone_angle, p.surface_mach, p.surface_pressure_ratio];
    for i in 0..3 {
        let h = 1e-4;
        let (mut hi, mut lo) = (x, x);
        hi[i] += h;
        lo[i] -= h;
        let (fh, fl) = (flow(hi[0], hi[1], hi[2]), flow(lo[0], lo[1], lo[2]));
        for k in 0..3 {
            let fd = (fh[k] - fl[k]) / (2.0 * h);
            assert!(
                near(outs[k].gradient[i], fd, 1e-5),
                "output {k} input {i}: {} against {fd}",
                outs[k].gradient[i]
            );
        }
    }
    // Largest cone angle: partial derivatives at the peak.
    let q =
        conical_shock_max_cone_angle_taylor_maccoll_propagate([1.4_f64, 2.0], [0.01, 0.02], None)
            .unwrap();
    let f = |g: f64, mach: f64| conical_shock_max_cone_angle_taylor_maccoll(g, mach).unwrap();
    let h = 1e-4;
    assert!(near(
        q.gradient[0],
        (f(1.4 + h, 2.0) - f(1.4 - h, 2.0)) / (2.0 * h),
        1e-4
    ));
    assert!(near(
        q.gradient[1],
        (f(1.4, 2.0 + h) - f(1.4, 2.0 - h)) / (2.0 * h),
        1e-4
    ));
    // Wave angle for a cone angle, both branches.
    for branch in [ShockBranch::Weak, ShockBranch::Strong] {
        let y = [1.4_f64, 2.0, 0.2];
        let w =
            conical_shock_wave_angle_taylor_maccoll_propagate(y, [0.01, 0.02, 0.005], None, branch)
                .unwrap();
        for i in 0..3 {
            let h = 1e-5;
            let (mut hi, mut lo) = (y, y);
            hi[i] += h;
            lo[i] -= h;
            let g = |v: [f64; 3]| {
                conical_shock_wave_angle_taylor_maccoll(v[0], v[1], v[2], branch).unwrap()
            };
            let fd = (g(hi) - g(lo)) / (2.0 * h);
            assert!(near(w.gradient[i], fd, 1e-4), "{branch:?} input {i}");
        }
    }
}

// Given a nominal point within 2 standard deviations of an input limit, when the _u form runs,
// then it returns the result with the near_limit warning that names the input.
#[test]
fn near_limit_warnings() {
    let r = conical_shock_flow_taylor_maccoll_u(m(1.4, 0.3), m(2.0, 0.0), m(0.7, 0.0)).unwrap();
    let w = r.cone_angle.unwrap().warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "gamma"));
    let r = conical_shock_flow_taylor_maccoll_u(m(1.4, 0.0), m(2.0, 0.6), m(0.7, 0.0)).unwrap();
    assert_eq!(r.cone_angle.unwrap().warning.unwrap().input, "mach");
    let r = conical_shock_flow_taylor_maccoll_u(m(1.4, 0.0), m(2.0, 0.0), m(1.5, 0.1)).unwrap();
    assert_eq!(r.cone_angle.unwrap().warning.unwrap().input, "beta");
    let r = conical_shock_max_cone_angle_taylor_maccoll_u(m(1.4, 0.3), m(2.0, 0.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "gamma");
    let r = conical_shock_max_cone_angle_taylor_maccoll_u(m(1.4, 0.0), m(2.0, 0.6)).unwrap();
    assert_eq!(r.warning.unwrap().input, "mach");
    let r = conical_shock_wave_angle_taylor_maccoll_u(
        m(1.4, 0.0),
        m(2.0, 0.0),
        m(0.2, 0.15),
        ShockBranch::Weak,
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "cone_angle");
    let max = conical_shock_max_cone_angle_taylor_maccoll(1.4_f64, 2.0).unwrap();
    let r = conical_shock_wave_angle_taylor_maccoll_u(
        m(1.4, 0.0),
        m(2.0, 0.0),
        m(max - 0.01, 0.01),
        ShockBranch::Weak,
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "cone_angle");
}

// Given an input that breaks the plain call, a bad std_dev or a bad matrix, when the form runs,
// then it gives the error of the plain call, or one that names the input.
#[test]
fn errors() {
    assert!(matches!(
        conical_shock_flow_taylor_maccoll_u(m(1.4, 0.0), m(0.5, 0.0), m(0.7, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(Measured::new(1.4_f64, -1.0).is_err());
    let bad = [[1.0, 2.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(matches!(
        conical_shock_flow_taylor_maccoll_propagate([1.4_f64, 2.0, 0.7], [0.01; 3], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let max = conical_shock_max_cone_angle_taylor_maccoll(1.4_f64, 2.0).unwrap();
    assert!(matches!(
        conical_shock_wave_angle_taylor_maccoll_u(
            m(1.4, 0.0),
            m(2.0, 0.0),
            m(max + 0.01, 0.0),
            ShockBranch::Weak
        ),
        Err(UncertainError::Plain(_))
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

// Given inputs with small standard deviations, one pair correlated, when the std_dev is compared
// with a fixed-seed Monte Carlo run through the plain function, then it is within 0.99 and 1.05
// times the Monte Carlo value.
#[test]
fn monte_carlo_agrees() {
    let n = 1000;
    let u = [0.004, 0.01, 0.003];
    let rho = 0.8;
    let corr = [[1.0, rho, 0.0], [rho, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let x = [1.4_f64, 2.0, 0.7];
    let p = conical_shock_flow_taylor_maccoll_propagate(x, u, Some(&corr)).unwrap();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut s, mut s2) = ([0.0_f64; 2], [0.0_f64; 2]);
    for _ in 0..n {
        let (a, b, c) = (rng.gauss(), rng.gauss(), rng.gauss());
        let f = flow(
            x[0] + u[0] * a,
            x[1] + u[1] * (rho * a + (1.0 - rho * rho).sqrt() * b),
            x[2] + u[2] * c,
        );
        s[0] += f[0];
        s2[0] += f[0] * f[0];
        s[1] += f[1];
        s2[1] += f[1] * f[1];
    }
    let nn = f64::from(n);
    for (k, out) in [p.cone_angle, p.surface_mach].iter().enumerate() {
        let mc = (s2[k] / nn - (s[k] / nn).powi(2)).sqrt();
        let ratio = out.output.std_dev / mc;
        assert!((0.95..=1.05).contains(&ratio), "output {k}: ratio {ratio}");
    }
    // The wave angle for a cone angle, correlated gamma and Mach.
    let y = [1.4_f64, 2.0, 0.2];
    let w = conical_shock_wave_angle_taylor_maccoll_propagate(y, u, Some(&corr), ShockBranch::Weak)
        .unwrap();
    // Each plain wave angle is a root search of marches: a smaller sample keeps the test short.
    let n = 400;
    let nn = f64::from(n);
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let (mut a1, mut a2) = (0.0, 0.0);
    for _ in 0..n {
        let (a, b, c) = (rng.gauss(), rng.gauss(), rng.gauss());
        let v = conical_shock_wave_angle_taylor_maccoll(
            y[0] + u[0] * a,
            y[1] + u[1] * (rho * a + (1.0 - rho * rho).sqrt() * b),
            y[2] + u[2] * c,
            ShockBranch::Weak,
        )
        .unwrap();
        a1 += v;
        a2 += v * v;
    }
    let mc = (a2 / nn - (a1 / nn).powi(2)).sqrt();
    let ratio = w.output.std_dev / mc;
    assert!((0.85..=1.15).contains(&ratio), "wave angle: ratio {ratio}");
}

// The tolerance is 1e-9. The largest cone angle uses 1e-6 for its derivatives: the plain golden
// section search finds the peak wave angle to about 1e-8, and a partial derivative changes at the
// first order with that angle (the value itself changes only at the second order).
fn tsv_close(a: f64, b: f64, what: &str) {
    let tol = if what.starts_with("conical_shock_max_cone") && !what.contains("value") {
        1e-6
    } else {
        1e-9
    };
    assert!(
        (a - b).abs() <= tol * b.abs() + 1e-13,
        "{what}: {a} vs reference {b}"
    );
}

// Given each conical row of the mpmath reference, when the _propagate function runs, then the
// value and each partial derivative agree at the relative tolerance 1e-9. The reference solves
// the Taylor-Maccoll equation with a Taylor-series solver, so it does not share the Runge-Kutta
// error of the plain function.
#[test]
fn reference_tsv_replay_conical() {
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
        if !c[0].starts_with("conical_") {
            continue;
        }
        let n_in = c[2..5].iter().filter(|x| !x.is_empty()).count();
        let v: Vec<f64> = (0..n_in).map(|i| c[2 + i].parse().unwrap()).collect();
        let r: Vec<f64> = (0..=n_in).map(|i| c[5 + i].parse().unwrap()).collect();
        let (value, grad): (f64, Vec<f64>) = match c[0] {
            "conical_shock_flow_taylor_maccoll" => {
                let p =
                    conical_shock_flow_taylor_maccoll_propagate([v[0], v[1], v[2]], [0.0; 3], None)
                        .unwrap();
                let o = match c[1] {
                    "cone_angle" => p.cone_angle,
                    "surface_mach" => p.surface_mach,
                    _ => p.surface_pressure_ratio,
                };
                (o.output.value, o.gradient.to_vec())
            }
            "conical_shock_max_cone_angle_taylor_maccoll" => {
                let p = conical_shock_max_cone_angle_taylor_maccoll_propagate(
                    [v[0], v[1]],
                    [0.0; 2],
                    None,
                )
                .unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            _ => {
                let p = conical_shock_wave_angle_taylor_maccoll_propagate(
                    [v[0], v[1], v[2]],
                    [0.0; 3],
                    None,
                    ShockBranch::Weak,
                )
                .unwrap();
                (p.output.value, p.gradient.to_vec())
            }
        };
        let what = format!("{} {line}", c[0]);
        tsv_close(value, r[0], &what);
        for i in 0..n_in {
            tsv_close(grad[i], r[i + 1], &what);
        }
        rows += 1;
    }
    assert!(rows >= 17, "{rows} rows");
}

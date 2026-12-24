//! Given / When / Then tests of the uncertain forms of part 4: Rayleigh totals and inverses,
//! reflections, shock polar and vibrational gas. Replays the part 4 rows of
//! `tests/data/uncertain_reference.tsv` (made by `tools/oracle/uncertain_reference.py`).

use ricemath_fluid_compressible::reflection::*;
use ricemath_fluid_compressible::shock_polar::*;
use ricemath_fluid_compressible::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_fluid_compressible::vibrational::*;
use ricemath_fluid_compressible::*;

/// Value, gradient and standard deviation of one output, by key `function` or `function:output`.
type Out = (f64, Vec<f64>, f64);

fn regime(r: &str) -> Regime {
    if r == "super" {
        Regime::Supersonic
    } else {
        Regime::Subsonic
    }
}

fn one<const N: usize>(
    p: Result<uncertain::Propagated<f64, N>, UncertainError>,
) -> Result<Out, UncertainError> {
    let p = p?;
    Ok((p.output.value, p.gradient.to_vec(), p.output.std_dev))
}

fn arr<const N: usize>(x: &[f64]) -> [f64; N] {
    let mut a = [0.0; N];
    a.copy_from_slice(&x[..N]);
    a
}

/// `_propagate` of a function by key.
fn prop(
    key: &str,
    rg: &str,
    v: &[f64],
    s: &[f64],
    c: Option<&[[f64; 3]; 3]>,
) -> Result<Out, UncertainError> {
    let (v2, s2) = (arr::<2>(v), arr::<2>(s));
    Ok(match key {
        "rayleigh_total_temperature_ratio" => {
            one(rayleigh_total_temperature_ratio_propagate(v2, s2, None))?
        }
        "rayleigh_total_pressure_ratio" => {
            one(rayleigh_total_pressure_ratio_propagate(v2, s2, None))?
        }
        "rayleigh_mach_from_total_temperature_ratio" => one(
            rayleigh_mach_from_total_temperature_ratio_propagate(v2, s2, None, regime(rg)),
        )?,
        "rayleigh_mach_from_total_pressure_ratio" => one(
            rayleigh_mach_from_total_pressure_ratio_propagate(v2, s2, None, regime(rg)),
        )?,
        "rayleigh_mach_from_pressure_ratio" => {
            one(rayleigh_mach_from_pressure_ratio_propagate(v2, s2, None))?
        }
        "end_wall_reflected_shock_pressure_ratio" => one(
            end_wall_reflected_shock_pressure_ratio_propagate(v2, s2, None),
        )?,
        "vibrational_gamma" => one(vibrational_gamma_propagate(arr::<3>(v), arr::<3>(s), None))?,
        "vibrational_isentropic_mach" => one(vibrational_isentropic_mach_propagate(
            arr::<4>(v),
            arr::<4>(s),
            None,
        ))?,
        "vibrational_isentropic_pressure_ratio" => one(
            vibrational_isentropic_pressure_ratio_propagate(arr::<4>(v), arr::<4>(s), None),
        )?,
        _ => {
            let (f, o) = key.split_once(':').unwrap();
            let (v3, s3) = (arr::<3>(v), arr::<3>(s));
            match f {
                "shock_polar_velocity" => {
                    let p = shock_polar_velocity_propagate(v3, s3, c)?;
                    one(Ok(if o == "u" { p.u } else { p.v }))?
                }
                "shock_polar_pressure" => {
                    let p = shock_polar_pressure_propagate(v3, s3, c)?;
                    one(Ok(if o == "deflection" {
                        p.deflection
                    } else {
                        p.pressure_ratio
                    }))?
                }
                "oblique_shock_regular_reflection" => {
                    let p =
                        oblique_shock_regular_reflection_propagate(v3, s3, c, ShockBranch::Weak)?;
                    one(Ok(match o {
                        "deflection" => p.deflection,
                        "intermediate_mach" => p.intermediate_mach,
                        "reflected_wave_angle" => p.reflected_wave_angle,
                        "wall_angle" => p.wall_angle,
                        "downstream_mach" => p.downstream_mach,
                        _ => p.pressure_ratio,
                    }))?
                }
                "vibrational_normal_shock" => {
                    let p = vibrational_normal_shock_propagate(arr::<4>(v), arr::<4>(s), None)?;
                    one(Ok(match o {
                        "pressure_ratio" => p.pressure_ratio,
                        "density_ratio" => p.density_ratio,
                        _ => p.temperature_ratio,
                    }))?
                }
                _ => panic!("unknown function {key}"),
            }
        }
    })
}

/// The plain value by key.
fn plain(key: &str, rg: &str, v: &[f64]) -> f64 {
    match key {
        "rayleigh_total_temperature_ratio" => rayleigh_total_temperature_ratio(v[0], v[1]).unwrap(),
        "rayleigh_total_pressure_ratio" => rayleigh_total_pressure_ratio(v[0], v[1]).unwrap(),
        "rayleigh_mach_from_total_temperature_ratio" => {
            rayleigh_mach_from_total_temperature_ratio(v[0], v[1], regime(rg)).unwrap()
        }
        "rayleigh_mach_from_total_pressure_ratio" => {
            rayleigh_mach_from_total_pressure_ratio(v[0], v[1], regime(rg)).unwrap()
        }
        "rayleigh_mach_from_pressure_ratio" => {
            rayleigh_mach_from_pressure_ratio(v[0], v[1]).unwrap()
        }
        "end_wall_reflected_shock_pressure_ratio" => {
            end_wall_reflected_shock_pressure_ratio(v[0], v[1]).unwrap()
        }
        "vibrational_gamma" => vibrational_gamma(v[0], v[1], v[2]).unwrap(),
        "vibrational_isentropic_mach" => {
            vibrational_isentropic_mach(v[0], v[1], v[2], v[3]).unwrap()
        }
        "vibrational_isentropic_pressure_ratio" => {
            vibrational_isentropic_pressure_ratio(v[0], v[1], v[2], v[3]).unwrap()
        }
        _ => {
            let (f, o) = key.split_once(':').unwrap();
            match f {
                "shock_polar_velocity" => {
                    let (a, b) = shock_polar_velocity(v[0], v[1], v[2]).unwrap();
                    if o == "u" { a } else { b }
                }
                "shock_polar_pressure" => {
                    let (a, b) = shock_polar_pressure(v[0], v[1], v[2]).unwrap();
                    if o == "deflection" { a } else { b }
                }
                "oblique_shock_regular_reflection" => {
                    let r = oblique_shock_regular_reflection(v[0], v[1], v[2], ShockBranch::Weak)
                        .unwrap();
                    match o {
                        "deflection" => r.deflection,
                        "intermediate_mach" => r.intermediate_mach,
                        "reflected_wave_angle" => r.reflected_wave_angle,
                        "wall_angle" => r.wall_angle,
                        "downstream_mach" => r.downstream_mach,
                        _ => r.pressure_ratio,
                    }
                }
                _ => {
                    let r = vibrational_normal_shock(v[0], v[1], v[2], v[3]).unwrap();
                    match o {
                        "pressure_ratio" => r.pressure_ratio,
                        "density_ratio" => r.density_ratio,
                        _ => r.temperature_ratio,
                    }
                }
            }
        }
    }
}

fn n_inputs(key: &str) -> usize {
    match key {
        "vibrational_gamma" => 3,
        "vibrational_isentropic_mach" | "vibrational_isentropic_pressure_ratio" => 4,
        k if k.starts_with("vibrational_normal_shock") => 4,
        k if k.starts_with("shock_polar") || k.starts_with("oblique_shock_regular") => 3,
        _ => 2,
    }
}

fn is_part4(name: &str) -> bool {
    name.starts_with("rayleigh_total")
        || name.starts_with("rayleigh_mach_from_total")
        || name == "rayleigh_mach_from_pressure_ratio"
        || name.starts_with("end_wall")
        || name.starts_with("shock_polar")
        || name.starts_with("oblique_shock_regular")
        || name.starts_with("vibrational")
}

fn close(a: f64, b: f64, tol: f64, what: &str) {
    assert!(
        (a - b).abs() <= tol * b.abs() + 1e-13,
        "{what}: {a} vs reference {b}"
    );
}

// Scenario: replay of the mpmath reference (feature: reference derivatives).
#[test]
fn reference_tsv_replay_part4() {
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
        if !is_part4(c[0]) {
            continue;
        }
        let (key, rg) = (c[0], c[1]);
        let n = n_inputs(key);
        let nums: Vec<f64> = c[2..].iter().map(|x| x.parse().unwrap()).collect();
        // Inverse rows hold the Mach number as the "value" after the two inputs.
        let (v, r) = (&nums[..n], &nums[n..]);
        let what = format!("{key} {line}");
        let zero = vec![0.0; n];
        let (value, grad, sd) = prop(key, rg, v, &zero, None).unwrap();
        close(value, r[0], 1e-9, &what);
        for i in 0..n {
            close(grad[i], r[i + 1], 1e-9, &what);
        }
        assert_eq!(value.to_bits(), plain(key, rg, v).to_bits(), "{what}");
        assert_eq!(sd, 0.0, "{what}");
        let u: Vec<f64> = (0..n)
            .map(|i| 1e-5 * (f64::from(u32::try_from(i).unwrap()) + 1.0) * v[i].abs())
            .collect();
        let (_, _, sd) = prop(key, rg, v, &u, None).unwrap();
        let var: f64 = (0..n).map(|i| (r[i + 1] * u[i]).powi(2)).sum();
        close(sd, var.sqrt(), 1e-9, &what);
        rows += 1;
    }
    assert_eq!(rows, 195);
}

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

// Scenario: near_limit for each input with a range.
#[test]
fn near_limit_names_the_input() {
    let w = |r: Result<uncertain::Uncertain<f64>, UncertainError>| {
        r.unwrap().warning.map(|x| (x.kind, x.input))
    };
    let nl = |s| Some((WarningKind::NearLimit, s));
    assert_eq!(
        w(rayleigh_total_pressure_ratio_u(m(1.4, 0.01), m(0.05, 0.05))),
        nl("mach")
    );
    assert_eq!(
        w(rayleigh_total_pressure_ratio_u(m(1.01, 0.01), m(2.0, 0.01))),
        nl("gamma")
    );
    assert_eq!(
        w(rayleigh_total_pressure_ratio_u(m(1.4, 0.01), m(2.0, 0.01))),
        None
    );
    assert_eq!(
        w(end_wall_reflected_shock_pressure_ratio_u(
            m(1.4, 0.01),
            m(1.01, 0.01)
        )),
        nl("incident_mach")
    );
    assert_eq!(
        w(end_wall_reflected_shock_pressure_ratio_u(
            m(1.005, 0.01),
            m(2.0, 0.01)
        )),
        nl("gamma")
    );
}

// Scenario: near_limit for the inverse Rayleigh and vibrational inputs.
#[test]
fn near_limit_names_the_input_of_inverses() {
    let w = |r: Result<uncertain::Uncertain<f64>, UncertainError>| {
        r.unwrap().warning.map(|x| (x.kind, x.input))
    };
    let nl = |s| Some((WarningKind::NearLimit, s));
    assert_eq!(
        w(rayleigh_mach_from_pressure_ratio_u(
            m(1.4, 0.01),
            m(2.39, 0.01)
        )),
        nl("ratio")
    );
    assert_eq!(
        w(rayleigh_mach_from_pressure_ratio_u(
            m(1.005, 0.004),
            m(0.5, 0.001)
        )),
        nl("gamma")
    );
    assert_eq!(
        w(rayleigh_mach_from_total_temperature_ratio_u(
            m(1.4, 0.01),
            m(0.99, 0.01),
            Regime::Subsonic
        )),
        nl("ratio")
    );
    assert_eq!(
        w(rayleigh_mach_from_total_pressure_ratio_u(
            m(1.4, 0.01),
            m(1.01, 0.01),
            Regime::Supersonic
        )),
        nl("ratio")
    );
    assert_eq!(
        w(vibrational_gamma_u(
            m(1.4, 0.01),
            m(3000.0, 2000.0),
            m(300.0, 1.0)
        )),
        nl("theta_v")
    );
    assert_eq!(
        w(vibrational_gamma_u(
            m(1.4, 0.01),
            m(3000.0, 1.0),
            m(300.0, 200.0)
        )),
        nl("temperature")
    );
    assert_eq!(
        w(vibrational_isentropic_pressure_ratio_u(
            m(1.4, 0.01),
            m(3000.0, 1.0),
            m(310.0, 5.0),
            m(300.0, 5.0)
        )),
        nl("temperature")
    );
}

// Scenario: near_limit for the shock polar, reflection and vibrational shock inputs.
#[test]
fn near_limit_names_the_input_of_shocks() {
    let r = shock_polar_pressure_u(m(1.4, 0.01), m(1.01, 0.02), m(1.5, 0.01)).unwrap();
    assert_eq!(
        r.pressure_ratio.unwrap().warning.map(|x| x.input),
        Some("mach")
    );
    let mu = (1.0_f64 / 2.0).asin();
    let r = shock_polar_velocity_u(m(1.4, 0.01), m(2.0, 0.01), m(mu + 0.01, 0.01)).unwrap();
    assert_eq!(r.u.unwrap().warning.map(|x| x.input), Some("beta"));
    let r = shock_polar_velocity_u(m(1.4, 0.01), m(2.0, 0.01), m(1.55, 0.02)).unwrap();
    assert_eq!(r.v.unwrap().warning.map(|x| x.input), Some("beta"));
    let r = oblique_shock_regular_reflection_u(
        m(1.4, 0.01),
        m(3.0, 0.01),
        m(1.5, 0.1),
        ShockBranch::Weak,
    );
    assert!(r.is_err() || r.unwrap().pressure_ratio.is_ok());
    let r = vibrational_normal_shock_u(m(1.4, 0.01), m(3000.0, 1.0), m(1.01, 0.01), m(300.0, 1.0))
        .unwrap();
    assert_eq!(
        r.density_ratio.unwrap().warning.map(|x| x.input),
        Some("mach")
    );
}

// Scenario: the value of `_u` has the bits of the plain result; exact inputs give std_dev 0.
#[test]
fn u_forms_match_plain_bits() {
    let r = rayleigh_total_temperature_ratio_u(m(1.4, 0.0), m(2.0, 0.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        rayleigh_total_temperature_ratio(1.4_f64, 2.0)
            .unwrap()
            .to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
    let r = vibrational_normal_shock_u(m(1.4, 0.0), m(3000.0, 0.0), m(3.0, 0.0), m(300.0, 0.0))
        .unwrap();
    let p = vibrational_normal_shock(1.4_f64, 3000.0, 3.0, 300.0).unwrap();
    assert_eq!(
        r.pressure_ratio.unwrap().value.to_bits(),
        p.pressure_ratio.to_bits()
    );
    assert_eq!(r.density_ratio.unwrap().std_dev, 0.0);
    // f32 forms round once at the end.
    let r32 = rayleigh_total_pressure_ratio_u(m32(1.4, 0.01), m32(2.0, 0.01)).unwrap();
    assert_eq!(
        r32.value.to_bits(),
        rayleigh_total_pressure_ratio(1.4_f32, 2.0)
            .unwrap()
            .to_bits()
    );
    let r64 = rayleigh_total_pressure_ratio_u(m(1.4, 0.01), m(2.0, 0.01)).unwrap();
    assert!((f64::from(r32.std_dev) - r64.std_dev).abs() <= 1e-6 * r64.std_dev);
}

fn m32(v: f32, s: f32) -> Measured<f32> {
    Measured::new(v, s).unwrap()
}

// Scenario: errors for a bad standard deviation and a bad correlation matrix.
#[test]
fn bad_inputs_are_errors() {
    assert!(matches!(
        end_wall_reflected_shock_pressure_ratio_propagate([1.4, 2.0], [-1.0, 0.0], None),
        Err(UncertainError::BadStdDev { .. })
    ));
    assert!(matches!(
        shock_polar_pressure_propagate([1.4, 2.0, 1.0], [0.0, f64::NAN, 0.0], None),
        Err(UncertainError::BadStdDev { .. })
    ));
    let bad = [[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(matches!(
        shock_polar_pressure_propagate([1.4, 2.0, 1.0], [0.1; 3], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(matches!(
        rayleigh_total_pressure_ratio_u(m(1.4, 0.01), m(-1.0, 0.0)),
        Err(UncertainError::Plain(_))
    ));
}

// Scenario: the end of a range with an infinite slope.
#[test]
fn no_slope_points() {
    // Ratio 1: all exact gives the plain value with 0; a ratio with a standard deviation is unavailable.
    let r =
        rayleigh_mach_from_total_temperature_ratio_u(m(1.4, 0.01), m(1.0, 0.0), Regime::Supersonic)
            .unwrap();
    assert_eq!((r.value, r.std_dev), (1.0, 0.0));
    let e = rayleigh_mach_from_total_temperature_ratio_u(
        m(1.4, 0.01),
        m(1.0, 0.001),
        Regime::Supersonic,
    );
    assert!(matches!(e, Err(UncertainError::Unavailable(u)) if u.reason.contains("ratio")));
    assert!(matches!(
        rayleigh_mach_from_total_temperature_ratio_propagate(
            [1.4, 1.0],
            [0.0, 0.0],
            None,
            Regime::Supersonic
        ),
        Err(UncertainError::Unavailable(_))
    ));
    // Equal temperatures: the Mach number is 0 with an infinite slope.
    let r =
        vibrational_isentropic_mach_u(m(1.4, 0.0), m(3000.0, 0.0), m(300.0, 0.0), m(300.0, 0.0))
            .unwrap();
    assert_eq!((r.value, r.std_dev), (0.0, 0.0));
    let e =
        vibrational_isentropic_mach_u(m(1.4, 0.0), m(3000.0, 0.0), m(300.0, 1.0), m(300.0, 0.0));
    assert!(
        matches!(e, Err(UncertainError::Unavailable(u)) if u.reason.contains("total_temperature"))
    );
    // An exact input with no finite slope is not used by `_u`; a standard deviation on theta_v alone is fine.
    let r =
        vibrational_isentropic_mach_u(m(1.4, 0.0), m(3000.0, 10.0), m(300.0, 0.0), m(300.0, 0.0))
            .unwrap();
    assert_eq!(r.std_dev, 0.0);
    assert!(
        vibrational_isentropic_mach_propagate([1.4, 3000.0, 300.0, 300.0], [0.0; 4], None).is_err()
    );
}

// Scenario: the seam of the total temperature ratio at Mach 1 is a corner (step 0).
#[test]
fn seam_at_mach_one_is_a_corner() {
    for (g, mach) in [(1.4, 1.0), (1.4, 1.02), (1.2, 0.99)] {
        let r = rayleigh_total_temperature_ratio_u(m(g, 0.01), m(mach, 0.02)).unwrap();
        assert_eq!(r.warning.map(|x| x.input), Some("mach"));
        // The value does not step at the seam, so the standard deviation is the linear one. At
        // Mach 1 itself the ratio has a smooth maximum: both slopes are 0 and the linear
        // standard deviation is 0 (a Monte Carlo run shows only the second-order spread).
        let lin =
            rayleigh_total_temperature_ratio_propagate([g, mach], [0.01, 0.02], None).unwrap();
        assert_eq!(r.std_dev.to_bits(), lin.output.std_dev.to_bits());
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.next(), self.next());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// Fixed-seed Monte Carlo standard deviation through a plain function; `rho` links input 0 and 1.
fn monte_carlo(f: impl Fn(&[f64]) -> f64, v: &[f64], s: &[f64], rho: Option<f64>) -> f64 {
    let mut rng = Rng(12345);
    let n = 20000;
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..n {
        let z: Vec<f64> = (0..v.len()).map(|_| rng.normal()).collect();
        let mut x: Vec<f64> = (0..v.len()).map(|i| v[i] + s[i] * z[i]).collect();
        if let Some(r) = rho {
            x[1] = v[1] + s[1] * (r * z[0] + (1.0 - r * r).sqrt() * z[1]);
        }
        let y = f(&x);
        sum += y;
        sq += y * y;
    }
    let mean = sum / f64::from(n);
    (sq / f64::from(n) - mean * mean).sqrt()
}

// Scenario: fixed-seed Monte Carlo agrees with the linear standard deviation (5 functions, one linked).
#[test]
fn monte_carlo_agrees() {
    let check = |lin: f64, mc: f64, what: &str| {
        assert!((lin - mc).abs() <= 0.03 * mc, "{what}: {lin} vs {mc}");
    };
    let (v, s) = ([1.4, 2.0], [0.002, 0.01]);
    let l = rayleigh_total_pressure_ratio_u(m(v[0], s[0]), m(v[1], s[1]))
        .unwrap()
        .std_dev;
    check(
        l,
        monte_carlo(
            |x| rayleigh_total_pressure_ratio(x[0], x[1]).unwrap(),
            &v,
            &s,
            None,
        ),
        "pt",
    );
    let (v, s) = ([1.4, 3.0], [0.002, 0.01]);
    let l = end_wall_reflected_shock_pressure_ratio_u(m(v[0], s[0]), m(v[1], s[1]))
        .unwrap()
        .std_dev;
    check(
        l,
        monte_carlo(
            |x| end_wall_reflected_shock_pressure_ratio(x[0], x[1]).unwrap(),
            &v,
            &s,
            None,
        ),
        "end wall",
    );
    let (v, s) = ([1.4, 0.5], [0.002, 0.002]);
    let l = rayleigh_mach_from_pressure_ratio_u(m(v[0], s[0]), m(v[1], s[1]))
        .unwrap()
        .std_dev;
    check(
        l,
        monte_carlo(
            |x| rayleigh_mach_from_pressure_ratio(x[0], x[1]).unwrap(),
            &v,
            &s,
            None,
        ),
        "inverse",
    );
    let (v, s) = ([1.4, 3000.0, 300.0], [0.01, 5.0, 2.0]);
    let l = vibrational_gamma_u(m(v[0], s[0]), m(v[1], s[1]), m(v[2], s[2]))
        .unwrap()
        .std_dev;
    check(
        l,
        monte_carlo(
            |x| vibrational_gamma(x[0], x[1], x[2]).unwrap(),
            &v,
            &s,
            None,
        ),
        "vib gamma",
    );
    // Linked inputs: gamma and mach with correlation 0.8.
    let (v, s) = ([1.4, 3.0, 0.65], [0.02, 0.05, 0.002]);
    let c = [[1.0, 0.8, 0.0], [0.8, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let p = oblique_shock_regular_reflection_propagate(v, s, Some(&c), ShockBranch::Weak).unwrap();
    let mc = monte_carlo(
        |x| {
            oblique_shock_regular_reflection(x[0], x[1], x[2], ShockBranch::Weak)
                .unwrap()
                .pressure_ratio
        },
        &v,
        &s,
        Some(0.8),
    );
    check(p.pressure_ratio.output.std_dev, mc, "reflection linked");
}

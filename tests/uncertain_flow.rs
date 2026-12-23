//! Given / When / Then tests of the uncertain forms of part 3: Rayleigh ratios and Prandtl-Meyer
//! functions. Replays the part 3 rows of `tests/data/uncertain_reference.tsv` (made by
//! `tools/oracle/uncertain_reference.py` with mpmath at 50 digits).

use ricemath_fluid_compressible::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_fluid_compressible::*;

const NAMES: [&str; 13] = [
    "rayleigh_pressure_ratio",
    "rayleigh_temperature_ratio",
    "rayleigh_density_ratio",
    "rayleigh_velocity_ratio",
    "prandtl_meyer_angle",
    "prandtl_meyer_max_angle",
    "prandtl_meyer_mach",
    "expansion_fan_mach",
    "mach_angle",
    "oblique_shock_max_deflection_wave_angle",
    "oblique_shock_sonic_wave_angle",
    "oblique_shock_sonic_deflection",
    "oblique_shock_wave_angle",
];

/// Value and full gradient of a function by name, from `_propagate`.
fn prop(
    name: &str,
    regime: &str,
    v: &[f64],
    s: &[f64],
) -> Result<(f64, Vec<f64>, f64), UncertainError> {
    macro_rules! two {
        ($f:ident) => {{
            let p = $f([v[0], v[1]], [s[0], s[1]], None)?;
            (p.output.value, p.gradient.to_vec(), p.output.std_dev)
        }};
    }
    Ok(match name {
        "oblique_shock_max_deflection_wave_angle" => {
            two!(oblique_shock_max_deflection_wave_angle_propagate)
        }
        "oblique_shock_sonic_wave_angle" => two!(oblique_shock_sonic_wave_angle_propagate),
        "oblique_shock_sonic_deflection" => two!(oblique_shock_sonic_deflection_propagate),
        "oblique_shock_wave_angle" => {
            let p = oblique_shock_wave_angle_propagate(
                [v[0], v[1], v[2]],
                [s[0], s[1], s[2]],
                None,
                branch(regime),
            )?;
            (p.output.value, p.gradient.to_vec(), p.output.std_dev)
        }
        "rayleigh_pressure_ratio" => two!(rayleigh_pressure_ratio_propagate),
        "rayleigh_temperature_ratio" => two!(rayleigh_temperature_ratio_propagate),
        "rayleigh_density_ratio" => two!(rayleigh_density_ratio_propagate),
        "rayleigh_velocity_ratio" => two!(rayleigh_velocity_ratio_propagate),
        "prandtl_meyer_angle" => two!(prandtl_meyer_angle_propagate),
        "prandtl_meyer_mach" => two!(prandtl_meyer_mach_propagate),
        "prandtl_meyer_max_angle" => {
            let p = prandtl_meyer_max_angle_propagate([v[0]], [s[0]], None)?;
            (p.output.value, p.gradient.to_vec(), p.output.std_dev)
        }
        "mach_angle" => {
            let p = mach_angle_propagate([v[0]], [s[0]], None)?;
            (p.output.value, p.gradient.to_vec(), p.output.std_dev)
        }
        "expansion_fan_mach" => {
            let p = expansion_fan_mach_propagate([v[0], v[1], v[2]], [s[0], s[1], s[2]], None)?;
            (p.output.value, p.gradient.to_vec(), p.output.std_dev)
        }
        _ => panic!("unknown function {name}"),
    })
}

fn branch(regime: &str) -> ShockBranch {
    if regime == "strong" {
        ShockBranch::Strong
    } else {
        ShockBranch::Weak
    }
}

fn plain(name: &str, regime: &str, v: &[f64]) -> Result<f64, Error> {
    match name {
        "rayleigh_pressure_ratio" => rayleigh_pressure_ratio(v[0], v[1]),
        "rayleigh_temperature_ratio" => rayleigh_temperature_ratio(v[0], v[1]),
        "rayleigh_density_ratio" => rayleigh_density_ratio(v[0], v[1]),
        "rayleigh_velocity_ratio" => rayleigh_velocity_ratio(v[0], v[1]),
        "prandtl_meyer_angle" => prandtl_meyer_angle(v[0], v[1]),
        "prandtl_meyer_mach" => prandtl_meyer_mach(v[0], v[1]),
        "prandtl_meyer_max_angle" => prandtl_meyer_max_angle(v[0]),
        "mach_angle" => mach_angle(v[0]),
        "oblique_shock_max_deflection_wave_angle" => {
            oblique_shock_max_deflection_wave_angle(v[0], v[1])
        }
        "oblique_shock_sonic_wave_angle" => oblique_shock_sonic_wave_angle(v[0], v[1]),
        "oblique_shock_sonic_deflection" => oblique_shock_sonic_deflection(v[0], v[1]),
        "oblique_shock_wave_angle" => oblique_shock_wave_angle(v[0], v[1], v[2], branch(regime)),
        "expansion_fan_mach" => expansion_fan_mach(v[0], v[1], v[2]),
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
fn reference_tsv_replay_part3() {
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
        if !NAMES.contains(&c[0]) {
            continue;
        }
        let name = c[0];
        let n_in = c[2..5].iter().filter(|x| !x.is_empty()).count();
        let v: Vec<f64> = (0..n_in).map(|i| c[2 + i].parse().unwrap()).collect();
        let r: Vec<f64> = (0..=n_in).map(|i| c[5 + i].parse().unwrap()).collect();
        let what = format!("{name} {line}");
        let zero = vec![0.0; n_in];
        let (value, grad, sd) = prop(name, c[1], &v, &zero).unwrap();
        close(value, r[0], &what);
        for i in 0..n_in {
            close(grad[i], r[i + 1], &what);
        }
        assert_eq!(
            value.to_bits(),
            plain(name, c[1], &v).unwrap().to_bits(),
            "{what}"
        );
        assert_eq!(sd, 0.0, "{what}");
        let u: Vec<f64> = (0..n_in)
            .map(|i| 1e-4 * f64::from(u32::try_from(i).unwrap() + 1))
            .collect();
        let (_, _, sd) = prop(name, c[1], &v, &u).unwrap();
        let var: f64 = (0..n_in).map(|i| (r[i + 1] * u[i]).powi(2)).sum();
        close(sd, var.sqrt(), &what);
        rows += 1;
    }
    assert_eq!(rows, 118);
}

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 43).unwrap_or(0)) * 2_097_152.0
            + f64::from(u32::try_from((self.0 >> 22) & 0x1F_FFFF).unwrap_or(0))
            + 0.5)
            / 4_398_046_511_104.0
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * self.unit().ln()).sqrt() * (2.0 * core::f64::consts::PI * self.unit()).cos()
    }
}

/// Standard deviation of `f(a, b)` over a fixed-seed sample with correlation `rho`.
fn mc_std(f: impl Fn(f64, f64) -> Result<f64, Error>, v: [f64; 2], s: [f64; 2], rho: f64) -> f64 {
    let mut rng = Rng(12345);
    let (mut sum, mut sq, mut n) = (0.0, 0.0, 0.0);
    for _ in 0..20_000 {
        let (z1, z2) = (rng.normal(), rng.normal());
        let a = v[0] + s[0] * z1;
        let b = v[1] + s[1] * (rho * z1 + (1.0 - rho * rho).sqrt() * z2);
        if let Ok(y) = f(a, b) {
            sum += y;
            sq += y * y;
            n += 1.0;
        }
    }
    let mean = sum / n;
    ((sq / n - mean * mean) * n / (n - 1.0)).sqrt()
}

// Scenario: fixed-seed Monte Carlo, one run with correlated inputs.
#[test]
fn monte_carlo_agrees() {
    let cases: [(&str, [f64; 2], [f64; 2], f64); 5] = [
        ("rayleigh_pressure_ratio", [1.4, 2.0], [0.01, 0.05], 0.0),
        ("rayleigh_temperature_ratio", [1.4, 0.5], [0.01, 0.02], 0.6),
        ("prandtl_meyer_angle", [1.4, 2.0], [0.01, 0.03], -0.5),
        ("prandtl_meyer_mach", [1.4, 0.5], [0.01, 0.01], 0.0),
        ("rayleigh_velocity_ratio", [1.3, 1.5], [0.02, 0.03], 0.3),
    ];
    for (name, v, s, rho) in cases {
        let r = [[1.0, rho], [rho, 1.0]];
        let sd = match name {
            "rayleigh_pressure_ratio" => rayleigh_pressure_ratio_propagate(v, s, Some(&r)),
            "rayleigh_temperature_ratio" => rayleigh_temperature_ratio_propagate(v, s, Some(&r)),
            "rayleigh_velocity_ratio" => rayleigh_velocity_ratio_propagate(v, s, Some(&r)),
            "prandtl_meyer_angle" => prandtl_meyer_angle_propagate(v, s, Some(&r)),
            _ => prandtl_meyer_mach_propagate(v, s, Some(&r)),
        }
        .unwrap()
        .output
        .std_dev;
        let mc = mc_std(|a, b| plain(name, "", &[a, b]), v, s, rho);
        assert!(
            (sd / mc - 1.0).abs() < 0.03,
            "{name}: {sd} vs Monte Carlo {mc}"
        );
    }
}

// Scenario: the value of the _u form has the bits of the plain result.
#[test]
fn u_forms_keep_plain_bits() {
    let g = Measured::new(1.3_f64, 0.01).unwrap();
    let m = Measured::new(1.7_f64, 0.02).unwrap();
    assert_eq!(
        rayleigh_density_ratio_u(g, m).unwrap().value.to_bits(),
        rayleigh_density_ratio(1.3_f64, 1.7_f64).unwrap().to_bits()
    );
    assert_eq!(
        prandtl_meyer_angle_u(g, m).unwrap().value.to_bits(),
        prandtl_meyer_angle(1.3_f64, 1.7_f64).unwrap().to_bits()
    );
    assert_eq!(
        mach_angle_u(m).unwrap().value.to_bits(),
        mach_angle(1.7_f64).unwrap().to_bits()
    );
    assert_eq!(
        prandtl_meyer_max_angle_u(g).unwrap().value.to_bits(),
        prandtl_meyer_max_angle(1.3_f64).unwrap().to_bits()
    );
    let nu = Measured::new(0.3_f64, 0.01).unwrap();
    assert_eq!(
        prandtl_meyer_mach_u(g, nu).unwrap().value.to_bits(),
        prandtl_meyer_mach(1.3_f64, 0.3_f64).unwrap().to_bits()
    );
    let t = Measured::new(0.1_f64, 0.01).unwrap();
    assert_eq!(
        expansion_fan_mach_u(g, m, t).unwrap().value.to_bits(),
        expansion_fan_mach(1.3_f64, 1.7_f64, 0.1_f64)
            .unwrap()
            .to_bits()
    );
}

// Scenario: near a limit the result has the near_limit warning that names the input.
#[test]
fn near_limit_names_the_input() {
    let g = Measured::new(1.4_f64, 0.0).unwrap();
    let m = Measured::new(0.05_f64, 0.04).unwrap();
    let r = rayleigh_pressure_ratio_u(g, m).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "mach"));
    let g = Measured::new(1.01_f64, 0.01).unwrap();
    let w = prandtl_meyer_max_angle_u(g).unwrap().warning.unwrap();
    assert_eq!(w.input, "gamma");
    let m = Measured::new(1.01_f64, 0.01).unwrap();
    assert_eq!(mach_angle_u(m).unwrap().warning.unwrap().input, "mach");
    let nu = Measured::new(0.01_f64, 0.01).unwrap();
    let g = Measured::exact(1.4_f64);
    assert_eq!(
        prandtl_meyer_mach_u(g, nu).unwrap().warning.unwrap().input,
        "nu"
    );
    let t = Measured::new(0.01_f64, 0.01).unwrap();
    let m = Measured::exact(1.5_f64);
    assert_eq!(
        expansion_fan_mach_u(g, m, t)
            .unwrap()
            .warning
            .unwrap()
            .input,
        "turn"
    );
}

// Scenario: the seam of the angle formula is a corner when its step is small, a jump otherwise.
#[test]
fn angle_seam_corner_and_jump() {
    let seam = 1.25_f64.sqrt();
    let g = Measured::new(1.4_f64, 0.01).unwrap();
    // Corner, with linked inputs and a Monte Carlo check.
    let m = Measured::new(seam, 1e-3).unwrap();
    let r = prandtl_meyer_angle_u(g, m).unwrap();
    assert_eq!(r.warning.unwrap().input, "mach");
    let p =
        prandtl_meyer_angle_propagate([1.4, seam], [0.01, 1e-3], Some(&[[1.0, 0.7], [0.7, 1.0]]))
            .unwrap();
    let mc = mc_std(prandtl_meyer_angle, [1.4, seam], [0.01, 1e-3], 0.7);
    assert!(
        p.output.std_dev >= 0.99 * mc,
        "{} vs {mc}",
        p.output.std_dev
    );
    // Jump: in f32 the step of the value is larger than 0.01 u, so the output is unavailable.
    let m = Measured::new(1.118_034_f32, 1e-6_f32).unwrap();
    assert!(matches!(
        prandtl_meyer_angle_u(Measured::exact(1.4_f32), m),
        Err(UncertainError::Unavailable(_))
    ));
    // The inverse and the fan have the same seam.
    let nu = prandtl_meyer_angle(1.4, seam).unwrap();
    let r = prandtl_meyer_mach_u(g, Measured::new(nu, 1e-3).unwrap()).unwrap();
    assert!(r.warning.is_some());
    let r = expansion_fan_mach_u(
        g,
        Measured::new(seam, 1e-3).unwrap(),
        Measured::new(0.1, 1e-3).unwrap(),
    )
    .unwrap();
    assert!(r.warning.is_some());
}

// Scenario: where the slope is infinite, an uncertain input gives no value; exact inputs do.
#[test]
fn infinite_slope_edges() {
    let one = Measured::new(1.0_f64, 0.01).unwrap();
    assert!(matches!(
        mach_angle_u(one),
        Err(UncertainError::Unavailable(_))
    ));
    let exact = mach_angle_u(Measured::exact(1.0_f64)).unwrap();
    assert_eq!(
        (exact.std_dev, exact.value),
        (0.0, mach_angle(1.0).unwrap())
    );
    assert!(matches!(
        mach_angle_propagate([1.0_f64], [0.0], None),
        Err(UncertainError::Unavailable(_))
    ));
    let g = Measured::new(1.4_f64, 0.01).unwrap();
    let nu0 = Measured::new(0.0_f64, 0.01).unwrap();
    assert!(matches!(
        prandtl_meyer_mach_u(g, nu0),
        Err(UncertainError::Unavailable(_))
    ));
    // Only gamma uncertain at nu = 0: the Mach number stays 1 for every gamma.
    let r = prandtl_meyer_mach_u(g, Measured::exact(0.0)).unwrap();
    assert_eq!((r.value, r.std_dev), (1.0, 0.0));
    let r = rayleigh_velocity_ratio_u(g, Measured::exact(0.0)).unwrap();
    assert_eq!(r.value, 0.0);
}

// Scenario: errors of the plain call and of the standard deviation.
#[test]
fn errors_are_reported() {
    let g = Measured::exact(1.4_f64);
    assert!(matches!(
        rayleigh_density_ratio_u(g, Measured::exact(0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        mach_angle_propagate([0.5_f64], [0.0], None),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        rayleigh_pressure_ratio_propagate([1.4_f64, 2.0], [-1.0, 0.0], None),
        Err(UncertainError::BadStdDev { input: "gamma" })
    ));
    assert!(matches!(
        rayleigh_pressure_ratio_propagate(
            [1.4_f64, 2.0],
            [0.0, 0.0],
            Some(&[[1.0, 0.5], [0.4, 1.0]])
        ),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

// Scenario: oblique shock critical angles and wave angle (bits, Mach 1 edge, near_limit, Monte Carlo).
#[test]
fn oblique_forms_edges_and_monte_carlo() {
    let g = Measured::new(1.4_f64, 0.01).unwrap();
    let m = Measured::new(2.0_f64, 0.02).unwrap();
    assert_eq!(
        oblique_shock_sonic_wave_angle_u(g, m)
            .unwrap()
            .value
            .to_bits(),
        oblique_shock_sonic_wave_angle(1.4_f64, 2.0_f64)
            .unwrap()
            .to_bits()
    );
    assert_eq!(
        oblique_shock_sonic_deflection_u(g, m)
            .unwrap()
            .value
            .to_bits(),
        oblique_shock_sonic_deflection(1.4_f64, 2.0_f64)
            .unwrap()
            .to_bits()
    );
    // At Mach 1 the slope in Mach of a wave angle is infinite.
    let one = Measured::new(1.0_f64, 0.01).unwrap();
    assert!(matches!(
        oblique_shock_max_deflection_wave_angle_u(g, one),
        Err(UncertainError::Unavailable(_))
    ));
    // The slope of an exact input is not used: only gamma is uncertain, and its slope is 0.
    let only_gamma = oblique_shock_sonic_wave_angle_u(g, Measured::exact(1.0)).unwrap();
    assert_eq!(only_gamma.std_dev, 0.0);
    assert!(matches!(
        oblique_shock_sonic_wave_angle_propagate([1.4_f64, 1.0], [0.0, 0.0], None),
        Err(UncertainError::Unavailable(_))
    ));
    let all =
        oblique_shock_sonic_wave_angle_u(Measured::exact(1.4_f64), Measured::exact(1.0)).unwrap();
    assert_eq!(all.std_dev, 0.0);
    // The deflection range ends at the largest attached deflection.
    let near = Measured::new(0.38_f64, 0.02).unwrap();
    let w = oblique_shock_wave_angle_u(g, m, near, ShockBranch::Weak)
        .unwrap()
        .warning
        .unwrap();
    assert_eq!(w.input, "theta");
    // Monte Carlo of the wave angle, with correlated gamma and Mach.
    let f = |a: f64, b: f64| oblique_shock_wave_angle(a, b, 0.2, ShockBranch::Strong);
    let r = [[1.0, 0.5], [0.5, 1.0]];
    let p = oblique_shock_wave_angle_propagate(
        [1.4, 3.0, 0.2],
        [0.02, 0.03, 0.0],
        Some(&[[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]]),
        ShockBranch::Strong,
    )
    .unwrap();
    let _ = r;
    let mc = mc_std(f, [1.4, 3.0], [0.02, 0.03], 0.5);
    assert!(
        (p.output.std_dev / mc - 1.0).abs() < 0.03,
        "{} vs {mc}",
        p.output.std_dev
    );
}

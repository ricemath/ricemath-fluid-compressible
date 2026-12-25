//! Nozzle-flow replays of `tests/data/nozzle_reference.tsv` (made by `tools/oracle/gen_nozzle.py`,
//! mpmath, 30 digits, no shared code with the crate) and invalid-input tests.
use ricemath_fluid_compressible::Error;
use ricemath_fluid_compressible::nozzle::*;
use ricemath_fluid_compressible::uncertain::Measured;

const DATA: &str = include_str!("data/nozzle_reference.tsv");

fn close(got: f64, want: f64, tol: f64, what: &str) {
    assert!(
        (got - want).abs() <= tol * want.abs().max(1e-300),
        "{what}: got {got}, want {want}"
    );
}

fn code_index(v: f64) -> usize {
    format!("{v:.0}").parse().unwrap()
}

fn rows(name: &str) -> Vec<Vec<f64>> {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut f = l.split('\t');
            (f.next() == Some(name)).then(|| f.map(|x| x.parse().unwrap()).collect())
        })
        .collect()
}

#[test]
fn reference_row_count() {
    assert!(DATA.lines().filter(|l| !l.starts_with('#')).count() >= 80);
}

#[test]
fn parameters_and_critical_ratio() {
    for r in rows("critical") {
        close(
            critical_pressure_ratio(r[0]).unwrap(),
            r[1],
            1e-11,
            "critical",
        );
    }
    for r in rows("choked_param") {
        close(choked_flow_parameter(r[0]).unwrap(), r[1], 1e-11, "choked");
    }
    for r in rows("param") {
        close(
            mass_flow_parameter(r[0], r[1]).unwrap(),
            r[2],
            1e-11,
            "param",
        );
    }
}

#[test]
fn pressure_ratios_and_thrust_coefficient() {
    for r in rows("ratios") {
        let (r1, r2, r3) = nozzle_pressure_ratios(r[1], r[0]).unwrap();
        let tol = if r[1] < 1.01 { 1e-8 } else { 1e-11 };
        close(r1, r[2], tol, "r1");
        close(r2, r[3], tol, "r2");
        close(r3, r[4], tol, "r3");
    }
    for r in rows("cf") {
        let tol = if r[1] < 1.01 { 1e-8 } else { 1e-11 };
        close(
            thrust_coefficient(r[1], r[2], r[0]).unwrap(),
            r[3],
            tol,
            "cf",
        );
    }
}

#[test]
fn regimes() {
    let all = [
        NozzleRegime::Subsonic,
        NozzleRegime::ShockInside,
        NozzleRegime::Overexpanded,
        NozzleRegime::Design,
        NozzleRegime::Underexpanded,
    ];
    for r in rows("regime") {
        assert_eq!(
            nozzle_regime(r[1], r[2], r[0]).unwrap(),
            all[code_index(r[3])]
        );
    }
}

#[test]
fn shock_location() {
    for r in rows("shock") {
        let (ms, a_s, me, pt) = nozzle_shock_location(r[1], r[2], r[0]).unwrap();
        let tol = if r[1] < 1.01 { 1e-7 } else { 1e-10 };
        close(ms, r[3], tol, "shock mach");
        close(a_s, r[4], tol, "shock area ratio");
        close(me, r[5], tol, "exit mach");
        close(pt, r[6], tol, "total pressure ratio");
    }
    // not ShockInside
    assert!(matches!(
        nozzle_shock_location(2.0, 0.95, 1.4),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        nozzle_shock_location(2.0, 0.05, 1.4),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn flows_and_velocities() {
    for r in rows("choked_mdot") {
        close(
            choked_mass_flow(r[0], r[1], r[2], r[3], r[4]).unwrap(),
            r[5],
            1e-11,
            "mdot",
        );
        close(
            throat_area_for_mass_flow(r[5], r[1], r[2], r[3], r[4]).unwrap(),
            r[0],
            1e-11,
            "area",
        );
    }
    for r in rows("discharge") {
        let (m, choked) = discharge_mass_flow(r[0], r[1], r[2], r[3], r[4], r[5], r[6]).unwrap();
        close(m, r[7], 1e-11, "discharge");
        assert_eq!(choked, code_index(r[8]) == 1);
    }
    for r in rows("cstar") {
        close(
            characteristic_velocity(r[0], r[1], r[2]).unwrap(),
            r[3],
            1e-11,
            "c*",
        );
    }
    for r in rows("isp") {
        close(specific_impulse(r[0], r[1]).unwrap(), r[2], 1e-11, "isp");
    }
    close(thrust(0.001, 1e6, 1.5).unwrap(), 1500.0, 1e-15, "thrust");
}

fn name<T>(e: &Result<T, Error>) -> &'static str {
    match *e {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    }
}

#[test]
fn invalid_inputs() {
    assert_eq!(name(&critical_pressure_ratio(1.0_f64)), "gamma");
    assert_eq!(name(&mass_flow_parameter(1.4_f64, -1.0)), "mach");
    assert_eq!(
        name(&mass_flow(0.0_f64, 1.0, 1e6, 300.0, 1.4, 287.0)),
        "area"
    );
    assert_eq!(
        name(&mass_flow(1.0_f64, 1.0, -1.0, 300.0, 1.4, 287.0)),
        "p0"
    );
    assert_eq!(name(&mass_flow(1.0_f64, 1.0, 1e6, 0.0, 1.4, 287.0)), "t0");
    assert_eq!(name(&mass_flow(1.0_f64, 1.0, 1e6, 300.0, 1.4, 0.0)), "r");
    assert_eq!(
        name(&choked_mass_flow(1.0_f64, 1e6, 300.0, 0.9, 287.0)),
        "gamma"
    );
    assert_eq!(
        name(&throat_area_for_mass_flow(0.0_f64, 1e6, 300.0, 1.4, 287.0)),
        "mdot"
    );
    assert_eq!(
        name(&discharge_mass_flow(
            1.0_f64, 1e6, 300.0, 2e6, 1.4, 287.0, 1.0
        )),
        "back_pressure"
    );
    assert_eq!(
        name(&discharge_mass_flow(
            1.0_f64, 1e6, 300.0, 0.0, 1.4, 287.0, 1.0
        )),
        "back_pressure"
    );
    assert_eq!(
        name(&discharge_mass_flow(
            1.0_f64, 1e6, 300.0, 5e5, 1.4, 287.0, 0.0
        )),
        "discharge_coefficient"
    );
    assert_eq!(name(&nozzle_pressure_ratios(0.5_f64, 1.4)), "area_ratio");
    assert_eq!(
        name(&nozzle_regime(2.0_f64, 1.5, 1.4)),
        "back_pressure_ratio"
    );
    assert_eq!(name(&nozzle_regime(2.0_f64, 0.5, 1.0)), "gamma");
    assert_eq!(
        name(&thrust_coefficient(2.0_f64, -0.1, 1.4)),
        "ambient_pressure_ratio"
    );
    assert_eq!(name(&thrust(1.0_f64, 0.0, 1.0)), "p0");
    assert_eq!(name(&characteristic_velocity(0.0_f64, 1.4, 287.0)), "t0");
    assert_eq!(
        name(&specific_impulse(1.5_f64, 0.0)),
        "characteristic_velocity"
    );
}

#[test]
fn uncertainty_rules() {
    let m = |v: f64, u: f64| Measured::new(v, u).unwrap();
    let (a, p, t, cd, r) = (
        m(0.001, 1e-5),
        m(1e6, 1e4),
        m(300.0, 3.0),
        m(0.95, 0.01),
        m(287.05, 1.0),
    );
    let u = choked_mass_flow_u(a, p, t, cd, 1.4, r).unwrap();
    let plain = choked_mass_flow(0.001, 1e6, 300.0, 1.4, 287.05).unwrap() * 0.95;
    close(u.value, plain, 1e-14, "value");
    let rel2 = (1e-5_f64 / 0.001).powi(2)
        + (1e4_f64 / 1e6).powi(2)
        + (3.0_f64 / 600.0).powi(2)
        + (0.01_f64 / 0.95).powi(2)
        + (1.0_f64 / (2.0 * 287.05)).powi(2);
    close(u.std_dev, plain * rel2.sqrt(), 1e-12, "choked u");
    // the choked branch of discharge_mass_flow_u gives the same deviation
    let d = discharge_mass_flow_u(a, p, t, 2e5, 1.4, r, cd).unwrap();
    close(d.std_dev, u.std_dev, 1e-12, "discharge choked u");
    // the subsonic branch: central difference of the plain function
    let f = |a: f64, p: f64, t: f64, cd: f64, r: f64| {
        discharge_mass_flow(a, p, t, 8e5, 1.4, r, cd).unwrap().0
    };
    let x0 = [0.001, 1e6, 300.0, 0.95, 287.05];
    let sd = [1e-5, 1e4, 3.0, 0.01, 1.0];
    let mut var = 0.0;
    for i in 0..5 {
        let h = x0[i] * 1e-6;
        let (mut up, mut dn) = (x0, x0);
        up[i] += h;
        dn[i] -= h;
        let g = (f(up[0], up[1], up[2], up[3], up[4]) - f(dn[0], dn[1], dn[2], dn[3], dn[4]))
            / (2.0 * h);
        var += (g * sd[i]).powi(2);
    }
    let s = discharge_mass_flow_u(a, p, t, 8e5, 1.4, r, cd).unwrap();
    close(s.std_dev, var.sqrt(), 1e-6, "subsonic u");
    let th = thrust_u(m(0.001, 1e-5), m(1e6, 1e4), m(1.5, 0.0)).unwrap();
    close(th.std_dev, 1500.0 * 2f64.sqrt() * 0.01, 1e-12, "thrust u");
}

//! Pipe flow with friction: isothermal and adiabatic, against the values of
//! `tools/oracle/gen_pipe_flow.py` (numeric integration of the differential equations).

use ricemath_fluid_compressible::{
    Error, Float, adiabatic_mass_flux, isothermal_choke_pressure_ratio, isothermal_inlet_pressure,
    isothermal_mass_flux, isothermal_outlet_pressure, volumetric_flow_at_reference,
};

#[rustfmt::skip] // generated file
#[path = "pipe_flow/refs.rs"]
mod refs;

#[track_caller]
fn close(got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * want.abs(),
        "got {got}, want {want}"
    );
}

fn invalid(r: Result<impl core::fmt::Debug, Error>, name: &str) {
    match r {
        Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, name),
        other => panic!("want InvalidInput {name}, got {other:?}"),
    }
}

#[test]
fn isothermal_matches_integration() {
    for &[p1, g, t, r, f, l, d, p2] in refs::ISO {
        let flow = isothermal_mass_flux(p1, p2, t, r, f, l, d).unwrap();
        assert!(!flow.choked);
        close(flow.mass_flux, g, 1e-9);
        close(
            isothermal_outlet_pressure(p1, g, t, r, f, l, d).unwrap(),
            p2,
            1e-9,
        );
        close(
            isothermal_inlet_pressure(p2, g, t, r, f, l, d).unwrap(),
            p1,
            1e-9,
        );
    }
}

#[test]
fn isothermal_f32_agrees() {
    let [p1, g, t, r, f, l, d, p2] = refs::ISO[0].map(<f32 as Float>::from_f64);
    let flow = isothermal_mass_flux(p1, p2, t, r, f, l, d).unwrap();
    close(f64::from(flow.mass_flux), f64::from(g), 1e-3);
}

#[test]
fn isothermal_small_drop_is_incompressible() {
    let (p1, dp, t, r, f, l, d) = (1.0e5_f64, 10.0, 300.0, 287.05, 0.02, 100.0, 0.05);
    let flow = isothermal_mass_flux(p1, p1 - dp, t, r, f, l, d).unwrap();
    let rho = (p1 - dp / 2.0) / (r * t);
    let g_inc = (2.0 * rho * dp * d / (f * l)).sqrt();
    close(flow.mass_flux, g_inc, 1e-5);
}

#[test]
fn choke_ratio_solves_its_equation() {
    assert_eq!(isothermal_choke_pressure_ratio(0.0_f64), Ok(1.0));
    for n in [1e-6_f64, 0.01, 0.5, 4.0, 40.0, 1e4, 1e8] {
        let r = isothermal_choke_pressure_ratio(n).unwrap();
        close(r * r - 1.0 - 2.0 * r.ln(), n, 1e-9);
    }
}

#[test]
fn choked_flow_stays_at_maximum_where_slope_is_zero() {
    let (p1, t, r, f, l, d) = (5.0e5_f64, 300.0, 287.05, 0.02, 100.0, 0.05);
    let ratio = isothermal_choke_pressure_ratio(f * l / d).unwrap();
    let p_star = p1 / ratio;
    let at = |p2: f64| isothermal_mass_flux(p1, p2, t, r, f, l, d).unwrap();
    let choked = at(p_star * 0.5);
    assert!(choked.choked);
    close(choked.outlet_pressure, p_star, 1e-12);
    close(choked.mass_flux, p_star / (r * t).sqrt(), 1e-12);
    assert_eq!(at(p_star * 0.1).mass_flux, choked.mass_flux);
    // G(p2) rises toward p2* from above and its slope there is 0 (the flux is at its maximum).
    let h = 1e-4 * p_star;
    let slope = (at(p_star + 2.0 * h).mass_flux - at(p_star + h).mass_flux) / h;
    let scale = choked.mass_flux / p_star;
    assert!(slope.abs() < 1e-3 * scale, "slope {slope}");
    assert!(at(p_star * 1.01).mass_flux < choked.mass_flux);
    // The outlet pressure of the maximum flux is p2*, the inlet pressure of it is p1.
    let back =
        isothermal_inlet_pressure(p_star, choked.mass_flux * 0.999_999, t, r, f, l, d).unwrap();
    close(back, p1, 1e-3);
    assert!(matches!(
        isothermal_outlet_pressure(p1, choked.mass_flux * 1.001, t, r, f, l, d),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn adiabatic_matches_integration() {
    let (r, t1, p1) = (287.05_f64, 300.0, 3.0e5);
    for &[gamma, m1, n, m2, pr, tr] in refs::ADI {
        let (d, f) = (0.05, 0.02);
        let l = n * d / f;
        let flow = adiabatic_mass_flux(gamma, p1, t1, p1 * pr, r, f * l / d).unwrap();
        assert!(!flow.choked);
        close(flow.mach1, m1, 1e-8);
        close(flow.mach2, m2, 1e-8);
        close(flow.temperature2, t1 * tr, 1e-9);
        close(flow.mass_flux, p1 * m1 * (gamma / (r * t1)).sqrt(), 1e-8);
    }
}

#[test]
fn adiabatic_small_drop_is_incompressible() {
    let (g, p1, t, r, f, l, d, dp) = (1.4_f64, 1.0e5, 300.0, 287.05, 0.02, 100.0, 0.05, 10.0);
    let flow = adiabatic_mass_flux(g, p1, t, p1 - dp, r, f * l / d).unwrap();
    let rho = (p1 - dp / 2.0) / (r * t);
    close(flow.mass_flux, (2.0 * rho * dp * d / (f * l)).sqrt(), 1e-4);
}

#[test]
fn adiabatic_chokes_at_mach_one() {
    let (g, p1, t, r, loss) = (1.4_f64, 3.0e5, 300.0, 287.05, 32.0);
    let flow = adiabatic_mass_flux(g, p1, t, 1.0e3, r, loss).unwrap();
    assert!(flow.choked);
    assert_eq!(flow.mach2, 1.0);
    let at_limit =
        adiabatic_mass_flux(g, p1, t, flow.outlet_pressure * 1.000_001, r, loss).unwrap();
    assert!(!at_limit.choked);
    close(at_limit.mass_flux, flow.mass_flux, 1e-4);
    close(at_limit.mach2, 1.0, 1e-2);
    // T2 = T* is the total temperature over (1 + (k - 1) / 2).
    assert!(flow.temperature2 < t);
}

#[test]
fn volumetric_flow_is_ideal_gas() {
    close(
        volumetric_flow_at_reference(2.0_f64, 287.05, 101_325.0, 273.15).unwrap(),
        2.0 * 287.05 * 273.15 / 101_325.0,
        1e-14,
    );
    assert_eq!(
        volumetric_flow_at_reference(0.0_f64, 287.05, 1e5, 300.0),
        Ok(0.0)
    );
}

#[test]
fn invalid_inputs_name_their_argument() {
    let ok = (5.0e5_f64, 4.5e5, 300.0, 287.05, 0.02, 100.0, 0.05);
    let iso = |a: (f64, f64, f64, f64, f64, f64, f64)| {
        isothermal_mass_flux(a.0, a.1, a.2, a.3, a.4, a.5, a.6)
    };
    invalid(iso((0.0, ok.1, ok.2, ok.3, ok.4, ok.5, ok.6)), "p1");
    invalid(iso((ok.0, -1.0, ok.2, ok.3, ok.4, ok.5, ok.6)), "p2");
    invalid(iso((ok.0, 6.0e5, ok.2, ok.3, ok.4, ok.5, ok.6)), "p2");
    invalid(
        iso((ok.0, ok.1, 0.0, ok.3, ok.4, ok.5, ok.6)),
        "temperature",
    );
    invalid(
        iso((ok.0, ok.1, ok.2, f64::NAN, ok.4, ok.5, ok.6)),
        "gas_constant",
    );
    invalid(
        iso((ok.0, ok.1, ok.2, ok.3, 0.0, ok.5, ok.6)),
        "friction_factor",
    );
    invalid(iso((ok.0, ok.1, ok.2, ok.3, ok.4, -1.0, ok.6)), "length");
    invalid(iso((ok.0, ok.1, ok.2, ok.3, ok.4, ok.5, 0.0)), "diameter");
    invalid(isothermal_choke_pressure_ratio(-1.0_f64), "loss");
    invalid(
        isothermal_outlet_pressure(5.0e5_f64, -1.0, 300.0, 287.05, 0.02, 100.0, 0.05),
        "mass_flux",
    );
    invalid(
        isothermal_inlet_pressure(0.0_f64, 1.0, 300.0, 287.05, 0.02, 100.0, 0.05),
        "p2",
    );
    assert!(matches!(
        isothermal_inlet_pressure(1.0e5_f64, 1000.0, 300.0, 287.05, 0.02, 100.0, 0.05),
        Err(Error::NoValue { .. })
    ));
    invalid(
        adiabatic_mass_flux(1.0_f64, 3e5, 300.0, 2e5, 287.05, 32.0),
        "gamma",
    );
    invalid(
        adiabatic_mass_flux(1.4_f64, 3e5, 0.0, 2e5, 287.05, 32.0),
        "t1",
    );
    invalid(
        adiabatic_mass_flux(1.4_f64, 3e5, 300.0, 4e5, 287.05, 32.0),
        "p2",
    );
    invalid(
        adiabatic_mass_flux(1.4_f64, 3e5, 300.0, 2e5, 287.05, 0.0),
        "loss",
    );
    invalid(
        volumetric_flow_at_reference(-1.0_f64, 287.05, 1e5, 300.0),
        "mass_flow",
    );
    invalid(
        volumetric_flow_at_reference(1.0_f64, 287.05, 0.0, 300.0),
        "reference_pressure",
    );
    invalid(
        volumetric_flow_at_reference(1.0_f64, 287.05, 1e5, f64::INFINITY),
        "reference_temperature",
    );
}

#[test]
fn measured_accuracy_against_the_integration() {
    let rel = |a: f64, b: f64| (a - b).abs() / b.abs();
    let (mut iso, mut adi) = (0.0_f64, 0.0_f64);
    for &[p1, g, t, r, f, l, d, p2] in refs::ISO {
        iso = iso.max(rel(
            isothermal_mass_flux(p1, p2, t, r, f, l, d)
                .unwrap()
                .mass_flux,
            g,
        ));
        iso = iso.max(rel(
            isothermal_outlet_pressure(p1, g, t, r, f, l, d).unwrap(),
            p2,
        ));
        iso = iso.max(rel(
            isothermal_inlet_pressure(p2, g, t, r, f, l, d).unwrap(),
            p1,
        ));
    }
    for &[gamma, m1, n, m2, pr, tr] in refs::ADI {
        let flow = adiabatic_mass_flux(gamma, 3.0e5, 300.0, 3.0e5 * pr, 287.05, n).unwrap();
        adi = adi.max(rel(flow.mach1, m1)).max(rel(flow.mach2, m2));
        adi = adi.max(rel(flow.temperature2, 300.0 * tr));
    }
    println!("isothermal max relative error {iso:e}, adiabatic {adi:e}");
    assert!(iso < 1e-11 && adi < 1e-12);
}

#[test]
fn print_readme_values() {
    println!("A {:?}", isothermal_choke_pressure_ratio(40.0_f64));
    println!("B {:?}", isothermal_mass_flux(5.0e5_f64, 4.5e5, 300.0, 287.05, 0.02, 100.0, 0.05));
    println!("C {:?}", isothermal_outlet_pressure(5.0e5_f64, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05));
    println!("D {:?}", isothermal_inlet_pressure(4.5e5_f64, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05));
    println!("E {:?}", adiabatic_mass_flux(1.4_f64, 3.0e5, 300.0, 2.5e5, 287.05, 16.0));
    println!("F {:?}", volumetric_flow_at_reference(1.0_f64, 287.05, 101325.0, 273.15));
}

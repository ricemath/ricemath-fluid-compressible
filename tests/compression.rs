//! Compression work against the values of `tools/oracle/gen_pipeline.py` (mpmath).

use ricemath_fluid_compressible::Error;
use ricemath_fluid_compressible::compression::{
    compression_power, compression_power_mass, isentropic_efficiency_from_polytropic,
    isentropic_t_rise_compression, isentropic_work_compression,
    isentropic_work_compression_propagate, isentropic_work_compression_u,
    isothermal_work_compression, isothermal_work_compression_propagate,
    isothermal_work_compression_u, polytropic_efficiency_from_exponent,
    polytropic_efficiency_from_isentropic, polytropic_exponent,
};

#[rustfmt::skip] // generated file
#[path = "pipeline/refs_compression.rs"]
mod refs;

#[track_caller]
fn close(got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * want.abs(),
        "got {got}, want {want}"
    );
}

#[track_caller]
fn invalid(r: Result<impl core::fmt::Debug, Error>, name: &str) {
    match r {
        Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, name),
        other => panic!("want InvalidInput {name}, got {other:?}"),
    }
}

#[test]
fn work_and_temperature() {
    close(
        isothermal_work_compression(1e5, 1e6, 300.0, 1.0).unwrap(),
        refs::ISO_WORK,
        1e-13,
    );
    close(
        isentropic_work_compression(300.0, 1.4, 1e5, 1e6, 1.0, 0.78).unwrap(),
        refs::ISEN_WORK,
        1e-13,
    );
    close(
        isentropic_t_rise_compression(286.8, 54050.0, 432_400.0, 1.4, 1.0).unwrap(),
        refs::T_RISE_ETA1,
        1e-13,
    );
    close(
        isentropic_t_rise_compression(286.8, 54050.0, 432_400.0, 1.4, 0.78).unwrap(),
        refs::T_RISE_ETA078,
        1e-13,
    );
}

#[test]
fn polytropic() {
    let n = polytropic_exponent(1.4, 0.78).unwrap();
    close(n, refs::POLY_EXP, 1e-13);
    close(
        polytropic_efficiency_from_exponent(1.4, n).unwrap(),
        0.78,
        1e-13,
    );
    let s = isentropic_efficiency_from_polytropic(10.0, 1.4, 0.78).unwrap();
    close(s, refs::ETA_S, 1e-13);
    close(
        polytropic_efficiency_from_isentropic(10.0, 1.4, s).unwrap(),
        0.78,
        1e-12,
    );
    for pr in [1.05, 3.0, 40.0] {
        for ep in [0.3, 0.6, 0.95, 1.0] {
            let s = isentropic_efficiency_from_polytropic(pr, 1.3, ep).unwrap();
            close(
                polytropic_efficiency_from_isentropic(pr, 1.3, s).unwrap(),
                ep,
                1e-10,
            );
        }
    }
}

#[test]
fn power() {
    assert_eq!(compression_power(5000.0, 3.0), Ok(15000.0));
    close(
        compression_power_mass(5000.0, 0.016, 2.0).unwrap(),
        625_000.0,
        1e-15,
    );
}

#[test]
fn invalid_inputs() {
    invalid(isothermal_work_compression(0.0, 1e6, 300.0, 1.0), "p1");
    invalid(isothermal_work_compression(1e5, f64::NAN, 300.0, 1.0), "p2");
    invalid(isothermal_work_compression(1e5, 1e6, -1.0, 1.0), "t");
    invalid(isothermal_work_compression(1e5, 1e6, 300.0, 0.0), "z");
    invalid(
        isentropic_work_compression(0.0, 1.4, 1e5, 1e6, 1.0, 0.8),
        "t1",
    );
    invalid(
        isentropic_work_compression(300.0, 1.0, 1e5, 1e6, 1.0, 0.8),
        "k",
    );
    invalid(
        isentropic_work_compression(300.0, 1.4, 1e5, 1e6, 1.0, 0.0),
        "eta",
    );
    invalid(
        isentropic_work_compression(300.0, 1.4, 1e5, 1e6, 1.0, 1.01),
        "eta",
    );
    invalid(
        isentropic_t_rise_compression(300.0, 1e5, 1e6, 0.9, 0.8),
        "k",
    );
    invalid(
        isentropic_t_rise_compression(300.0, 1e5, 1e6, 1.4, 1.5),
        "eta",
    );
    invalid(polytropic_exponent(1.4, 0.0), "eta_p");
    invalid(polytropic_exponent(1.0, 0.8), "k");
    assert!(matches!(
        polytropic_exponent(2.0, 0.4),
        Err(Error::NoValue { .. })
    ));
    invalid(polytropic_efficiency_from_exponent(1.4, 1.0), "n");
    assert!(matches!(
        polytropic_efficiency_from_exponent(1.4, 1.1),
        Err(Error::NoValue { .. })
    ));
    invalid(
        isentropic_efficiency_from_polytropic(1.0, 1.4, 0.8),
        "pressure_ratio",
    );
    invalid(
        polytropic_efficiency_from_isentropic(10.0, 1.4, 1.2),
        "eta_s",
    );
    invalid(compression_power(0.0, 1.0), "work_per_mol");
    invalid(compression_power(1.0, 0.0), "molar_flow");
    invalid(compression_power_mass(1.0, 0.0, 1.0), "molar_mass");
    invalid(compression_power_mass(1.0, 1.0, 0.0), "mass_flow");
}

#[test]
fn uncertainty_matches_finite_difference() {
    let v = [1e5, 1e6, 300.0, 1.0];
    let sd = [1e3, 1e4, 2.0, 0.01];
    let p = isothermal_work_compression_propagate(v, sd, None).unwrap();
    let mut var = 0.0;
    for k in 0..4 {
        let h = v[k] * 1e-6;
        let f = |x: f64| {
            let mut w = v;
            w[k] = x;
            isothermal_work_compression(w[0], w[1], w[2], w[3]).unwrap()
        };
        let d = (f(v[k] + h) - f(v[k] - h)) / (2.0 * h);
        close(p.gradient[k], d, 1e-6);
        var += d * d * sd[k] * sd[k];
    }
    close(p.output.std_dev, var.sqrt(), 1e-6);
    assert_eq!(isothermal_work_compression_u(v, sd).unwrap(), p.output);

    let v = [300.0, 1.4, 1e5, 1e6, 0.95, 0.78];
    let sd = [1.0, 0.02, 1e3, 1e4, 0.01, 0.02];
    let p = isentropic_work_compression_propagate(v, sd, None).unwrap();
    let mut var = 0.0;
    for k in 0..6 {
        let h = v[k] * 1e-6;
        let f = |x: f64| {
            let mut w = v;
            w[k] = x;
            isentropic_work_compression(w[0], w[1], w[2], w[3], w[4], w[5]).unwrap()
        };
        let d = (f(v[k] + h) - f(v[k] - h)) / (2.0 * h);
        close(p.gradient[k], d, 1e-6);
        var += d * d * sd[k] * sd[k];
    }
    close(p.output.std_dev, var.sqrt(), 1e-6);
    assert_eq!(isentropic_work_compression_u(v, sd).unwrap(), p.output);
    assert!(isentropic_work_compression_u(v, [-1.0; 6]).is_err());
}

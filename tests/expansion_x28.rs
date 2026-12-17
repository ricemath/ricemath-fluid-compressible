//! Conical shocks, shock polars, reflected shocks and the vibrating (variable-gamma) gas,
//! against the values of `tools/oracle/gen_expansion_x28.py` (mpmath and scipy).

use ricemath_fluid_compressible::conical::{
    conical_shock_flow_taylor_maccoll, conical_shock_max_cone_angle_taylor_maccoll,
    conical_shock_wave_angle_taylor_maccoll,
};
use ricemath_fluid_compressible::reflection::{
    end_wall_reflected_shock_pressure_ratio, oblique_shock_regular_reflection,
};
use ricemath_fluid_compressible::shock_polar::{shock_polar_pressure, shock_polar_velocity};
use ricemath_fluid_compressible::vibrational::{
    vibrational_gamma, vibrational_isentropic_mach, vibrational_isentropic_pressure_ratio,
    vibrational_normal_shock,
};
use ricemath_fluid_compressible::{Error, Float, ShockBranch};

#[rustfmt::skip] // generated file
#[path = "expansion_x28/refs.rs"]
mod refs;

#[track_caller]
fn close(got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * want.abs(),
        "got {got}, want {want}"
    );
}

#[test]
fn cone_flow_matches_reference() {
    for &[g, m, beta, angle, mc, pc] in refs::CONE {
        let f = conical_shock_flow_taylor_maccoll(g, m, beta).unwrap();
        close(f.cone_angle, angle, 1e-9);
        close(f.surface_mach, mc, 1e-9);
        close(f.surface_pressure_ratio, pc, 1e-9);
        let single = <f32 as Float>::from_f64;
        let small = conical_shock_flow_taylor_maccoll(single(g), single(m), single(beta)).unwrap();
        close(f64::from(small.cone_angle), angle, 1e-3);
    }
}

#[test]
fn cone_inverse_returns_the_wave_angle_on_both_branches() {
    let max = conical_shock_max_cone_angle_taylor_maccoll(1.4_f64, 2.0).unwrap();
    for &[g, m, beta, angle, ..] in refs::CONE {
        let weak = conical_shock_wave_angle_taylor_maccoll(g, m, angle, ShockBranch::Weak).unwrap();
        let strong =
            conical_shock_wave_angle_taylor_maccoll(g, m, angle, ShockBranch::Strong).unwrap();
        assert!(weak < strong);
        assert!((weak - beta).abs() < 1e-7 || (strong - beta).abs() < 1e-7);
    }
    assert!(matches!(
        conical_shock_wave_angle_taylor_maccoll(1.4_f64, 2.0, max + 0.01, ShockBranch::Weak),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn polar_matches_reference() {
    for &[g, m, beta, theta, density, p, _] in refs::POLAR {
        let (t, pr) = shock_polar_pressure(g, m, beta).unwrap();
        close(t, theta, 1e-12);
        close(pr, p, 1e-12);
        let (u, v) = shock_polar_velocity(g, m, beta).unwrap();
        close(v / u, theta.tan(), 1e-12);
        let (s, c) = beta.sin_cos();
        close(u, c * c + s * s / density, 1e-12);
    }
}

#[test]
fn reflections_match_reference() {
    for &[g, m, beta, theta, m2, beta2, m3, p31] in refs::REFL {
        let r = oblique_shock_regular_reflection(g, m, beta, ShockBranch::Weak).unwrap();
        close(r.deflection, theta, 1e-12);
        close(r.intermediate_mach, m2, 1e-12);
        close(r.reflected_wave_angle, beta2, 1e-11);
        close(r.wall_angle, beta2 - theta, 1e-11);
        close(r.downstream_mach, m3, 1e-11);
        close(r.pressure_ratio, p31, 1e-11);
    }
    for &[g, ms, p52] in refs::END_WALL {
        close(
            end_wall_reflected_shock_pressure_ratio(g, ms).unwrap(),
            p52,
            1e-12,
        );
    }
    // Too strong a turn for the second shock: Mach reflection, no regular solution.
    assert!(matches!(
        oblique_shock_regular_reflection(1.4_f64, 2.0, 1.0, ShockBranch::Weak),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn vibrating_gas_matches_reference() {
    for &[g, tv, t0, t, gt, m, p] in refs::VIB {
        close(vibrational_gamma(g, tv, t).unwrap(), gt, 1e-12);
        close(vibrational_isentropic_mach(g, tv, t0, t).unwrap(), m, 1e-12);
        close(
            vibrational_isentropic_pressure_ratio(g, tv, t0, t).unwrap(),
            p,
            1e-12,
        );
    }
    for &[g, tv, m1, t1, p, r, t] in refs::VIB_SHOCK {
        let s = vibrational_normal_shock(g, tv, m1, t1).unwrap();
        close(s.pressure_ratio, p, 1e-11);
        close(s.density_ratio, r, 1e-11);
        close(s.temperature_ratio, t, 1e-11);
    }
}

#[test]
fn edge_cases_and_bad_inputs() {
    assert!(conical_shock_flow_taylor_maccoll(1.4_f64, 0.9, 0.5).is_err());
    assert!(conical_shock_flow_taylor_maccoll(1.4_f64, 2.0, 0.1).is_err());
    assert!(shock_polar_velocity(1.0_f64, 2.0, 1.0).is_err());
    assert!(end_wall_reflected_shock_pressure_ratio(1.4_f64, 0.5).is_err());
    close(
        end_wall_reflected_shock_pressure_ratio(1.4_f64, 1.0).unwrap(),
        1.0,
        1e-15,
    );
    // A cold gas has no vibration: gamma is the perfect-gas value.
    close(
        vibrational_gamma(1.4_f64, 3055.0, 10.0).unwrap(),
        1.4,
        1e-15,
    );
    assert!(vibrational_gamma(1.4_f64, 0.0, 300.0).is_err());
    assert!(vibrational_isentropic_mach(1.4_f64, 3055.0, 300.0, 400.0).is_err());
    let s = vibrational_normal_shock(1.4_f64, 3055.0, 1.0, 300.0).unwrap();
    close(s.pressure_ratio, 1.0, 1e-15);
    assert!(vibrational_normal_shock(1.4_f64, 3055.0, 0.9, 300.0).is_err());
}

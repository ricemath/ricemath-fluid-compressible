//! Oblique shock replay routes O and X, and route P physical properties.
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_fluid_compressible::Error;
use ricemath_fluid_compressible::oblique::{
    oblique_shock_deflection, oblique_shock_downstream_mach, oblique_shock_max_deflection,
    oblique_shock_max_deflection_wave_angle, oblique_shock_sonic_deflection,
    oblique_shock_sonic_wave_angle,
};

#[test]
fn replay_deflection_f64() {
    let r = common::replay::<f64, _>("oblique_shock_deflection", |_, a| {
        oblique_shock_deflection(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), (397, 61));
}

#[test]
fn replay_deflection_f32() {
    let r = common::replay::<f32, _>("oblique_shock_deflection", |_, a| {
        oblique_shock_deflection(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), (397, 61));
}

#[test]
fn replay_downstream_mach_f64() {
    let r = common::replay::<f64, _>("oblique_shock_downstream_mach", |_, a| {
        oblique_shock_downstream_mach(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), (397, 61));
}

#[test]
fn replay_downstream_mach_f32() {
    let r = common::replay::<f32, _>("oblique_shock_downstream_mach", |_, a| {
        oblique_shock_downstream_mach(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), (397, 61));
}

#[test]
fn replay_max_deflection_f64() {
    let r = common::replay::<f64, _>("oblique_shock_max_deflection", |_, a| {
        oblique_shock_max_deflection(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (68, 8));
}

#[test]
fn replay_max_deflection_f32() {
    let r = common::replay::<f32, _>("oblique_shock_max_deflection", |_, a| {
        oblique_shock_max_deflection(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (68, 8));
}

#[test]
fn replay_max_deflection_wave_angle_f64() {
    let r = common::replay::<f64, _>("oblique_shock_max_deflection_wave_angle", |_, a| {
        oblique_shock_max_deflection_wave_angle(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (68, 8));
}

#[test]
fn replay_max_deflection_wave_angle_f32() {
    let r = common::replay::<f32, _>("oblique_shock_max_deflection_wave_angle", |_, a| {
        oblique_shock_max_deflection_wave_angle(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (68, 8));
}

#[test]
fn replay_sonic_wave_angle_f64() {
    let r = common::replay::<f64, _>("oblique_shock_sonic_wave_angle", |_, a| {
        oblique_shock_sonic_wave_angle(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (68, 8));
}

#[test]
fn replay_sonic_wave_angle_f32() {
    let r = common::replay::<f32, _>("oblique_shock_sonic_wave_angle", |_, a| {
        oblique_shock_sonic_wave_angle(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (68, 8));
}

#[test]
fn replay_sonic_deflection_f64() {
    let r = common::replay::<f64, _>("oblique_shock_sonic_deflection", |_, a| {
        oblique_shock_sonic_deflection(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (68, 8));
}

#[test]
fn replay_sonic_deflection_f32() {
    let r = common::replay::<f32, _>("oblique_shock_sonic_deflection", |_, a| {
        oblique_shock_sonic_deflection(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (68, 8));
}

#[test]
fn maximum_and_sonic_properties() {
    for gamma in [1.4_f64, 5.0 / 3.0] {
        for mach in [1.2, 2.0, 5.0, 10.0] {
            let beta_max = oblique_shock_max_deflection_wave_angle(gamma, mach).unwrap();
            let theta_max = oblique_shock_max_deflection(gamma, mach).unwrap();
            let theta = oblique_shock_deflection(gamma, mach, beta_max).unwrap();
            assert!((theta - theta_max).abs() <= 64.0 * f64::EPSILON * theta_max.abs());
            let beta_sonic = oblique_shock_sonic_wave_angle(gamma, mach).unwrap();
            let theta_sonic = oblique_shock_sonic_deflection(gamma, mach).unwrap();
            assert!(beta_sonic < beta_max);
            assert!(theta_sonic < theta_max);
            let mach2 = oblique_shock_downstream_mach(gamma, mach, beta_sonic).unwrap();
            assert!((mach2 - 1.0).abs() < 1e-12);
        }
    }
}

#[test]
fn sonic_limit() {
    for gamma in [1.4_f64, 5.0 / 3.0] {
        assert_eq!(oblique_shock_max_deflection(gamma, 1.0), Ok(0.0));
        assert_eq!(oblique_shock_sonic_deflection(gamma, 1.0), Ok(0.0));
        for beta in [
            oblique_shock_max_deflection_wave_angle(gamma, 1.0).unwrap(),
            oblique_shock_sonic_wave_angle(gamma, 1.0).unwrap(),
        ] {
            assert!((beta - core::f64::consts::FRAC_PI_2).abs() <= 4.0 * f64::EPSILON);
        }
    }
}

#[test]
fn wave_angle_domain_and_shock() {
    assert!(oblique_shock_deflection(1.4_f64, 2.0, 1.0).unwrap() > 0.0);
    assert!(oblique_shock_downstream_mach(1.4_f64, 2.0, 1.0).unwrap() < 2.0);
    let below_mach_angle = libm::asin(0.5) / 2.0;
    for function in [
        oblique_shock_deflection::<f64>,
        oblique_shock_downstream_mach,
    ] {
        assert!(matches!(
            function(1.4, 2.0, below_mach_angle),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            function(1.4, 2.0, 2.0),
            Err(Error::InvalidInput { name: "beta", .. })
        ));
    }
}

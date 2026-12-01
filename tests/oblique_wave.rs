//! Replay routes O and X, and route P properties, for the oblique-shock wave angle.
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_fluid_compressible::Error;
use ricemath_fluid_compressible::Float;
use ricemath_fluid_compressible::ShockBranch;
use ricemath_fluid_compressible::oblique::{
    oblique_shock_deflection, oblique_shock_max_deflection, oblique_shock_max_deflection_wave_angle,
};
use ricemath_fluid_compressible::oblique_wave::oblique_shock_wave_angle;

#[test]
fn replay_wave_angle_f64() {
    let r = common::replay::<f64, _>("oblique_shock_wave_angle", |b, a| {
        oblique_shock_wave_angle(a[0], a[1], a[2], common::shock_branch(b))
    });
    assert_eq!((r.rows, r.error_rows), (779, 107));
}

#[test]
fn replay_wave_angle_f32() {
    let r = common::replay::<f32, _>("oblique_shock_wave_angle", |b, a| {
        oblique_shock_wave_angle(a[0], a[1], a[2], common::shock_branch(b))
    });
    assert_eq!((r.rows, r.error_rows), (779, 107));
}

#[test]
fn round_trip_branches_and_detached() {
    for gamma in [1.4_f64, 5.0 / 3.0] {
        for mach in [1.5, 2.0, 5.0] {
            let theta_max = oblique_shock_max_deflection(gamma, mach).unwrap();
            let beta_max = oblique_shock_max_deflection_wave_angle(gamma, mach).unwrap();
            for factor in [0.1, 0.5, 0.9] {
                let theta = factor * theta_max;
                let weak = oblique_shock_wave_angle(gamma, mach, theta, ShockBranch::Weak).unwrap();
                let strong =
                    oblique_shock_wave_angle(gamma, mach, theta, ShockBranch::Strong).unwrap();
                assert!(
                    weak < beta_max,
                    "weak {weak} is not below beta_max {beta_max} at gamma={gamma} mach={mach}"
                );
                assert!(
                    strong > beta_max,
                    "strong {strong} is not above beta_max {beta_max} at gamma={gamma} mach={mach}"
                );
                for beta in [weak, strong] {
                    let back = oblique_shock_deflection(gamma, mach, beta).unwrap();
                    assert!(
                        (back - theta).abs() <= 1e-12,
                        "gamma={gamma} mach={mach} factor={factor} beta={beta} theta={theta} back={back}"
                    );
                }
            }
            // The branches meet at the deflection of beta_max (the bracket end both solve).
            let peak = oblique_shock_deflection(gamma, mach, beta_max).unwrap();
            assert_eq!(
                oblique_shock_wave_angle(gamma, mach, peak, ShockBranch::Weak).unwrap(),
                beta_max
            );
            assert_eq!(
                oblique_shock_wave_angle(gamma, mach, peak, ShockBranch::Strong).unwrap(),
                beta_max
            );
            let over = 1.01 * theta_max;
            for branch in [ShockBranch::Weak, ShockBranch::Strong] {
                assert!(matches!(
                    oblique_shock_wave_angle(gamma, mach, over, branch),
                    Err(Error::NoValue { .. })
                ));
            }
        }
    }
}

#[test]
fn zero_deflection_at_mach_two() {
    let weak = oblique_shock_wave_angle(1.4, 2.0, 0.0, ShockBranch::Weak).unwrap();
    assert!((weak - Float::asin(0.5_f64)).abs() <= 4.0 * f64::EPSILON);
    assert!((weak - core::f64::consts::FRAC_PI_6).abs() <= 4.0 * f64::EPSILON);
    let strong = oblique_shock_wave_angle(1.4, 2.0, 0.0, ShockBranch::Strong).unwrap();
    assert_eq!(strong, core::f64::consts::FRAC_PI_2);
}

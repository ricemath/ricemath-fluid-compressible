//! Replay and route P tests of Prandtl-Meyer flow and Mach angles.
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_fluid_compressible::prandtl_meyer::{
    expansion_fan_mach, mach_angle, prandtl_meyer_angle, prandtl_meyer_mach,
    prandtl_meyer_max_angle,
};
use ricemath_fluid_compressible::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("prandtl_meyer_angle", |_, a| {
        prandtl_meyer_angle(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (122, 50));
    let r = common::replay::<T, _>("prandtl_meyer_max_angle", |_, a| {
        prandtl_meyer_max_angle(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (10, 4));
    let r = common::replay::<T, _>("prandtl_meyer_mach", |_, a| prandtl_meyer_mach(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (73, 13));
    let r = common::replay::<T, _>("expansion_fan_mach", |_, a| {
        expansion_fan_mach(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), (191, 41));
    let r = common::replay::<T, _>("mach_angle", |_, a| mach_angle(a[0]));
    assert_eq!((r.rows, r.error_rows), (23, 11));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

#[test]
fn sonic_angle_and_maximum() {
    for g in [1.4_f64, 1.1, 5.0 / 3.0] {
        assert_eq!(prandtl_meyer_angle(g, 1.0), Ok(0.0));
    }
    let expected = core::f64::consts::FRAC_PI_2 * (6.0_f64.sqrt() - 1.0);
    assert!((prandtl_meyer_max_angle(1.4).unwrap() - expected).abs() <= 4.0 * f64::EPSILON);
}

#[test]
fn inverse_round_trip() {
    for g in [1.4_f64, 1.1, 5.0 / 3.0] {
        for m in [1.01, 1.5, 3.0, 20.0] {
            let nu = prandtl_meyer_angle(g, m).unwrap();
            let actual = prandtl_meyer_mach(g, nu).unwrap();
            assert!((actual - m).abs() <= 1e-10 * m, "g={g} m={m}: {actual}");
        }
        assert_eq!(prandtl_meyer_mach(g, 0.0), Ok(1.0));
    }
}

#[test]
fn expansion_turn_increases_mach() {
    let m = expansion_fan_mach(1.4_f64, 2.0, 0.0).unwrap();
    assert!((m - 2.0).abs() <= 1e-12 * 2.0);
    assert!(expansion_fan_mach(1.4_f64, 2.0, 0.1).unwrap() > m);
}

#[test]
fn known_mach_angles() {
    use core::f64::consts::{FRAC_PI_2, PI};
    assert_eq!(mach_angle(1.0_f64), Ok(FRAC_PI_2));
    assert!((mach_angle(2.0_f64).unwrap() - PI / 6.0).abs() <= 4.0 * f64::EPSILON);
}

#[test]
fn maximum_excludes_finite_inverse() {
    assert!(matches!(
        prandtl_meyer_mach(1.4_f64, 3.0),
        Err(Error::NoValue { .. })
    ));
    let max = prandtl_meyer_max_angle(1.4_f64).unwrap();
    assert!(matches!(
        prandtl_meyer_mach(1.4, max),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        expansion_fan_mach(1.4, 1.0, max),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn input_checks_follow_argument_order() {
    assert!(matches!(
        expansion_fan_mach(1.0_f64, 0.0, -1.0),
        Err(Error::InvalidInput { name: "gamma", .. })
    ));
    assert!(matches!(
        expansion_fan_mach(1.4_f64, 0.0, -1.0),
        Err(Error::InvalidInput { name: "mach", .. })
    ));
    assert!(matches!(
        expansion_fan_mach(1.4_f64, 2.0, -1.0),
        Err(Error::InvalidInput { name: "turn", .. })
    ));
    assert!(matches!(
        prandtl_meyer_mach(1.0_f64, -1.0),
        Err(Error::InvalidInput { name: "gamma", .. })
    ));
}

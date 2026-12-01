//! Replay and round-trip tests for the Rayleigh inverse relations.
mod common;

use ricemath_fluid_compressible::rayleigh::{
    rayleigh_pressure_ratio, rayleigh_total_pressure_ratio, rayleigh_total_temperature_ratio,
};
use ricemath_fluid_compressible::rayleigh_inverse::{
    rayleigh_mach_from_pressure_ratio, rayleigh_mach_from_total_pressure_ratio,
    rayleigh_mach_from_total_temperature_ratio,
};
use ricemath_fluid_compressible::{Error, Regime};

#[test]
fn temperature_replay_f64() {
    let r = common::replay::<f64, _>("rayleigh_mach_from_total_temperature_ratio", |b, a| {
        rayleigh_mach_from_total_temperature_ratio(a[0], a[1], common::regime(b))
    });
    assert_eq!((r.rows, r.error_rows), (133, 25));
}

#[test]
fn temperature_replay_f32() {
    let r = common::replay::<f32, _>("rayleigh_mach_from_total_temperature_ratio", |b, a| {
        rayleigh_mach_from_total_temperature_ratio(a[0], a[1], common::regime(b))
    });
    assert_eq!((r.rows, r.error_rows), (133, 25));
}

#[test]
fn total_pressure_replay_f64() {
    let r = common::replay::<f64, _>("rayleigh_mach_from_total_pressure_ratio", |b, a| {
        rayleigh_mach_from_total_pressure_ratio(a[0], a[1], common::regime(b))
    });
    assert_eq!((r.rows, r.error_rows), (139, 29));
}

#[test]
fn total_pressure_replay_f32() {
    let r = common::replay::<f32, _>("rayleigh_mach_from_total_pressure_ratio", |b, a| {
        rayleigh_mach_from_total_pressure_ratio(a[0], a[1], common::regime(b))
    });
    assert_eq!((r.rows, r.error_rows), (136, 29));
}

#[test]
fn pressure_replay_f64() {
    let r = common::replay::<f64, _>("rayleigh_mach_from_pressure_ratio", |_, a| {
        rayleigh_mach_from_pressure_ratio(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (127, 20));
}

#[test]
fn pressure_replay_f32() {
    let r = common::replay::<f32, _>("rayleigh_mach_from_pressure_ratio", |_, a| {
        rayleigh_mach_from_pressure_ratio(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (127, 20));
}

#[test]
fn round_trips() {
    for gamma in [1.4, 1.1, 5.0 / 3.0] {
        for mach in [0.05_f64, 0.5, 2.0, 8.0] {
            let regime = if mach < 1.0 {
                Regime::Subsonic
            } else {
                Regime::Supersonic
            };
            let temperature = rayleigh_total_temperature_ratio(gamma, mach).unwrap();
            let total_pressure = rayleigh_total_pressure_ratio(gamma, mach).unwrap();
            let pressure = rayleigh_pressure_ratio(gamma, mach).unwrap();
            for inverse in [
                rayleigh_mach_from_total_temperature_ratio(gamma, temperature, regime).unwrap(),
                rayleigh_mach_from_total_pressure_ratio(gamma, total_pressure, regime).unwrap(),
                rayleigh_mach_from_pressure_ratio(gamma, pressure).unwrap(),
            ] {
                assert!(
                    (inverse - mach).abs() <= 1e-10 * mach,
                    "{gamma} {mach}: {inverse}"
                );
            }
        }
    }
}

#[test]
fn sonic_and_zero_endpoints() {
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        assert_eq!(
            rayleigh_mach_from_total_temperature_ratio(1.4_f64, 1.0, regime),
            Ok(1.0)
        );
        assert_eq!(
            rayleigh_mach_from_total_pressure_ratio(1.4_f64, 1.0, regime),
            Ok(1.0)
        );
        assert_eq!(
            rayleigh_mach_from_total_temperature_ratio(1.4_f32, 1.0, regime),
            Ok(1.0)
        );
        assert_eq!(
            rayleigh_mach_from_total_pressure_ratio(1.4_f32, 1.0, regime),
            Ok(1.0)
        );
    }
    assert_eq!(
        rayleigh_mach_from_total_temperature_ratio(1.4, 0.0, Regime::Subsonic),
        Ok(0.0)
    );
    assert_eq!(rayleigh_mach_from_pressure_ratio(1.4, 2.4), Ok(0.0));
}

#[test]
fn unattainable_temperature() {
    for (ratio, regime) in [
        (0.4, Regime::Supersonic),
        (1.1, Regime::Subsonic),
        (1.1, Regime::Supersonic),
    ] {
        assert!(matches!(
            rayleigh_mach_from_total_temperature_ratio(1.4, ratio, regime),
            Err(Error::NoValue { .. })
        ));
    }
}

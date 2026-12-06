//! Replay and round-trip tests for the Fanno inverse relations.
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_fluid_compressible::fanno::{
    fanno_friction_parameter, fanno_pressure_ratio, fanno_temperature_ratio,
    fanno_total_pressure_ratio,
};
use ricemath_fluid_compressible::fanno_inverse::{
    fanno_mach_from_friction_parameter, fanno_mach_from_pressure_ratio,
    fanno_mach_from_temperature_ratio, fanno_mach_from_total_pressure_ratio,
};
use ricemath_fluid_compressible::{Error, Float, Regime};

fn replay_all<T: Float>() -> [(usize, usize); 4] {
    let r = common::replay::<T, _>("fanno_mach_from_friction_parameter", |b, a| {
        fanno_mach_from_friction_parameter(a[0], a[1], common::regime(b))
    });
    let friction = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("fanno_mach_from_total_pressure_ratio", |b, a| {
        fanno_mach_from_total_pressure_ratio(a[0], a[1], common::regime(b))
    });
    let total_pressure = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("fanno_mach_from_temperature_ratio", |_, a| {
        fanno_mach_from_temperature_ratio(a[0], a[1])
    });
    let temperature = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("fanno_mach_from_pressure_ratio", |_, a| {
        fanno_mach_from_pressure_ratio(a[0], a[1])
    });
    [
        friction,
        total_pressure,
        temperature,
        (r.rows, r.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [(115, 13), (121, 19), (127, 20), (115, 13)]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [(115, 13), (118, 19), (127, 21), (115, 13)]
    );
}

#[test]
fn round_trips() {
    for g in [1.4_f64, 1.1, 5.0 / 3.0] {
        for m in [0.05, 0.5, 2.0, 8.0] {
            let regime = if m < 1.0 {
                Regime::Subsonic
            } else {
                Regime::Supersonic
            };
            for result in [
                fanno_mach_from_friction_parameter(
                    g,
                    fanno_friction_parameter(g, m).unwrap(),
                    regime,
                ),
                fanno_mach_from_total_pressure_ratio(
                    g,
                    fanno_total_pressure_ratio(g, m).unwrap(),
                    regime,
                ),
                fanno_mach_from_temperature_ratio(g, fanno_temperature_ratio(g, m).unwrap()),
                fanno_mach_from_pressure_ratio(g, fanno_pressure_ratio(g, m).unwrap()),
            ] {
                let actual = result.unwrap();
                assert!(
                    (actual - m).abs() <= 1e-10 * m,
                    "g={g} m={m} actual={actual}"
                );
            }
        }
    }
}

#[test]
fn branches_meet_at_sonic_state() {
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        assert_eq!(
            fanno_mach_from_friction_parameter(1.4_f64, 0.0, regime),
            Ok(1.0)
        );
        assert_eq!(
            fanno_mach_from_total_pressure_ratio(1.4_f64, 1.0, regime),
            Ok(1.0)
        );
        assert_eq!(
            fanno_mach_from_friction_parameter(1.4_f32, 0.0, regime),
            Ok(1.0)
        );
        assert_eq!(
            fanno_mach_from_total_pressure_ratio(1.4_f32, 1.0, regime),
            Ok(1.0)
        );
    }
}

#[test]
fn outside_physical_ranges() {
    assert!(matches!(
        fanno_mach_from_friction_parameter(1.4_f64, 1.0, Regime::Supersonic),
        Err(Error::NoValue { .. })
    ));
    let g = 1.4_f64;
    let limit = (g + 1.0) / (2.0 * g) * ((g + 1.0) / (g - 1.0)).ln() - 1.0 / g;
    assert!(matches!(
        fanno_mach_from_friction_parameter(g, limit, Regime::Supersonic),
        Err(Error::NoValue { .. })
    ));
    for ratio in [0.0, 1.3] {
        assert!(matches!(
            fanno_mach_from_temperature_ratio(g, ratio),
            Err(Error::NoValue { .. })
        ));
    }
    assert_eq!(
        fanno_mach_from_temperature_ratio(g, f64::midpoint(g, 1.0)),
        Ok(0.0)
    );
    assert!(matches!(
        fanno_mach_from_pressure_ratio(g, 0.0),
        Err(Error::NoValue { .. })
    ));
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        assert!(matches!(
            fanno_mach_from_total_pressure_ratio(g, 0.5, regime),
            Err(Error::NoValue { .. })
        ));
    }
}

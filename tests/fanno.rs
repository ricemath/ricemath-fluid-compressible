//! Replay and physical-property tests of the Fanno flow relations.
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_fluid_compressible::fanno::{
    fanno_density_ratio, fanno_friction_parameter, fanno_pressure_ratio, fanno_temperature_ratio,
    fanno_total_pressure_ratio, fanno_velocity_ratio,
};
use ricemath_fluid_compressible::{Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 6] {
    let r = common::replay::<T, _>("fanno_temperature_ratio", |_, a| {
        fanno_temperature_ratio(a[0], a[1])
    });
    let temperature = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("fanno_pressure_ratio", |_, a| {
        fanno_pressure_ratio(a[0], a[1])
    });
    let pressure = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("fanno_density_ratio", |_, a| {
        fanno_density_ratio(a[0], a[1])
    });
    let density = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("fanno_velocity_ratio", |_, a| {
        fanno_velocity_ratio(a[0], a[1])
    });
    let velocity = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("fanno_total_pressure_ratio", |_, a| {
        fanno_total_pressure_ratio(a[0], a[1])
    });
    let total_pressure = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("fanno_friction_parameter", |_, a| {
        fanno_friction_parameter(a[0], a[1])
    });
    [
        temperature,
        pressure,
        density,
        velocity,
        total_pressure,
        (r.rows, r.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [
            (121, 7),
            (122, 14),
            (122, 14),
            (121, 7),
            (122, 23),
            (122, 14)
        ]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [
            (117, 7),
            (117, 14),
            (122, 14),
            (121, 7),
            (122, 29),
            (122, 14)
        ]
    );
}

#[test]
fn sonic_state() {
    for g in [1.4_f64, 1.1, 5.0 / 3.0] {
        for ratio in [
            fanno_temperature_ratio(g, 1.0),
            fanno_pressure_ratio(g, 1.0),
            fanno_density_ratio(g, 1.0),
            fanno_velocity_ratio(g, 1.0),
            fanno_total_pressure_ratio(g, 1.0),
        ] {
            assert!(common::close(ratio.unwrap(), 1.0, 4.0));
        }
        assert_eq!(fanno_friction_parameter(g, 1.0), Ok(0.0));
    }
}

#[test]
fn gas_law_and_mass_conservation() {
    for g in [1.4_f64, 1.1, 5.0 / 3.0] {
        for m in [0.2, 0.8, 2.0, 5.0] {
            let t = fanno_temperature_ratio(g, m).unwrap();
            let p = fanno_pressure_ratio(g, m).unwrap();
            let rho = fanno_density_ratio(g, m).unwrap();
            let v = fanno_velocity_ratio(g, m).unwrap();
            assert!(common::close(rho * t, p, 16.0), "g={g} m={m}");
            assert!(common::close(v * rho, 1.0, 16.0), "g={g} m={m}");
        }
    }
}

#[test]
fn friction_is_positive_and_below_supersonic_limit() {
    let g = 1.4_f64;
    for m in [0.5, 2.0] {
        assert!(fanno_friction_parameter(g, m).unwrap() > 0.0);
    }
    let limit = (g + 1.0) / (2.0 * g) * ((g + 1.0) / (g - 1.0)).ln() - 1.0 / g;
    assert!(fanno_friction_parameter(g, 1e4).unwrap() < limit);
}

#[test]
fn mach_zero_domains() {
    assert_eq!(fanno_velocity_ratio(1.4_f64, 0.0), Ok(0.0));
    assert!(matches!(
        fanno_pressure_ratio(1.4_f64, 0.0),
        Err(Error::InvalidInput { name: "mach", .. })
    ));
}

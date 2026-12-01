//! Tests of the isentropic inverse solves: replay of every fixture row (routes O, X and P)
//! and the round-trip properties of the Mach number.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_fluid_compressible::isentropic::{
    isentropic_area_ratio, isentropic_density_ratio, isentropic_pressure_ratio,
    isentropic_temperature_ratio,
};
use ricemath_fluid_compressible::isentropic_inverse::{
    isentropic_mach_from_area_ratio, isentropic_mach_from_density_ratio,
    isentropic_mach_from_pressure_ratio, isentropic_mach_from_temperature_ratio,
};
use ricemath_fluid_compressible::{Error, Float, Regime};

fn replay_temperature<T: Float>() -> (usize, usize) {
    let r = common::replay::<T, _>("isentropic_mach_from_temperature_ratio", |_, a| {
        isentropic_mach_from_temperature_ratio(a[0], a[1])
    });
    (r.rows, r.error_rows)
}

fn replay_pressure<T: Float>() -> (usize, usize) {
    let r = common::replay::<T, _>("isentropic_mach_from_pressure_ratio", |_, a| {
        isentropic_mach_from_pressure_ratio(a[0], a[1])
    });
    (r.rows, r.error_rows)
}

fn replay_density<T: Float>() -> (usize, usize) {
    let r = common::replay::<T, _>("isentropic_mach_from_density_ratio", |_, a| {
        isentropic_mach_from_density_ratio(a[0], a[1])
    });
    (r.rows, r.error_rows)
}

fn replay_area<T: Float>() -> (usize, usize) {
    let r = common::replay::<T, _>("isentropic_mach_from_area_ratio", |b, a| {
        isentropic_mach_from_area_ratio(a[0], a[1], common::regime(b))
    });
    (r.rows, r.error_rows)
}

#[test]
fn replay_f64() {
    assert_eq!(replay_temperature::<f64>(), (121, 13));
    assert_eq!(replay_pressure::<f64>(), (115, 13));
    assert_eq!(replay_density::<f64>(), (115, 13));
    assert_eq!(replay_area::<f64>(), (121, 19));
}

#[test]
fn replay_f32() {
    assert_eq!(replay_temperature::<f32>(), (121, 13));
    assert_eq!(replay_pressure::<f32>(), (110, 13));
    assert_eq!(replay_density::<f32>(), (112, 13));
    assert_eq!(replay_area::<f32>(), (118, 19));
}

/// Route P: the forward ratio at `M`, inverted (on the branch of `M` for `A/A*`), returns `M`.
#[test]
fn round_trip_returns_the_mach_number() {
    for gamma in [1.4_f64, 1.1, 5.0 / 3.0] {
        for mach in [0.05_f64, 0.5, 2.0, 8.0] {
            let temperature = isentropic_temperature_ratio(gamma, mach).unwrap();
            let back = isentropic_mach_from_temperature_ratio(gamma, temperature).unwrap();
            assert!(
                (back - mach).abs() <= 1e-10 * mach,
                "temperature gamma={gamma} mach={mach} got {back}"
            );
            let pressure = isentropic_pressure_ratio(gamma, mach).unwrap();
            let back = isentropic_mach_from_pressure_ratio(gamma, pressure).unwrap();
            assert!(
                (back - mach).abs() <= 1e-10 * mach,
                "pressure gamma={gamma} mach={mach} got {back}"
            );
            let density = isentropic_density_ratio(gamma, mach).unwrap();
            let back = isentropic_mach_from_density_ratio(gamma, density).unwrap();
            assert!(
                (back - mach).abs() <= 1e-10 * mach,
                "density gamma={gamma} mach={mach} got {back}"
            );
            let regime = if mach < 1.0 {
                Regime::Subsonic
            } else {
                Regime::Supersonic
            };
            let area = isentropic_area_ratio(gamma, mach).unwrap();
            let back = isentropic_mach_from_area_ratio(gamma, area, regime).unwrap();
            assert!(
                (back - mach).abs() <= 1e-10 * mach,
                "area gamma={gamma} mach={mach} got {back}"
            );
        }
    }
}

/// Route P: `A/A* = 1` is Mach 1 on both branches.
#[test]
fn area_ratio_of_one_is_mach_one_on_both_branches() {
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        assert_eq!(
            isentropic_mach_from_area_ratio(1.4_f64, 1.0, regime),
            Ok(1.0)
        );
    }
}

/// Route P: a ratio below 1 is not a value of any of the four forward functions.
#[test]
fn ratio_below_one_has_no_mach_number() {
    assert!(matches!(
        isentropic_mach_from_temperature_ratio(1.4_f64, 0.5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        isentropic_mach_from_pressure_ratio(1.4_f64, 0.5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        isentropic_mach_from_density_ratio(1.4_f64, 0.5),
        Err(Error::NoValue { .. })
    ));
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        assert!(matches!(
            isentropic_mach_from_area_ratio(1.4_f64, 0.5, regime),
            Err(Error::NoValue { .. })
        ));
    }
}

/// Route P: `T0/T = 1` is Mach 0.
#[test]
fn temperature_ratio_of_one_is_mach_zero() {
    assert_eq!(
        isentropic_mach_from_temperature_ratio(1.4_f64, 1.0),
        Ok(0.0)
    );
}

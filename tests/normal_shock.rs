//! Normal-shock fixture replays (routes O, X and P) and independent physical identities.
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_fluid_compressible::normal_shock::{
    normal_shock_density_ratio, normal_shock_mach, normal_shock_pitot_ratio,
    normal_shock_pressure_ratio, normal_shock_temperature_ratio, normal_shock_total_pressure_ratio,
};
use ricemath_fluid_compressible::{Error, Float, isentropic_pressure_ratio};

fn replay_all<T: Float>() -> [(usize, usize); 6] {
    let r = common::replay::<T, _>("normal_shock_mach", |_, a| normal_shock_mach(a[0], a[1]));
    let mach = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("normal_shock_pressure_ratio", |_, a| {
        normal_shock_pressure_ratio(a[0], a[1])
    });
    let pressure = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("normal_shock_density_ratio", |_, a| {
        normal_shock_density_ratio(a[0], a[1])
    });
    let density = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("normal_shock_temperature_ratio", |_, a| {
        normal_shock_temperature_ratio(a[0], a[1])
    });
    let temperature = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("normal_shock_total_pressure_ratio", |_, a| {
        normal_shock_total_pressure_ratio(a[0], a[1])
    });
    let total = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("normal_shock_pitot_ratio", |_, a| {
        normal_shock_pitot_ratio(a[0], a[1])
    });
    [
        mach,
        pressure,
        density,
        temperature,
        total,
        (r.rows, r.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [
            (122, 50),
            (122, 50),
            (122, 50),
            (122, 50),
            (113, 50),
            (122, 50)
        ]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [
            (122, 50),
            (122, 56),
            (122, 50),
            (122, 54),
            (107, 50),
            (122, 56)
        ]
    );
}

const GAMMAS: [f64; 3] = [1.4, 1.1, 5.0 / 3.0];
type Relation = fn(f64, f64) -> Result<f64, Error>;
const RELATIONS: [Relation; 6] = [
    normal_shock_mach,
    normal_shock_pressure_ratio,
    normal_shock_density_ratio,
    normal_shock_temperature_ratio,
    normal_shock_total_pressure_ratio,
    normal_shock_pitot_ratio,
];

#[test]
fn sonic_state_has_no_shock() {
    for g in GAMMAS {
        for relation in &RELATIONS[..5] {
            assert!((relation(g, 1.0).unwrap() - 1.0).abs() <= 4.0 * f64::EPSILON);
        }
        // p02/p1 includes isentropic stagnation even when there is no shock.
        let expected = isentropic_pressure_ratio(g, 1.0).unwrap();
        assert!(
            (normal_shock_pitot_ratio(g, 1.0).unwrap() / expected - 1.0).abs()
                <= 4.0 * f64::EPSILON
        );
    }
}

#[test]
fn air_at_mach_two() {
    for (actual, expected) in [
        (normal_shock_pressure_ratio(1.4, 2.0).unwrap(), 4.5),
        (normal_shock_density_ratio(1.4, 2.0).unwrap(), 8.0 / 3.0),
        (normal_shock_mach(1.4, 2.0).unwrap(), 1.0 / 3.0_f64.sqrt()),
    ] {
        assert!((actual / expected - 1.0).abs() <= 8.0 * f64::EPSILON);
    }
}

#[test]
fn shock_ratios_obey_gas_law_and_stagnation_identity() {
    for g in GAMMAS {
        for m in [1.5, 2.0, 5.0, 20.0] {
            assert!(normal_shock_mach(g, m).unwrap() < 1.0);
            let total = normal_shock_total_pressure_ratio(g, m).unwrap();
            assert!(total < 1.0);
            let p = normal_shock_pressure_ratio(g, m).unwrap();
            let rho = normal_shock_density_ratio(g, m).unwrap();
            assert!(rho < (g + 1.0) / (g - 1.0));
            let t = normal_shock_temperature_ratio(g, m).unwrap();
            assert!((t / (p / rho) - 1.0).abs() <= 16.0 * f64::EPSILON);
            let pitot = normal_shock_pitot_ratio(g, m).unwrap();
            let expected = total * isentropic_pressure_ratio(g, m).unwrap();
            assert!((pitot / expected - 1.0).abs() <= 1e-13);
        }
    }
}

#[test]
fn rejects_subsonic_mach_and_checks_gamma_first() {
    for relation in RELATIONS {
        assert!(matches!(
            relation(1.4, 0.999),
            Err(Error::InvalidInput { name: "mach", .. })
        ));
        assert!(matches!(
            relation(1.0, f64::NAN),
            Err(Error::InvalidInput { name: "gamma", .. })
        ));
    }
}

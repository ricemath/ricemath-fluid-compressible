//! Inverse normal-shock replays (routes O, X and P) and round trips.

mod common;

use ricemath_fluid_compressible::normal_shock::{
    normal_shock_density_ratio, normal_shock_mach, normal_shock_pressure_ratio,
    normal_shock_temperature_ratio, normal_shock_total_pressure_ratio,
};
use ricemath_fluid_compressible::normal_shock_inverse::{
    normal_shock_mach_from_density_ratio, normal_shock_mach_from_downstream_mach,
    normal_shock_mach_from_pressure_ratio, normal_shock_mach_from_temperature_ratio,
    normal_shock_mach_from_total_pressure_ratio,
};
use ricemath_fluid_compressible::{Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 5] {
    let r = common::replay::<T, _>("normal_shock_mach_from_pressure_ratio", |_, a| {
        normal_shock_mach_from_pressure_ratio(a[0], a[1])
    });
    let pressure = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("normal_shock_mach_from_density_ratio", |_, a| {
        normal_shock_mach_from_density_ratio(a[0], a[1])
    });
    let density = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("normal_shock_mach_from_temperature_ratio", |_, a| {
        normal_shock_mach_from_temperature_ratio(a[0], a[1])
    });
    let temperature = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("normal_shock_mach_from_downstream_mach", |_, a| {
        normal_shock_mach_from_downstream_mach(a[0], a[1])
    });
    let downstream = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("normal_shock_mach_from_total_pressure_ratio", |_, a| {
        normal_shock_mach_from_total_pressure_ratio(a[0], a[1])
    });
    [
        pressure,
        density,
        temperature,
        downstream,
        (r.rows, r.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [(79, 13), (73, 19), (79, 13), (73, 19), (71, 19)]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [(79, 13), (73, 19), (79, 13), (73, 19), (71, 19)]
    );
}

const GAMMAS: [f64; 3] = [1.4, 1.1, 5.0 / 3.0];
const MACHS: [f64; 4] = [1.001, 1.5, 3.0, 20.0];

type Pair = (
    fn(f64, f64) -> Result<f64, Error>,
    fn(f64, f64) -> Result<f64, Error>,
);

#[test]
fn round_trip_recovers_upstream_mach() {
    let pairs: [Pair; 5] = [
        (
            normal_shock_pressure_ratio,
            normal_shock_mach_from_pressure_ratio,
        ),
        (
            normal_shock_density_ratio,
            normal_shock_mach_from_density_ratio,
        ),
        (
            normal_shock_temperature_ratio,
            normal_shock_mach_from_temperature_ratio,
        ),
        (normal_shock_mach, normal_shock_mach_from_downstream_mach),
        (
            normal_shock_total_pressure_ratio,
            normal_shock_mach_from_total_pressure_ratio,
        ),
    ];
    for gamma in GAMMAS {
        for mach in MACHS {
            for (forward, inverse) in pairs {
                let ratio = forward(gamma, mach).expect("forward value");
                let back = inverse(gamma, ratio).expect("inverse value");
                assert!(
                    (back - mach).abs() <= 1e-10 * mach,
                    "gamma {gamma} mach {mach} ratio {ratio} back {back}"
                );
            }
        }
    }
}

#[test]
fn no_shock_is_mach_one() {
    for gamma in GAMMAS {
        assert_eq!(
            normal_shock_mach_from_pressure_ratio(gamma, 1.0).unwrap(),
            1.0
        );
        assert_eq!(
            normal_shock_mach_from_density_ratio(gamma, 1.0).unwrap(),
            1.0
        );
        assert_eq!(
            normal_shock_mach_from_temperature_ratio(gamma, 1.0).unwrap(),
            1.0
        );
        assert_eq!(
            normal_shock_mach_from_downstream_mach(gamma, 1.0).unwrap(),
            1.0
        );
        assert_eq!(
            normal_shock_mach_from_total_pressure_ratio(gamma, 1.0).unwrap(),
            1.0
        );
    }
    let one = 1.0_f32;
    assert_eq!(
        normal_shock_mach_from_pressure_ratio(1.4_f32, one).unwrap(),
        one
    );
    assert_eq!(
        normal_shock_mach_from_density_ratio(1.4_f32, one).unwrap(),
        one
    );
    assert_eq!(
        normal_shock_mach_from_temperature_ratio(1.4_f32, one).unwrap(),
        one
    );
    assert_eq!(
        normal_shock_mach_from_downstream_mach(1.4_f32, one).unwrap(),
        one
    );
    assert_eq!(
        normal_shock_mach_from_total_pressure_ratio(1.4_f32, one).unwrap(),
        one
    );
}

#[test]
fn limits_have_no_value() {
    assert!(matches!(
        normal_shock_mach_from_density_ratio(1.4, 6.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        normal_shock_mach_from_downstream_mach(1.4, 0.3),
        Err(Error::NoValue { .. })
    ));
    for gamma in GAMMAS {
        assert!(matches!(
            normal_shock_mach_from_pressure_ratio(gamma, 0.5),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            normal_shock_mach_from_temperature_ratio(gamma, 0.5),
            Err(Error::NoValue { .. })
        ));
    }
}

#[test]
fn total_pressure_approaches_isothermal_limit() {
    // As gamma tends to one, ln(p02/p01) = ln(M^2) - (M^2 - M^-2) / 2.
    // This independent limit detects cancellation in the forward function used by the solver.
    for mach in [1.5_f64, 2.0, 3.0, 5.0] {
        let squared = mach * mach;
        let limit = (squared.ln() - (squared - squared.recip()) / 2.0).exp();
        let ratio = normal_shock_total_pressure_ratio(1.0 + f64::EPSILON, mach).unwrap();
        assert!((ratio / limit - 1.0).abs() < 1e-12, "mach {mach}");
        let ratio = normal_shock_total_pressure_ratio(1.0 + f32::EPSILON, mach as f32).unwrap();
        assert!((f64::from(ratio) / limit - 1.0).abs() < 1e-4, "mach {mach}");
    }
}

//! Tests of the Rayleigh-flow ratios: the replay of every fixture row with the routes
//! O, X and P, and properties of the relations.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_fluid_compressible::rayleigh::{
    rayleigh_density_ratio, rayleigh_pressure_ratio, rayleigh_temperature_ratio,
    rayleigh_total_pressure_ratio, rayleigh_total_temperature_ratio, rayleigh_velocity_ratio,
};
use ricemath_fluid_compressible::{Error, Float};

fn replay_counts<T: Float>() -> [(usize, usize); 6] {
    let r = common::replay::<T, _>("rayleigh_pressure_ratio", |_, a| {
        rayleigh_pressure_ratio(a[0], a[1])
    });
    let pressure = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("rayleigh_temperature_ratio", |_, a| {
        rayleigh_temperature_ratio(a[0], a[1])
    });
    let temperature = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("rayleigh_density_ratio", |_, a| {
        rayleigh_density_ratio(a[0], a[1])
    });
    let density = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("rayleigh_velocity_ratio", |_, a| {
        rayleigh_velocity_ratio(a[0], a[1])
    });
    let velocity = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("rayleigh_total_temperature_ratio", |_, a| {
        rayleigh_total_temperature_ratio(a[0], a[1])
    });
    let total_temperature = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("rayleigh_total_pressure_ratio", |_, a| {
        rayleigh_total_pressure_ratio(a[0], a[1])
    });
    let total_pressure = (r.rows, r.error_rows);
    [
        pressure,
        temperature,
        density,
        velocity,
        total_temperature,
        total_pressure,
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_counts::<f64>(),
        [(121, 7), (121, 7), (122, 14), (121, 7), (121, 7), (121, 16)]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_counts::<f32>(),
        [(115, 7), (115, 7), (122, 14), (121, 7), (121, 7), (121, 22)]
    );
}

const GAMMAS: [f64; 3] = [1.4, 1.1, 5.0 / 3.0];

/// Route P: at Mach 1 every ratio is 1.
#[test]
fn sonic_state_is_one() {
    for g in GAMMAS {
        let ratios = [
            rayleigh_pressure_ratio(g, 1.0).unwrap(),
            rayleigh_temperature_ratio(g, 1.0).unwrap(),
            rayleigh_density_ratio(g, 1.0).unwrap(),
            rayleigh_velocity_ratio(g, 1.0).unwrap(),
            rayleigh_total_temperature_ratio(g, 1.0).unwrap(),
            rayleigh_total_pressure_ratio(g, 1.0).unwrap(),
        ];
        for r in ratios {
            assert!((r - 1.0).abs() <= 4.0 * f64::EPSILON, "g={g}: {r}");
        }
    }
}

/// Route P: `T/T*` has its maximum `(gamma + 1)^2 / (4 gamma)` at `M = 1 / sqrt(gamma)`.
#[test]
fn temperature_ratio_maximum() {
    for g in GAMMAS {
        let m = 1.0 / g.sqrt();
        let got = rayleigh_temperature_ratio(g, m).unwrap();
        let expect = (g + 1.0) * (g + 1.0) / (4.0 * g);
        assert!(
            (got / expect - 1.0).abs() <= 16.0 * f64::EPSILON,
            "g={g}: got {got}, expect {expect}"
        );
    }
}

/// Route P: mass conservation `rho/rho* * V/V* = 1`, and `T0/T0* < 1` off Mach 1.
#[test]
fn mass_flux_and_total_temperature_below_one() {
    for g in GAMMAS {
        for m in [0.2, 0.8, 2.0, 5.0] {
            let rho = rayleigh_density_ratio(g, m).unwrap();
            let v = rayleigh_velocity_ratio(g, m).unwrap();
            assert!(
                (rho * v - 1.0).abs() <= 16.0 * f64::EPSILON,
                "g={g} m={m}: rho={rho} v={v}"
            );
            let t0 = rayleigh_total_temperature_ratio(g, m).unwrap();
            assert!(t0 < 1.0, "g={g} m={m}: {t0}");
        }
    }
}

/// Route P: Mach 0 limits, and `rho/rho*` rejected there.
#[test]
fn mach_zero() {
    for g in GAMMAS {
        assert_eq!(rayleigh_temperature_ratio(g, 0.0), Ok(0.0));
        assert_eq!(rayleigh_velocity_ratio(g, 0.0), Ok(0.0));
        assert_eq!(rayleigh_total_temperature_ratio(g, 0.0), Ok(0.0));
        assert!(matches!(
            rayleigh_density_ratio(g, 0.0),
            Err(Error::InvalidInput { name: "mach", .. })
        ));
    }
}

/// Route P: `p0/p0*` at Mach 0 for gamma 1.4 is `(gamma + 1) (2 / (gamma + 1))^(gamma / (gamma - 1))`.
#[test]
fn total_pressure_at_mach_zero() {
    let r = rayleigh_total_pressure_ratio(1.4_f64, 0.0).unwrap();
    let expect = 2.4 * (2.0_f64 / 2.4).powf(3.5);
    assert!(
        (r / expect - 1.0).abs() <= 1e-14,
        "got {r}, expect {expect}"
    );
}

/// The input checks come first, gamma before mach.
#[test]
fn gamma_is_checked_before_mach() {
    assert!(matches!(
        rayleigh_density_ratio(0.5_f64, 0.0),
        Err(Error::InvalidInput { name: "gamma", .. })
    ));
    assert!(matches!(
        rayleigh_pressure_ratio(1.0_f64, -1.0),
        Err(Error::InvalidInput { name: "gamma", .. })
    ));
    assert!(matches!(
        rayleigh_velocity_ratio(1.4_f32, f32::NAN),
        Err(Error::InvalidInput { name: "mach", .. })
    ));
    assert!(matches!(
        rayleigh_total_pressure_ratio(1.4_f64, f64::NEG_INFINITY),
        Err(Error::InvalidInput { name: "mach", .. })
    ));
}

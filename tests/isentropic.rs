//! Tests of the isentropic relations (seed): the replay of every fixture row with the routes
//! O, X and P, and properties of the relations.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_fluid_compressible::isentropic::{
    isentropic_area_ratio, isentropic_density_ratio, isentropic_pressure_ratio,
    isentropic_temperature_ratio,
};
use ricemath_fluid_compressible::{Error, Float};

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 4] {
    [
        counts(common::replay::<T, _>(
            "isentropic_temperature_ratio",
            |_, a| isentropic_temperature_ratio(a[0], a[1]),
        )),
        counts(common::replay::<T, _>(
            "isentropic_pressure_ratio",
            |_, a| isentropic_pressure_ratio(a[0], a[1]),
        )),
        counts(common::replay::<T, _>(
            "isentropic_density_ratio",
            |_, a| isentropic_density_ratio(a[0], a[1]),
        )),
        counts(common::replay::<T, _>("isentropic_area_ratio", |_, a| {
            isentropic_area_ratio(a[0], a[1])
        })),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [(121, 7), (121, 16), (121, 16), (122, 23)]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [(121, 11), (121, 24), (121, 22), (122, 29)]
    );
}

const GAMMAS: [f64; 4] = [1.4, 1.1, 5.0 / 3.0, 1.0 + 1.0 / 1_048_576.0];

/// Route P: the gas law at the stagnation state, p0/p = (rho0/rho) (T0/T).
#[test]
fn gas_law_links_the_three_ratios() {
    for g in GAMMAS {
        for m in [0.01, 0.3, 1.0, 2.5, 7.0] {
            let t = isentropic_temperature_ratio(g, m).unwrap();
            let p = isentropic_pressure_ratio(g, m).unwrap();
            let rho = isentropic_density_ratio(g, m).unwrap();
            let k = 64.0 * (1.0 + p.ln().abs());
            assert!(common::close(rho * t, p, k), "g={g} m={m}: {p} {rho} {t}");
        }
    }
}

/// Route P: the area ratio has its minimum 1 at Mach 1, and the subsonic and supersonic
/// sides rise away from it.
#[test]
fn area_ratio_has_its_minimum_at_mach_one() {
    for g in GAMMAS {
        assert_eq!(isentropic_area_ratio(g, 1.0), Ok(1.0));
        let mut prev = f64::INFINITY;
        for m in [0.01, 0.1, 0.5, 0.9, 0.999] {
            let a = isentropic_area_ratio(g, m).unwrap();
            assert!(a > 1.0 && a < prev, "g={g} m={m}");
            prev = a;
        }
        let mut prev = 1.0;
        for m in [1.001, 1.1, 2.0, 5.0, 20.0] {
            let a = isentropic_area_ratio(g, m).unwrap();
            assert!(a > prev, "g={g} m={m}");
            prev = a;
        }
    }
}

/// Route P: as gamma goes to 1, p0/p goes to exp(M^2 / 2) (the isothermal limit).
#[test]
fn pressure_ratio_near_gamma_one() {
    let g = 1.0 + 1.0 / 1_048_576.0;
    for m in [0.1_f64, 1.0, 3.0] {
        let p = isentropic_pressure_ratio(g, m).unwrap();
        let limit = (m * m / 2.0).exp();
        assert!((p / limit - 1.0).abs() < 1e-5 * (1.0 + m.powi(4)), "m={m}");
    }
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for g in [1.4_f32, 1.3, 5.0 / 3.0] {
        for m in [0.0_f32, 0.5, 1.0, 2.0, 10.0] {
            let (g64, m64) = (f64::from(g), f64::from(m));
            let pairs = [
                (
                    isentropic_temperature_ratio(g, m).unwrap(),
                    isentropic_temperature_ratio(g64, m64).unwrap(),
                ),
                (
                    isentropic_pressure_ratio(g, m).unwrap(),
                    isentropic_pressure_ratio(g64, m64).unwrap(),
                ),
                (
                    isentropic_density_ratio(g, m).unwrap(),
                    isentropic_density_ratio(g64, m64).unwrap(),
                ),
            ];
            for (a, b) in pairs {
                let rel = (f64::from(a) - b).abs() / b;
                assert!(rel < 64.0 * f64::from(f32::EPSILON), "g={g} m={m}");
            }
        }
    }
}

/// The input checks come first, gamma before mach.
#[test]
fn gamma_is_checked_before_mach() {
    assert!(matches!(
        isentropic_area_ratio(0.5_f64, -1.0),
        Err(Error::InvalidInput { name: "gamma", .. })
    ));
    assert!(matches!(
        isentropic_temperature_ratio(1.4_f32, f32::NAN),
        Err(Error::InvalidInput { name: "mach", .. })
    ));
}

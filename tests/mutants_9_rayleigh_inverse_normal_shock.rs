//! Observable boundary contracts for the ninth inverse/shock mutation audit.
use ricemath_fluid_compressible::{
    Error, Regime, fanno_mach_from_temperature_ratio, normal_shock_mach_from_temperature_ratio,
    normal_shock_total_pressure_ratio, rayleigh_mach_from_total_pressure_ratio,
    rayleigh_mach_from_total_temperature_ratio,
};

#[test]
fn sonic_equalities_and_adjacent_domain_boundaries() {
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        for gamma in [1.0 + f64::EPSILON, 2.0, 3.0] {
            assert_eq!(
                rayleigh_mach_from_total_temperature_ratio(gamma, 1.0, regime),
                Ok(1.0)
            );
            assert_eq!(
                rayleigh_mach_from_total_pressure_ratio(gamma, 1.0, regime),
                Ok(1.0)
            );
            assert!(matches!(
                rayleigh_mach_from_total_temperature_ratio(
                    gamma,
                    f64::from_bits(1.0_f64.to_bits() + 1),
                    regime
                ),
                Err(Error::NoValue { .. })
            ));
            assert!(matches!(
                rayleigh_mach_from_total_pressure_ratio(
                    gamma,
                    f64::from_bits(1.0_f64.to_bits() - 1),
                    regime
                ),
                Err(Error::NoValue { .. })
            ));
        }
    }
}

#[test]
fn fanno_exact_upper_limit_and_neighbor() {
    // gamma = 3 gives the exact upper temperature ratio 2 and Mach 0.
    assert_eq!(fanno_mach_from_temperature_ratio(3.0_f64, 2.0), Ok(0.0));
    assert_eq!(fanno_mach_from_temperature_ratio(3.0_f32, 2.0), Ok(0.0));
    assert!(matches!(
        fanno_mach_from_temperature_ratio(3.0, f64::from_bits(2.0_f64.to_bits() + 1)),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn shock_temperature_inverse_has_an_exact_root() {
    // With gamma = 2 and M = 2, conservation gives T2/T1 = 5/2 exactly.
    assert_eq!(
        normal_shock_mach_from_temperature_ratio(2.0_f64, 2.5),
        Ok(2.0)
    );
    assert_eq!(
        normal_shock_mach_from_temperature_ratio(2.0_f32, 2.5),
        Ok(2.0)
    );
}

#[test]
fn million_mach_pressure_underflows_on_both_sides_of_the_switch() {
    for mach in [f64::from_bits(1e6_f64.to_bits() - 1), 1e6] {
        for gamma in [1.0 + f64::EPSILON, 1.001, 1.009] {
            assert_eq!(
                normal_shock_total_pressure_ratio(gamma, mach)
                    .unwrap()
                    .to_bits(),
                0
            );
        }
    }
    for mach in [f32::from_bits(1e6_f32.to_bits() - 1), 1e6] {
        for gamma in [1.0 + f32::EPSILON, 1.001, 1.009] {
            assert_eq!(
                normal_shock_total_pressure_ratio(gamma, mach)
                    .unwrap()
                    .to_bits(),
                0
            );
        }
    }
}

#[test]
fn largest_finite_pressure_target_remains_bracketed() {
    for gamma in [1.0 + f64::EPSILON, 1.4, 3.0, f64::MAX] {
        let mach =
            rayleigh_mach_from_total_pressure_ratio(gamma, f64::MAX, Regime::Supersonic).unwrap();
        assert!(mach.is_finite() && mach > 1.0);
    }
    for gamma in [1.0 + f32::EPSILON, 1.4, 3.0, f32::MAX] {
        let mach =
            rayleigh_mach_from_total_pressure_ratio(gamma, f32::MAX, Regime::Supersonic).unwrap();
        assert!(mach.is_finite() && mach > 1.0);
    }
}

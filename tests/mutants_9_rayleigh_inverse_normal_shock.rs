//! Exact endpoint checks for the remaining inverse and shock mutations.
use ricemath_fluid_compressible::{
    Error, Regime, fanno_mach_from_temperature_ratio,
    normal_shock_mach_from_temperature_ratio, normal_shock_total_pressure_ratio,
    rayleigh_mach_from_total_pressure_ratio, rayleigh_mach_from_total_temperature_ratio,
};

#[test]
fn sonic_endpoints_return_exactly_one_on_both_branches() {
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        assert_eq!(
            rayleigh_mach_from_total_temperature_ratio(3.0_f64, 1.0, regime),
            Ok(1.0)
        );
        assert_eq!(
            rayleigh_mach_from_total_pressure_ratio(3.0_f32, 1.0, regime),
            Ok(1.0)
        );
    }
    assert_eq!(fanno_mach_from_temperature_ratio(3.0_f64, 1.0), Ok(1.0));
    assert_eq!(fanno_mach_from_temperature_ratio(3.0_f32, 2.0), Ok(0.0));
    // The exact shock at gamma = 2, Mach = 2 has T2/T1 = 5/2.
    assert_eq!(normal_shock_mach_from_temperature_ratio(2.0_f64, 2.5), Ok(2.0));
}

#[test]
fn million_mach_weak_gamma_pressure_underflows_to_zero() {
    for gamma in [1.0 + f64::EPSILON, 1.001, 1.009] {
        assert_eq!(normal_shock_total_pressure_ratio(gamma, 1e6), Ok(0.0));
    }
    for gamma in [1.0 + f32::EPSILON, 1.001, 1.009] {
        assert_eq!(normal_shock_total_pressure_ratio(gamma, 1e6_f32), Ok(0.0));
    }
}

#[test]
fn total_pressure_branch_does_not_turn_growth_errors_into_zero() {
    let result = rayleigh_mach_from_total_pressure_ratio(
        1.0 + f32::EPSILON,
        f32::MAX,
        Regime::Supersonic,
    );
    assert!(matches!(result, Ok(mach) if mach >= 1.0));
    assert!(matches!(
        rayleigh_mach_from_total_pressure_ratio(3.0_f64, 2.0, Regime::Subsonic),
        Err(Error::NoValue { .. })
    ));
}

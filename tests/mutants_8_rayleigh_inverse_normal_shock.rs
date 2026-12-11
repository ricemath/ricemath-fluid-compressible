//! Boundary tests for the mutants of `docs/mutants/8-rayleigh-inverse-normal-shock.md`.
//!
//! The 15 mutants of that list are equivalent. These tests pin, through the public API,
//! the code facts that the document names as the reasons.
use ricemath_fluid_compressible::{
    Error, Regime, fanno_mach_from_temperature_ratio, rayleigh_mach_from_total_pressure_ratio,
    rayleigh_mach_from_total_temperature_ratio,
};

#[test]
fn ratio_one_returns_mach_one_before_the_strict_comparisons() {
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        assert_eq!(
            rayleigh_mach_from_total_temperature_ratio(1.4_f64, 1.0, regime),
            Ok(1.0)
        );
        assert_eq!(
            rayleigh_mach_from_total_pressure_ratio(1.4_f64, 1.0, regime),
            Ok(1.0)
        );
    }
}

#[test]
fn temperature_ratio_above_one_has_no_value_just_above_the_limit() {
    let up = f64::from_bits(1.0_f64.to_bits() + 1);
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        assert!(matches!(
            rayleigh_mach_from_total_temperature_ratio(1.4_f64, up, regime),
            Err(Error::NoValue { .. })
        ));
    }
}

#[test]
fn fanno_temperature_ratio_one_is_mach_one() {
    // At ratio 1 the second operand `0 > gamma - 1` is false, so `>` and `>=` agree.
    assert_eq!(fanno_mach_from_temperature_ratio(1.4_f64, 1.0), Ok(1.0));
}

#[test]
fn supersonic_total_pressure_huge_ratio_is_finite() {
    // `total_pressure_at` caps the forward ratio, so the supersonic solve never fails.
    let m = rayleigh_mach_from_total_pressure_ratio(1.4_f64, 1.0e300, Regime::Supersonic);
    assert!(m.is_ok_and(|v| v.is_finite() && v > 1.0));
}

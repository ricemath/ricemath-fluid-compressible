//! Boundary tests for the mutants of `docs/mutants/7-rayleigh-inverse-normal-shock.md`.
//!
//! Most mutants of that list are equivalent. These tests pin, through the public API,
//! the code facts that the document names as the reasons, so a later change that breaks
//! one of those facts is seen. Values come from exact mathematics.
use ricemath_fluid_compressible::{
    Error, Regime, fanno_mach_from_temperature_ratio, normal_shock_total_pressure_ratio,
    rayleigh_mach_from_total_pressure_ratio, rayleigh_mach_from_total_temperature_ratio,
};

fn next_up(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}

fn next_down(x: f64) -> f64 {
    f64::from_bits(x.to_bits() - 1)
}

#[test]
fn rayleigh_total_temperature_ratio_one_is_mach_one_and_above_one_has_no_value() {
    // Line 94 returns Mach 1 for ratio 1 before the `ratio > 1` test of line 98.
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        assert_eq!(
            rayleigh_mach_from_total_temperature_ratio(1.4_f64, 1.0, regime),
            Ok(1.0)
        );
        assert!(matches!(
            rayleigh_mach_from_total_temperature_ratio(1.4_f64, next_up(1.0), regime),
            Err(Error::NoValue { .. })
        ));
    }
}

#[test]
fn rayleigh_total_pressure_ratio_one_is_mach_one_and_below_one_has_no_value() {
    // Line 170 returns Mach 1 for ratio 1 before the `ratio < 1` test of line 173.
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        assert_eq!(
            rayleigh_mach_from_total_pressure_ratio(1.4_f64, 1.0, regime),
            Ok(1.0)
        );
        assert!(matches!(
            rayleigh_mach_from_total_pressure_ratio(1.4_f64, next_down(1.0), regime),
            Err(Error::NoValue { .. })
        ));
    }
}

#[test]
fn rayleigh_total_pressure_supersonic_branch_solves_huge_ratios() {
    // On the supersonic branch the solver does not give `NoValue` for a large finite
    // ratio, so the match guard of line 193 is never needed there.
    for ratio in [1e3_f64, 1e30, 1e300] {
        let mach = rayleigh_mach_from_total_pressure_ratio(1.4_f64, ratio, Regime::Supersonic);
        assert!(
            mach.is_ok_and(|m| m > 1.0 && m.is_finite()),
            "{ratio:e}: {mach:?}"
        );
    }
}

#[test]
fn fanno_temperature_ratio_one_is_accepted() {
    // At ratio 1 the second operand of line 215 is `0 > gamma - 1`, false for gamma > 1.
    for gamma in [1.001_f64, 1.4, 5.0 / 3.0, 3.0] {
        let mach = fanno_mach_from_temperature_ratio(gamma, 1.0);
        assert!(
            mach.is_ok_and(|m| (m - 1.0).abs() < 1e-12),
            "{gamma}: {mach:?}"
        );
    }
}

#[test]
fn normal_shock_total_pressure_ratio_at_mach_one_million_is_zero_near_gamma_one() {
    // At Mach 1e6 with gamma - 1 below 0.01 the exponent is below -2000 in both forms
    // of line 237, so the result is exactly 0.
    for gamma in [next_up(1.0), 1.001, next_down(1.01)] {
        assert_eq!(normal_shock_total_pressure_ratio(gamma, 1e6_f64), Ok(0.0));
    }
    assert_eq!(
        normal_shock_total_pressure_ratio(1.005_f32, 1e6_f32),
        Ok(0.0)
    );
}

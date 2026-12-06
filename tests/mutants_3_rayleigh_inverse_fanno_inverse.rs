//! Regression tests for inverse branch limits and large-parameter arithmetic.
use ricemath_fluid_compressible::{
    Error, Regime, fanno_friction_parameter, fanno_mach_from_friction_parameter,
    fanno_mach_from_temperature_ratio, normal_shock_mach_from_downstream_mach,
    normal_shock_mach_from_temperature_ratio, normal_shock_total_pressure_ratio,
};

#[test]
fn fanno_closed_temperature_endpoint_accepts_zero_mach() {
    // gamma = 3 has exact T/T* = 2 at Mach zero.
    assert_eq!(fanno_mach_from_temperature_ratio(3.0_f64, 2.0), Ok(0.0));
    assert_eq!(fanno_mach_from_temperature_ratio(3.0_f32, 2.0), Ok(0.0));
}

#[test]
fn fanno_supersonic_limit_rejects_large_friction() {
    // For gamma = 3 the limit is (2 ln 2 - 1)/3 < 1/4.
    for value in [9.0 / 64.0, 0.25, 0.5, 1.0] {
        assert_eq!(
            fanno_mach_from_friction_parameter(3.0_f64, value, Regime::Supersonic),
            Err(Error::NoValue {
                reason: "no finite Mach number of the branch gives the value",
            })
        );
    }
}

#[test]
fn large_gamma_shock_inverses_preserve_sonic_limit() {
    // The next float above one is an attainable weak shock even as gamma grows.
    let ratio = f64::from_bits(1.0_f64.to_bits() + 1);
    let mach = normal_shock_mach_from_temperature_ratio(1e60_f64, ratio).unwrap();
    assert!((mach - 1.0).abs() <= 2.0 * f64::EPSILON);
    // gamma = 2, downstream Mach = 3/4 gives upstream M^2 = 41/20.
    let mach = normal_shock_mach_from_downstream_mach(2.0_f64, 0.75).unwrap();
    assert!((mach * mach - 41.0 / 20.0).abs() <= 4.0 * f64::EPSILON);
}

#[test]
fn downstream_mach_at_exact_lower_limit_is_unattainable() {
    // gamma = 2 gives the exactly representable lower Mach limit 1/2.
    assert!(matches!(
        normal_shock_mach_from_downstream_mach(2.0_f64, 0.5),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn large_mach_shock_pressure_is_positive() {
    // gamma = 3 gives p02/p01 ~ constant/M: still representable here.
    for mach in [1e6_f64, 1e8, 1e20] {
        let pressure = normal_shock_total_pressure_ratio(3.0, mach).unwrap();
        assert!(pressure > 0.0 && pressure < 1.0 / mach * 4.0);
    }
}

#[test]
fn fanno_friction_is_below_its_infinite_mach_limit() {
    // gamma = 3: the limit is (2 ln 2 - 1)/3, approached from below.
    let limit = (2.0 * libm::log(2.0) - 1.0) / 3.0;
    for mach in [10_001.0_f64, 20_000.0] {
        let friction = fanno_friction_parameter(3.0, mach).unwrap();
        assert!(friction < limit);
        assert!(limit - friction < 0.5 / (mach * mach));
    }
}

#[test]
fn downstream_domain_errors_keep_their_reason() {
    for mach in [0.0, 0.25, 0.5] {
        assert_eq!(
            normal_shock_mach_from_downstream_mach(2.0_f64, mach),
            Err(Error::NoValue {
                reason: "downstream Mach above 1 or at or below its lower limit is not a normal shock",
            })
        );
    }
    // gamma = 7 and M2 = 3/4 give M1^2 = 43/15 exactly.
    let mach = normal_shock_mach_from_downstream_mach(7.0_f64, 0.75).unwrap();
    assert!((mach * mach - 43.0 / 15.0).abs() < 8.0 * f64::EPSILON);
}

#[test]
fn shock_pressure_satisfies_exact_gamma_three_identity() {
    // Eliminating the density and pressure jumps at gamma=3 gives
    // p02^2/p01^2 * M^2 * (3 - M^-2) * (1 + M^-2)^3 = 16.
    for mach in [1e6_f64, 1_000_001.0, 2e6] {
        let pressure = normal_shock_total_pressure_ratio(3.0, mach).unwrap();
        let reciprocal_square = 1.0 / (mach * mach);
        let product = (pressure * mach).powi(2)
            * (3.0 - reciprocal_square)
            * (1.0 + reciprocal_square).powi(3);
        assert!((product - 16.0).abs() < 128.0 * f64::EPSILON);
    }
}

#[test]
fn fanno_large_gamma_friction_approaches_limit_from_below() {
    // gamma=15 has exact limiting friction (8 ln(8/7) - 1)/15.
    let limit = (8.0 * libm::log(8.0 / 7.0) - 1.0) / 15.0;
    for mach in [10_001.0_f64, 20_000.0] {
        let friction = fanno_friction_parameter(15.0, mach).unwrap();
        assert!(friction < limit);
        assert!(limit - friction < 0.5 / (mach * mach));
    }
}

#[test]
fn shock_pressure_at_exact_state_preserves_bits() {
    // gamma=3 and Mach=2 give the exact squared total-pressure ratio 1024/1375.
    // This independent algebraic value also distinguishes logarithm branches.
    let reference = libm::sqrt(1024.0 / 1375.0);
    assert_eq!(
        normal_shock_total_pressure_ratio(3.0_f64, 2.0).map(f64::to_bits),
        Ok(reference.to_bits())
    );
}

#[test]
fn shock_pressure_decreases_across_large_mach_switch() {
    // Stagnation pressure decreases with upstream Mach on the shock branch.
    let gamma = 17.0 / 16.0;
    let switch = 1e6_f64;
    let below = f64::from_bits(switch.to_bits() - 1);
    let above = f64::from_bits(switch.to_bits() + 1);
    let left = normal_shock_total_pressure_ratio(gamma, below).unwrap();
    let center = normal_shock_total_pressure_ratio(gamma, switch).unwrap();
    let right = normal_shock_total_pressure_ratio(gamma, above).unwrap();
    assert!(left >= center && center >= right);
}

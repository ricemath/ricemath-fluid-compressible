//! Boundary regressions for the Rayleigh inverse mutation survivors.
use ricemath_fluid_compressible::{
    Error, Regime, rayleigh_mach_from_pressure_ratio, rayleigh_mach_from_total_pressure_ratio,
    rayleigh_mach_from_total_temperature_ratio,
};

#[test]
fn temperature_supersonic_limit_is_open() {
    // gamma = 2 has the exact limiting ratio 3/4.
    for ratio in [0.5, 0.75] {
        assert_eq!(
            rayleigh_mach_from_total_temperature_ratio(2.0_f64, ratio, Regime::Supersonic),
            Err(Error::NoValue {
                reason: "no Mach number of the branch gives the temperature ratio",
            })
        );
    }
    // gamma = 3, M = 2 gives the exact ratio 160/169 > 1/2.
    let mach =
        rayleigh_mach_from_total_temperature_ratio(3.0_f64, 160.0 / 169.0, Regime::Supersonic)
            .unwrap();
    assert!((mach - 2.0).abs() < 1e-13);
}

#[test]
fn invalid_ratio_reports_the_public_domain_error() {
    assert_eq!(
        rayleigh_mach_from_total_temperature_ratio(2.0_f64, 1.25, Regime::Subsonic),
        Err(Error::NoValue {
            reason: "no Mach number of the branch gives the temperature ratio",
        })
    );
    for ratio in [0.0, 4.0] {
        assert_eq!(
            rayleigh_mach_from_pressure_ratio(2.0_f64, ratio),
            Err(Error::NoValue {
                reason: "no finite Mach number gives the pressure ratio",
            })
        );
    }
}

#[test]
fn pressure_endpoint_straddles_exact_sqrt_two() {
    // For gamma = 3 the exact Mach-zero stagnation ratio is sqrt(2).
    let lower = f64::from_bits(0x3ff6_a09e_667f_3bcc);
    let upper = f64::from_bits(lower.to_bits() + 1);
    assert!(rayleigh_mach_from_total_pressure_ratio(3.0, lower, Regime::Subsonic).is_ok());
    assert_eq!(
        rayleigh_mach_from_total_pressure_ratio(3.0, upper, Regime::Subsonic),
        Err(Error::NoValue {
            reason: "no Mach number of the branch gives the total pressure ratio",
        })
    );
}

#[test]
fn exact_endpoints_preserve_bits_for_both_float_types() {
    // Given sonic ratios and the closed static-pressure endpoint, inversion
    // returns the exact endpoint, including the sign bit of zero.
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        assert_eq!(
            rayleigh_mach_from_total_temperature_ratio(2.0_f32, 1.0, regime)
                .unwrap()
                .to_bits(),
            1.0_f32.to_bits()
        );
        assert_eq!(
            rayleigh_mach_from_total_pressure_ratio(2.0_f64, 1.0, regime)
                .unwrap()
                .to_bits(),
            1.0_f64.to_bits()
        );
    }
    assert_eq!(
        rayleigh_mach_from_pressure_ratio(2.0_f32, 3.0)
            .unwrap()
            .to_bits(),
        0.0_f32.to_bits()
    );
    assert_eq!(
        rayleigh_mach_from_total_temperature_ratio(2.0_f64, 0.0, Regime::Subsonic)
            .unwrap()
            .to_bits(),
        0.0_f64.to_bits()
    );
}

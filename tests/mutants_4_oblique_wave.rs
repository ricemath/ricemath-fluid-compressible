//! Mutation-kill tests for `src/oblique_wave.rs`: the Mach-angle branch at `M == 2`.
use ricemath_fluid_compressible::Float;
use ricemath_fluid_compressible::ShockBranch;
use ricemath_fluid_compressible::oblique_wave::oblique_shock_wave_angle;

/// Bits of the two forms of the Mach angle at zero deflection, weak branch.
fn atan_form(m: f64) -> f64 {
    Float::atan2(1.0_f64, Float::sqrt((m - 1.0) * (m + 1.0)))
}

fn asin_form(m: f64) -> f64 {
    Float::asin(1.0 / m)
}

#[test]
fn mach_angle_uses_atan2_form_up_to_and_including_mach_two() {
    // The two forms differ in the last bits at these Mach numbers, so a swapped comparison shows.
    let mut distinct_below = 0;
    let mut distinct_above = 0;
    for i in 0..=400 {
        let m = 1.0 + f64::from(i) * 0.0025;
        let got = oblique_shock_wave_angle(1.4_f64, m, 0.0, ShockBranch::Weak).unwrap();
        assert_eq!(got.to_bits(), atan_form(m).to_bits(), "M = {m}");
        if atan_form(m).to_bits() != asin_form(m).to_bits() {
            distinct_below += 1;
        }
    }
    for i in 1..=400 {
        let m = 2.0 + f64::from(i) * 0.0125;
        let got = oblique_shock_wave_angle(1.4_f64, m, 0.0, ShockBranch::Weak).unwrap();
        assert_eq!(got.to_bits(), asin_form(m).to_bits(), "M = {m}");
        if atan_form(m).to_bits() != asin_form(m).to_bits() {
            distinct_above += 1;
        }
    }
    // The test only tells the forms apart if they differ somewhere on each side.
    assert!(distinct_below > 0);
    assert!(distinct_above > 0);
}

//! Mutation-kill tests for `rayleigh_mach_from_total_temperature_ratio` (`src/rayleigh_inverse.rs`).
//!
//! The other mutants of `docs/mutants/6-rayleigh-inverse-normal-shock.md` are equivalent.
use ricemath_fluid_compressible::{
    Regime, rayleigh_mach_from_total_temperature_ratio, rayleigh_total_temperature_ratio,
};

/// The distance of the forward ratio at `mach` from `ratio`.
fn miss(gamma: f64, ratio: f64, mach: f64) -> f64 {
    let forward = rayleigh_total_temperature_ratio(gamma, mach).unwrap_or(f64::NAN);
    (forward - ratio).abs()
}

/// Asserts that the subsonic inverse at `ratio` gives the float whose forward ratio is
/// nearest to `ratio` among it and its two neighbours.
fn assert_best_float(gamma: f64, ratio: f64) {
    let mach = rayleigh_mach_from_total_temperature_ratio(gamma, ratio, Regime::Subsonic);
    let mach = mach.unwrap_or(f64::NAN);
    let below = f64::from_bits(mach.to_bits() - 1);
    let above = f64::from_bits(mach.to_bits() + 1);
    let here = miss(gamma, ratio, mach);
    assert!(
        here <= miss(gamma, ratio, below) && here <= miss(gamma, ratio, above),
        "gamma {gamma}, ratio {ratio:e}: Mach {mach:e} is not the best float"
    );
}

#[test]
fn ratio_exactly_epsilon_squared_goes_to_the_solver() {
    // At ratio == EPSILON^2 exactly the solver runs. With gamma 1e6 it gives the best
    // float; the leading-term shortcut (the mutant `ratio <= EPSILON^2`) gives the
    // float above it, whose forward ratio is two times farther from the ratio.
    assert_best_float(1e6, f64::EPSILON * f64::EPSILON);
}

#[test]
fn ratios_just_below_two_epsilon_go_to_the_solver() {
    // Just below 2 EPSILON the O(M^2) term is near one ulp. The solver gives the best
    // float; the leading-term shortcut (the mutant threshold EPSILON + EPSILON) does not.
    let mut ratio = 2.0 * f64::EPSILON;
    for _ in 0..3 {
        ratio = f64::from_bits(ratio.to_bits() - 1);
        assert_best_float(1.4, ratio);
    }
}

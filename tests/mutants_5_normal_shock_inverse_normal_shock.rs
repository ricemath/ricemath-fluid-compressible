//! Mutation-kill tests for `normal_shock_mach_from_density_ratio` (`src/normal_shock_inverse.rs`).
//!
//! The other mutants of `docs/mutants/5-normal-shock-inverse-normal-shock.md` are equivalent.
use ricemath_fluid_compressible::{Error, normal_shock_mach_from_density_ratio};
use std::fs;

/// The input `ratio` of the f64 fixture row of `normal_shock_mach_from_density_ratio`
/// with gamma `gamma` and an oracle Mach number exactly equal to `mach`.
fn fixture_ratio(gamma: &str, mach: f64) -> f64 {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/values.tsv");
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut found = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() > 6
            && c[0] == "normal_shock_mach_from_density_ratio"
            && c[1] == gamma
            && c[5] == "-"
            && c[6]
                .parse::<f64>()
                .is_ok_and(|o| o.to_bits() == mach.to_bits())
        {
            found.push(c[3].parse::<f64>().unwrap_or(f64::NAN));
        }
    }
    assert_eq!(
        found.len(),
        1,
        "one fixture row for gamma {gamma}, Mach {mach}"
    );
    found[0]
}

#[test]
fn density_inverse_gives_exact_mach_three_at_gamma_1_3() {
    // The fixture oracle at this input is exactly 3. The real path
    // 2 r / ((g + 1) - (g - 1) r) gives the bits of 3; the near-limit path
    // 2 r / (2 - (g - 1)(r - 1)) gives the float below 3. A mutant that sends
    // every ratio to the near-limit path (gp1 = gamma - 1, or a threshold
    // gp1 + EPSILON or gp1 / EPSILON) changes the result.
    let ratio = fixture_ratio("1.3", 3.0);
    let mach = normal_shock_mach_from_density_ratio(1.3_f64, ratio);
    assert_eq!(mach.map(f64::to_bits), Ok(3.0_f64.to_bits()));
}

const LIMIT_REASON: &str =
    "a density ratio at or above (gamma + 1) / (gamma - 1) is not a normal shock";

#[test]
fn density_inverse_at_rounded_limit_reports_the_limit() {
    // At these inputs (found by a search) the gap 2 - (g - 1)(r - 1) rounds to
    // exactly 0 while the rounded gamma limit is above gamma: the ratio is the
    // limit to the rounding of the type. The result is the limit error, not
    // the error of an infinite result (the mutant `delta >= 0`).
    assert_eq!(
        normal_shock_mach_from_density_ratio(15.217_173_993_313_207_f64, 1.140_674_933_073_244),
        Err(Error::NoValue {
            reason: LIMIT_REASON
        })
    );
    assert_eq!(
        normal_shock_mach_from_density_ratio(1.296_269_8_f32, 7.750_604),
        Err(Error::NoValue {
            reason: LIMIT_REASON
        })
    );
    assert_eq!(
        normal_shock_mach_from_density_ratio(1.139_954_7_f32, 15.290_339),
        Err(Error::NoValue {
            reason: LIMIT_REASON
        })
    );
}

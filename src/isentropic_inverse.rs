//! The Mach number of isentropic flow from a stagnation ratio or from the area ratio.
//!
//! Status: planned. Row `ISENTROPIC-INVERSE-SOLVES` writes this module and its test file
//! `tests/isentropic_inverse.rs`, and sets `status: implemented` in
//! `spec/isentropic_inverse.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn isentropic_mach_from_temperature_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! pub fn isentropic_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! pub fn isentropic_mach_from_density_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! pub fn isentropic_mach_from_area_ratio<T: Float>(gamma: T, ratio: T, regime: Regime) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (column `branch`: `subsonic` or `supersonic` for the area ratio).
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `ratio` finite and at least 0
//! (`crate::error::check_non_negative("ratio", ratio)`). A ratio below 1 is
//! `Error::NoValue` (no Mach number gives it).
//!
//! Method (design points C6 and C9 of `PLAN.md`), `g = gamma`:
//!
//! ```text
//! from T0/T:     M = sqrt((ratio - 1) * 2 / (g - 1))
//! from p0/p:     M = sqrt(2 / (g - 1) * exp_m1((g - 1) / g * ln(ratio)))
//! from rho0/rho: M = sqrt(2 / (g - 1) * exp_m1((g - 1) * ln(ratio)))
//! from A/A*:     ratio == 1 gives 1 for both regimes; else, with
//!                f(m) = crate::isentropic::isentropic_area_ratio(gamma, m),
//!                Regime::Subsonic:   crate::solve::solve_monotone(f, 0.5, 1, Grow::Down, ratio)
//!                Regime::Supersonic: crate::solve::solve_monotone(f, 1, 2, Grow::Up, ratio)
//! ```
//!
//! The forms with `exp_m1` keep their accuracy when `gamma` is near 1 (the power form
//! `ratio^((g - 1) / g) - 1` cancels and fails the fixture rows of `gamma = 1 + 2^-20`).
//! Each result goes through `crate::error::value`.

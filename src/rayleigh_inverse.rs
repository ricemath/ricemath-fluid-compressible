//! The Mach number of Rayleigh flow from a ratio to the sonic state.
//!
//! Status: planned. Row `RAYLEIGH-FLOW-INVERSE` writes this module and its test file
//! `tests/rayleigh_inverse.rs`, and sets `status: implemented` in
//! `spec/rayleigh_inverse.yaml`. Nothing else is in this file yet. The row needs the
//! functions of `src/rayleigh.rs` (row `RAYLEIGH-FLOW-RATIOS`).
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn rayleigh_mach_from_total_temperature_ratio<T: Float>(gamma: T, ratio: T, regime: Regime) -> Result<T, Error>
//! pub fn rayleigh_mach_from_total_pressure_ratio<T: Float>(gamma: T, ratio: T, regime: Regime) -> Result<T, Error>
//! pub fn rayleigh_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (column `branch`: `subsonic` or `supersonic` where the function has a
//! regime).
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `ratio` finite and at least 0
//! (`crate::error::check_non_negative("ratio", ratio)`). `Error::NoValue` where no Mach
//! number of the branch gives the ratio: `T0/T0*` above 1, or (supersonic) at or below
//! `(g^2 - 1) / g^2`; `p0/p0*` below 1, or (subsonic) above its value at Mach 0; `p/p*` of 0
//! or above `g + 1`.
//!
//! Method (design points C6 and C9 of `PLAN.md`), `g = gamma`:
//!
//! ```text
//! T0/T0*:  ratio == 1 gives 1; with f(m) = crate::rayleigh::rayleigh_total_temperature_ratio(gamma, m),
//!          Regime::Subsonic:   ratio == 0 gives 0; else solve_monotone(f, 0, 1, Grow::No, ratio)
//!          Regime::Supersonic: solve_monotone(f, 1, 2, Grow::Up, ratio)
//! p0/p0*:  ratio == 1 gives 1; with f(m) = crate::rayleigh::rayleigh_total_pressure_ratio(gamma, m),
//!          Regime::Subsonic:   solve_monotone(f, 0, 1, Grow::No, ratio)
//!          Regime::Supersonic: solve_monotone(f, 1, 2, Grow::Up, ratio)
//! p/p*:    M = sqrt(((g + 1) / ratio - 1) / g)
//! ```
//!
//! `solve_monotone` is `crate::solve::solve_monotone`; it gives `Error::NoValue` when the
//! ratio is outside the values of the bracket. Each result goes through
//! `crate::error::value`.

//! The upstream Mach number of a normal shock from a ratio across it or from the
//! downstream Mach number.
//!
//! Status: planned. Row `NORMAL-SHOCK-INVERSE` writes this module and its test file
//! `tests/normal_shock_inverse.rs`, and sets `status: implemented` in
//! `spec/normal_shock_inverse.yaml`. Nothing else is in this file yet. The row needs the
//! functions of `src/normal_shock.rs` (row `NORMAL-SHOCK-RELATIONS`).
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn normal_shock_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! pub fn normal_shock_mach_from_density_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! pub fn normal_shock_mach_from_temperature_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! pub fn normal_shock_mach_from_downstream_mach<T: Float>(gamma: T, mach2: T) -> Result<T, Error>
//! pub fn normal_shock_mach_from_total_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names.
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `ratio` (or `mach2`) finite and at
//! least 0 (`crate::error::check_non_negative`). A value that no upstream Mach number at
//! or above 1 gives is `Error::NoValue`: a pressure or temperature ratio below 1; a density
//! ratio below 1 or at or above `(g + 1) / (g - 1)`; `mach2` above 1 or with
//! `mach2^2 <= (g - 1) / (2 g)`; a total pressure ratio of 0 or above 1.
//!
//! Method (design points C6 and C9 of `PLAN.md`), `g = gamma`:
//!
//! ```text
//! from p2/p1:     M = sqrt(1 + (g + 1) / (2 * g) * (ratio - 1))
//! from rho2/rho1: M = sqrt(2 * ratio / ((g + 1) - (g - 1) * ratio))
//! from T2/T1:     M = sqrt(x), x the positive root of
//!                 2 g (g - 1) x^2 + b x - 2 (g - 1) = 0 with
//!                 nb = -b = 2 * (g - 1)^2 + (ratio - 1) * (g + 1)^2  (no cancellation),
//!                 x = (nb + sqrt(nb * nb + 16 * g * (g - 1)^2)) / (4 * g * (g - 1))
//! from M2:        M = sqrt((2 + (g - 1) * mach2^2) / (2 * g * mach2^2 - (g - 1)))
//! from p02/p01:   ratio == 1 gives 1; else
//!                 crate::solve::solve_monotone(f, 1, 2, Grow::Up, ratio),
//!                 f(m) = crate::normal_shock::normal_shock_total_pressure_ratio(gamma, m)
//! ```
//!
//! Each result goes through `crate::error::value`.

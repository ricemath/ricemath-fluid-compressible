//! The Mach number of Fanno flow from the friction parameter or from a ratio to the sonic
//! state.
//!
//! Status: planned. Row `FANNO-FLOW-INVERSE` writes this module and its test file
//! `tests/fanno_inverse.rs`, and sets `status: implemented` in `spec/fanno_inverse.yaml`.
//! Nothing else is in this file yet. The row needs the functions of `src/fanno.rs` (row
//! `FANNO-FLOW-RATIOS`).
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn fanno_mach_from_friction_parameter<T: Float>(gamma: T, value: T, regime: Regime) -> Result<T, Error>
//! pub fn fanno_mach_from_total_pressure_ratio<T: Float>(gamma: T, ratio: T, regime: Regime) -> Result<T, Error>
//! pub fn fanno_mach_from_temperature_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! pub fn fanno_mach_from_pressure_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (column `branch`: `subsonic` or `supersonic` where the function has a
//! regime).
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `value` or `ratio` finite and at
//! least 0 (`crate::error::check_non_negative`). `Error::NoValue` where no Mach number of
//! the branch gives the value: a supersonic friction parameter at or above
//! `lim = (g + 1) / (2 g) * ln((g + 1) / (g - 1)) - 1 / g`; a total pressure ratio below 1;
//! a temperature ratio of 0 or above `(g + 1) / 2`; a pressure ratio of 0.
//!
//! Method (design points C6 and C9 of `PLAN.md`), `g = gamma`, `c = (g + 1) * 1/2`:
//!
//! ```text
//! friction:  value == 0 gives 1; with f(m) = crate::fanno::fanno_friction_parameter(gamma, m),
//!            Regime::Subsonic:   crate::solve::solve_monotone(f, 0.5, 1, Grow::Down, value)
//!            Regime::Supersonic: value >= lim: NoValue; else solve_monotone(f, 1, 2, Grow::Up, value)
//! p0/p0*:    ratio == 1 gives 1; with f(m) = crate::isentropic::isentropic_area_ratio(gamma, m),
//!            Subsonic: solve_monotone(f, 0.5, 1, Grow::Down, ratio); Supersonic: (f, 1, 2, Grow::Up)
//! T/T*:      M = sqrt((c / ratio - 1) * 2 / (g - 1))
//! p/p*:      M = sqrt(2 * c / (ratio * ratio * (1 + sqrt(1 + 2 * (g - 1) * c / (ratio * ratio)))))
//! ```
//!
//! Each result goes through `crate::error::value`.

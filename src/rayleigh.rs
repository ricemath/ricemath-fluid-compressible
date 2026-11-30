//! Rayleigh flow (flow with heat addition and no friction in a duct of constant area): the
//! ratios to the sonic state.
//!
//! Status: planned. Row `RAYLEIGH-FLOW-RATIOS` writes this module and its test file
//! `tests/rayleigh.rs`, and sets `status: implemented` in `spec/rayleigh.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). A star is the sonic state of the same flow:
//!
//! ```text
//! pub fn rayleigh_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>           // p/p*
//! pub fn rayleigh_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>        // T/T*
//! pub fn rayleigh_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>            // rho/rho*
//! pub fn rayleigh_velocity_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>           // V/V*
//! pub fn rayleigh_total_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>  // T0/T0*
//! pub fn rayleigh_total_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>     // p0/p0*
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names.
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `mach`: finite and greater than 0
//! for `rho/rho*` (`crate::error::check_positive`: infinite at Mach 0), finite and at least 0
//! for the others (`crate::error::check_non_negative`).
//!
//! Method (design point C7 of `PLAN.md`; keep the operation order: the tolerance factors of
//! the fixture rows were measured for it, `tools/oracle/mirror.py`). With `g = gamma`,
//! `h = (g - 1) * 1/2`, `q = crate::isentropic::half_gamma_minus_one_mach_squared(g, M)`,
//! `w = (M - 1) * (M + 1)`, `r = 1 / (M * M)`:
//!
//! ```text
//! p/p*     = (g + 1) / (1 + g * M * M)
//! T/T*     = t * t,  t = (g + 1) / (1 / M + g * M)          (0 at Mach 0)
//! rho/rho* = (r + g) / (g + 1)
//! V/V*     = (g + 1) / (r + g)                               (0 at Mach 0)
//! T0/T0*   = 2 * (g + 1) * M * M * (1 + q) / (d * d), d = 1 + g * M * M    for M <= 1
//!          = 2 * (g + 1) * (r + h) / ((r + g) * (r + g))                    for M > 1
//! p0/p0*   = exp(x + ln(p)),  x = g / (g - 1) * ln_1p((g - 1) * w / (g + 1)),  p = p/p*
//! ```
//!
//! `exp(x + ln(p))` keeps a finite value where `exp(x)` alone overflows. Each result goes
//! through `crate::error::value`.

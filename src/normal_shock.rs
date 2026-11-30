//! The normal shock: the downstream Mach number and the ratios across the shock.
//!
//! Status: planned. Row `NORMAL-SHOCK-RELATIONS` writes this module and its test file
//! `tests/normal_shock.rs`, and sets `status: implemented` in `spec/normal_shock.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). Index 1 is upstream, index 2 downstream:
//!
//! ```text
//! pub fn normal_shock_mach<T: Float>(gamma: T, mach: T) -> Result<T, Error>                  // M2
//! pub fn normal_shock_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>        // p2/p1
//! pub fn normal_shock_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>         // rho2/rho1
//! pub fn normal_shock_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>     // T2/T1
//! pub fn normal_shock_total_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>  // p02/p01
//! pub fn normal_shock_pitot_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>           // p02/p1
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names.
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `mach` finite and at least 1
//! (`crate::error::check_at_least_one("mach", mach)`). At Mach 1 there is no shock: every
//! ratio is 1 and `M2 = 1`.
//!
//! Method (design point C7 of `PLAN.md`; keep the operation order: the tolerance factors of
//! the fixture rows were measured for it, `tools/oracle/mirror.py`). With `g = gamma`,
//! `w = (M - 1) * (M + 1)`, `r = 1 / (M * M)`:
//!
//! ```text
//! M2        = sqrt((2 * r + (g - 1)) / (2 * g - (g - 1) * r))
//! p2/p1     = 1 + 2 * g / (g + 1) * w
//! rho2/rho1 = (g + 1) / ((g - 1) + 2 * r)
//! T2/T1     = (a * b) * M,  a = 2 * g * M - (g - 1) / M,  b = ((g - 1) + 2 * r) / ((g + 1) * (g + 1))
//! p02/p01   = exp(g / (g - 1) * ln_1p(av) - ln_1p(bv) / (g - 1)),
//!             av = 2 * w / (2 + (g - 1) * M * M) when M < 1e6, else 2 * (1 - r) / (2 * r + (g - 1)),
//!             bv = 2 * g * w / (g + 1)
//! p02/p1    = exp(g / (g - 1) * ln_1p((g - 1) * qq)) * f,
//!             qq = ((g - 1) + 2 * r) / (4 * g - 2 * (g - 1) * r),  f = (2 * g * M * M - (g - 1)) / (g + 1)
//! ```
//!
//! The forms with `r = 1 / M^2` keep a finite value at a large Mach number where `M * M`
//! overflows (for `f32` at Mach 1e20). Each result goes through `crate::error::value`.

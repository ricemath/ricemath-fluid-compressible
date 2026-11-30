//! Fanno flow (adiabatic flow with friction in a duct of constant area): the ratios to the
//! sonic state and the friction parameter `4 f L* / D`.
//!
//! Status: planned. Row `FANNO-FLOW-RATIOS` writes this module and its test file
//! `tests/fanno.rs`, and sets `status: implemented` in `spec/fanno.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). A star is the sonic state of the same flow:
//!
//! ```text
//! pub fn fanno_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>     // T/T*
//! pub fn fanno_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>        // p/p*
//! pub fn fanno_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>         // rho/rho*
//! pub fn fanno_velocity_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>        // V/V*
//! pub fn fanno_total_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>  // p0/p0*
//! pub fn fanno_friction_parameter<T: Float>(gamma: T, mach: T) -> Result<T, Error>    // 4 f L* / D
//! ```
//!
//! `f` is the Fanning friction factor (the Darcy factor is `4 f`), `L*` the duct length to
//! the sonic point, `D` the hydraulic diameter.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names.
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `mach`: finite and at least 0 for
//! `T/T*` and `V/V*` (`crate::error::check_non_negative`), finite and greater than 0 for the
//! others (`crate::error::check_positive`: they are infinite at Mach 0).
//!
//! Method (design point C7 of `PLAN.md`; keep the operation order: the tolerance factors of
//! the fixture rows were measured for it, `tools/oracle/mirror.py`). With `g = gamma`,
//! `c = (g + 1) * 1/2`, `h = (g - 1) * 1/2`,
//! `q = crate::isentropic::half_gamma_minus_one_mach_squared(g, M)`, `w = (M - 1) * (M + 1)`,
//! `r = 1 / (M * M)`:
//!
//! ```text
//! T/T*     = c / (1 + q)
//! p/p*     = sqrt(c / (1 + q)) / M
//! rho/rho* = sqrt((r + h) / c)
//! V/V*     = sqrt(c / (r + h))                     (0 at Mach 0: r is infinite)
//! p0/p0*   = crate::isentropic::isentropic_area_ratio(g, M)
//! 4fL*/D:  u = w / (1 + q) and wr = w / (M * M) for M <= 1e4, else u = (1 - r) / (r + h), wr = 1 - r
//!          |u| <= 1/4:  (g + 1) / (2 * g) * L(u) + u * wr / g,
//!                       L(u) = ln(1 + u) - u by its series -u^2/2 + u^3/3 - ... until
//!                       |term| <= EPSILON * |sum| (at most 80 terms)
//!          |u| >  1/4:  ((g + 1) * (ln(c) - ln(r + h)) - u * ((g - 1) + 2 * r)) / (2 * g)
//! ```
//!
//! `u = (M^2 - 1) / (1 + q)` and `ln(1 + u) = ln(c) - ln(r + h)`. The textbook form
//! `(1 - M^2) / (g M^2) + (g + 1) / (2 g) ln(...)` cancels near Mach 1 and fails the fixture
//! rows of `M = 1 +- 2^-20`. Each result goes through `crate::error::value`.

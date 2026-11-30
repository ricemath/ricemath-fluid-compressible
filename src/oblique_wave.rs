//! The wave angle of an attached oblique shock from the deflection, on the weak or the strong
//! branch.
//!
//! Status: planned. Row `OBLIQUE-SHOCK-WAVE-ANGLE` writes this module and its test file
//! `tests/oblique_wave.rs`, and sets `status: implemented` in
//! `spec/oblique_wave_angle.yaml`. Nothing else is in this file yet. The row needs the
//! functions of `src/oblique.rs` (row `OBLIQUE-SHOCK-ANGLES`).
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn oblique_shock_wave_angle<T: Float>(gamma: T, mach: T, theta: T, branch: ShockBranch) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `oblique_shock_wave_angle` (`a1` the Mach number, `a2` the deflection, column `branch`
//! `weak` or `strong`).
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), `mach` finite and at least 1
//! (`crate::error::check_at_least_one`), `theta` finite and at least 0
//! (`crate::error::check_non_negative("theta", theta)`).
//!
//! Method (design points C6 and C8 of `PLAN.md`), with `f(b) = Ok(crate::oblique::deflection_of(gamma, mach, b))`:
//!
//! ```text
//! theta == 0: Weak -> the Mach angle mu (atan2(1, sqrt((M - 1) * (M + 1))) for M <= 2,
//!                     asin(1 / M) above), Strong -> T::FRAC_PI_2
//! else:       bm = crate::oblique::oblique_shock_max_deflection_wave_angle(gamma, mach)?
//!             tm = deflection_of(gamma, mach, bm)
//!             theta > tm: Error::NoValue (the shock is detached)
//!             Weak:   crate::solve::solve_monotone(f, mu, bm, Grow::No, theta)
//!             Strong: crate::solve::solve_monotone(f, bm, T::FRAC_PI_2, Grow::No, theta)
//! ```
//!
//! The deflection `tm` of the bracket end is the value that the solver compares, so a
//! deflection at the maximum is inside both brackets. Near the maximum deflection the two
//! branches meet and the wave angle is ill-conditioned: the fixture scale of each row holds
//! the condition (`PLAN.md` design point C9). The result goes through
//! `crate::error::value`.

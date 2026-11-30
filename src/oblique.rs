//! The oblique shock: the deflection from the wave angle (the theta-beta-M relation), the
//! downstream Mach number, the maximum deflection and the sonic point.
//!
//! Status: planned. Row `OBLIQUE-SHOCK-ANGLES` writes this module and its test file
//! `tests/oblique.rs`, and sets `status: implemented` in `spec/oblique_shock.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). Angles are in radians:
//!
//! ```text
//! pub fn oblique_shock_deflection<T: Float>(gamma: T, mach: T, beta: T) -> Result<T, Error>
//! pub fn oblique_shock_downstream_mach<T: Float>(gamma: T, mach: T, beta: T) -> Result<T, Error>
//! pub fn oblique_shock_max_deflection<T: Float>(gamma: T, mach: T) -> Result<T, Error>
//! pub fn oblique_shock_max_deflection_wave_angle<T: Float>(gamma: T, mach: T) -> Result<T, Error>
//! pub fn oblique_shock_sonic_wave_angle<T: Float>(gamma: T, mach: T) -> Result<T, Error>
//! pub fn oblique_shock_sonic_deflection<T: Float>(gamma: T, mach: T) -> Result<T, Error>
//! pub(crate) fn deflection_of<T: Float>(gamma: T, mach: T, beta: T) -> T
//! ```
//!
//! `deflection_of` is the formula of the deflection with no input check and no `NoValue`
//! rule (negative below the Mach angle). The row `OBLIQUE-SHOCK-WAVE-ANGLE` calls it.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (`a1` is the Mach number, `a2` the wave angle).
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), `mach` finite and at least 1
//! (`crate::error::check_at_least_one`), `beta` by `crate::error::check_wave_angle`
//! (finite, greater than 0, at most `T::FRAC_PI_2`). A wave angle with `M sin(beta) < 1`
//! (below the Mach angle: no shock) is `Error::NoValue` for the deflection and the
//! downstream Mach number.
//!
//! Method (design point C8 of `PLAN.md`; keep the operation order: the tolerance factors of
//! the fixture rows were measured for it, `tools/oracle/mirror.py`). With `g = gamma`,
//! `s = sin(beta)`, `c = cos(beta)`:
//!
//! ```text
//! deflection_of = atan2(2 * c * ((M * s - 1) * (M * s + 1)),
//!                       s * (M * M * (g + (c - s) * (c + s)) + 2))
//! downstream:  mn = M * s, rn = 1 / (mn * mn),
//!              delta = atan2(s * ((g - 1) + 2 * rn), c * (g + 1))      // beta - theta, no cancellation
//!              M2 = sqrt((2 * rn + (g - 1)) / (2 * g - (g - 1) * rn)) / sin(delta)
//! ```
//!
//! The maximum deflection and the sonic point, with `x = M * M`, `w = (M - 1) * (M + 1)`:
//!
//! ```text
//! maximum: root = sqrt((g + 1) * (((g + 1) * x + 8 * (g - 1)) * x + 16)),  a = (3 * g - 1) * x + 4
//! sonic:   root = sqrt((g + 1) * (((g + 1) * x - 2 * (3 - g)) * x + g + 9)), a = (3 * g - 1) * x + (3 - g)
//! frac = 2 * ((g - 1) * x + 2) / (a + root)
//! om   = w * frac / x                    // cos^2(beta), with no cancellation near Mach 1
//! s2   = 1 - om                          // sin^2(beta)
//! beta = atan2(sqrt(s2), sqrt(om))
//! ms1  = w * (1 - frac)                  // M^2 sin^2(beta) - 1
//! theta = atan2(2 * sqrt(om) * ms1, sqrt(s2) * (x * ((g - 1) + 2 * om) + 2))
//! ```
//!
//! At Mach 1 these give `beta = pi / 2` and `theta = 0` exactly. The form
//! `asin(sqrt(sin^2(beta)))` of the textbook loses half of the digits near Mach 1 and fails
//! the fixture rows of `M = 1 + 2^-20`. Each result goes through `crate::error::value`.

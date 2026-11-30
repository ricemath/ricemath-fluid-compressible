//! Prandtl-Meyer flow: the Prandtl-Meyer function, its inverse, the expansion fan and the
//! Mach angle.
//!
//! Status: planned. Row `PRANDTL-MEYER-AND-EXPANSION` writes this module and its test file
//! `tests/prandtl_meyer.rs`, and sets `status: implemented` in `spec/prandtl_meyer.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). Angles are in radians:
//!
//! ```text
//! pub fn prandtl_meyer_angle<T: Float>(gamma: T, mach: T) -> Result<T, Error>        // nu(M)
//! pub fn prandtl_meyer_max_angle<T: Float>(gamma: T) -> Result<T, Error>             // nu at M -> infinity
//! pub fn prandtl_meyer_mach<T: Float>(gamma: T, nu: T) -> Result<T, Error>           // M from nu
//! pub fn expansion_fan_mach<T: Float>(gamma: T, mach: T, turn: T) -> Result<T, Error> // M after a turn
//! pub fn mach_angle<T: Float>(mach: T) -> Result<T, Error>                           // asin(1 / M)
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (`mach_angle` has no `gamma`: the column is `-`; `prandtl_meyer_max_angle`
//! has only `gamma`).
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), `mach` finite and at least 1
//! (`crate::error::check_at_least_one`), `nu` and `turn` finite and at least 0
//! (`crate::error::check_non_negative`). `prandtl_meyer_mach` gives `Error::NoValue` for
//! `nu >= prandtl_meyer_max_angle(gamma)`; `expansion_fan_mach` the same for
//! `prandtl_meyer_angle(gamma, mach) + turn`.
//!
//! Method (design points C6 and C7 of `PLAN.md`; keep the operation order: the tolerance
//! factors of the fixture rows were measured for it, `tools/oracle/mirror.py`). With
//! `k = (gamma + 1) / (gamma - 1)` and `x = sqrt((M - 1) * (M + 1))`:
//!
//! ```text
//! nu(M), x <= 1/2: the series  sum over n >= 0 of (-1)^n (1 - k^-(n+1)) x^(2n+3) / (2n+3),
//!                  k^-(n+1) by repeated multiplication with 1 / k, x^(2n+3) by repeated
//!                  multiplication with x * x, until |term| <= EPSILON * |sum| (at most 80 terms)
//! nu(M), x > 1/2:  sqrt(k) * atan(x / sqrt(k)) - atan(x)
//! nu_max           = T::FRAC_PI_2 * (sqrt(k) - 1)
//! M from nu:       nu == 0 gives 1; else crate::solve::solve_monotone(nu(.), 1, 2, Grow::Up, nu)
//! expansion:       prandtl_meyer_mach(gamma, nu(M) + turn)
//! mach_angle:      atan2(1, sqrt((M - 1) * (M + 1))) for M <= 2, asin(1 / M) above
//! ```
//!
//! The series is the integral of `t^2 (1 - 1/k) / ((1 + t^2 / k) (1 + t^2))` from 0 to `x`
//! expanded in `t^2`. Near Mach 1 the two `atan` terms cancel: the direct form fails the
//! fixture rows of `M = 1 + 2^-20`. Each result goes through `crate::error::value`.

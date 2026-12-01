//! One-dimensional compressible flow of a perfect gas, for `f32` and `f64`.
//!
//! Isentropic flow, the normal shock, the oblique shock, Prandtl-Meyer expansion, Fanno flow
//! (friction) and Rayleigh flow (heat addition), with the inverse functions that give the
//! Mach number of a ratio. The gas is a perfect gas with a constant ratio of specific heats
//! `gamma` (finite, greater than 1). Every function takes `gamma` first and returns a value
//! or an [`Error`]. The functions are generic over the sealed trait [`Float`].
//!
//! All ratios have no unit. Angles are in radians. Where an inverse function has two
//! answers (one subsonic and one supersonic, or a weak and a strong oblique shock), the
//! caller chooses the branch with [`Regime`] or [`ShockBranch`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`isentropic`] is written. Each other function module holds the
//! description of the functions that a row writes; functions are called by their module
//! path, for example `ricemath_fluid_compressible::isentropic::isentropic_area_ratio`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_fluid_compressible::{isentropic_area_ratio, isentropic_pressure_ratio};
//! // Air (gamma = 1.4) at Mach 2.
//! let p0_p = isentropic_pressure_ratio(1.4_f64, 2.0).unwrap();
//! assert!((p0_p - 7.824_449_066_867_263).abs() < 1e-13);
//! let a_astar = isentropic_area_ratio(1.4_f64, 2.0).unwrap();
//! assert!((a_astar - 1.6875).abs() < 1e-14);
//! ```
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod regime;
mod solve;

pub mod fanno;
pub mod fanno_inverse;
pub mod isentropic;
pub mod isentropic_inverse;
pub mod normal_shock;
pub mod normal_shock_inverse;
pub mod oblique;
pub mod oblique_wave;
pub mod prandtl_meyer;
pub mod rayleigh;
pub mod rayleigh_inverse;

pub use error::Error;
pub use float::Float;
pub use regime::{Regime, ShockBranch};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use isentropic::{
    isentropic_area_ratio, isentropic_density_ratio, isentropic_pressure_ratio,
    isentropic_temperature_ratio,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    #[expect(
        clippy::assert_is_empty,
        reason = "lint standard v1 baseline: refactory clears it"
    )]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}

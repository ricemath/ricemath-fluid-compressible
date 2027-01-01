//! One-dimensional compressible flow of a perfect gas, for `f32` and `f64`.
//!
//! Isentropic flow, the normal shock, the oblique shock, Prandtl-Meyer expansion, Fanno flow
//! (friction) and Rayleigh flow (heat addition), with the inverse functions that give the
//! Mach number of a ratio. The gas is a perfect gas with a constant ratio of specific heats
//! `gamma` (finite, greater than 1). Every function takes `gamma` first and returns a value
//! or an [`Error`]. The functions are generic over the sealed trait [`Float`].
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! All ratios have no unit. Angles are in radians. Where an inverse function has two
//! answers (one subsonic and one supersonic, or a weak and a strong oblique shock), the
//! caller chooses the branch with [`Regime`] or [`ShockBranch`].
//!
//! Every public function is re-exported at the crate root. The same function is also in
//! its module: [`fanno`], [`fanno_inverse`], [`isentropic`], [`isentropic_inverse`],
//! [`normal_shock`], [`normal_shock_inverse`], [`oblique`], [`oblique_wave`],
//! [`prandtl_meyer`], [`rayleigh`] and [`rayleigh_inverse`].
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
//!
//! ```
//! use ricemath_fluid_compressible::{
//!     expansion_fan_mach, fanno_friction_parameter, fanno_mach_from_friction_parameter,
//!     isentropic_mach_from_area_ratio, mach_angle, normal_shock_mach,
//!     normal_shock_mach_from_total_pressure_ratio, oblique_shock_deflection,
//!     oblique_shock_wave_angle, prandtl_meyer_angle, rayleigh_mach_from_pressure_ratio,
//!     rayleigh_total_temperature_ratio, Regime, ShockBranch,
//! };
//! let gamma = 1.4_f64;
//! assert_eq!(
//!     isentropic_mach_from_area_ratio(gamma, 1.0, Regime::Supersonic),
//!     Ok(1.0)
//! );
//! assert!(normal_shock_mach(gamma, 2.0).is_ok());
//! assert_eq!(
//!     normal_shock_mach_from_total_pressure_ratio(gamma, 1.0),
//!     Ok(1.0)
//! );
//! assert!(oblique_shock_deflection(gamma, 2.0, core::f64::consts::FRAC_PI_2).is_ok());
//! assert_eq!(
//!     oblique_shock_wave_angle(gamma, 2.0, 0.0, ShockBranch::Strong),
//!     Ok(core::f64::consts::FRAC_PI_2)
//! );
//! assert_eq!(prandtl_meyer_angle(gamma, 1.0), Ok(0.0));
//! assert_eq!(expansion_fan_mach(gamma, 1.0, 0.0), Ok(1.0));
//! assert_eq!(mach_angle(1.0), Ok(core::f64::consts::FRAC_PI_2));
//! assert!(fanno_friction_parameter(gamma, 2.0).is_ok());
//! assert_eq!(
//!     fanno_mach_from_friction_parameter(gamma, 0.0, Regime::Subsonic),
//!     Ok(1.0)
//! );
//! assert!(rayleigh_total_temperature_ratio(gamma, 2.0).is_ok());
//! assert_eq!(rayleigh_mach_from_pressure_ratio(gamma, 2.4), Ok(0.0));
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod number;
mod regime;
mod solve;

#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
#[path = "simd/x86_64.rs"]
mod x86_64;

#[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
#[path = "simd/aarch64.rs"]
mod aarch64;

pub mod batch;
pub mod compression;
pub mod conical;
pub mod fanno;
pub mod fanno_inverse;
pub mod isentropic;
pub mod isentropic_inverse;
pub mod normal_shock;
pub mod normal_shock_inverse;
pub mod nozzle;
mod numeric_slope;
pub mod oblique;
pub mod oblique_wave;
pub mod pipe_flow;
pub mod pipeline;
pub mod prandtl_meyer;
pub mod rayleigh;
pub mod rayleigh_inverse;
pub mod reflection;
pub mod shock_polar;
pub mod uncertain;
pub mod uncertain_conical;
mod uncertain_flow;
mod uncertain_ops;
mod uncertain_part4;
#[path = "generated/uncertain_rest.rs"]
pub mod uncertain_rest;
mod uncertain_rest_pipeline;
mod uncertain_shock;
mod uncertain_wave;
pub mod vibrational;

pub use batch::{
    BatchError, batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch,
};
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use regime::{Regime, ShockBranch};

// Root-level re-exports of every public function, one `pub use` per module (design point C11).
pub use fanno::{
    fanno_density_ratio, fanno_density_ratio_propagate, fanno_density_ratio_ratio,
    fanno_density_ratio_u, fanno_friction_parameter, fanno_friction_parameter_propagate,
    fanno_friction_parameter_ratio, fanno_friction_parameter_u, fanno_pressure_ratio,
    fanno_pressure_ratio_propagate, fanno_pressure_ratio_ratio, fanno_pressure_ratio_u,
    fanno_temperature_ratio, fanno_temperature_ratio_propagate, fanno_temperature_ratio_ratio,
    fanno_temperature_ratio_u, fanno_total_pressure_ratio, fanno_total_pressure_ratio_propagate,
    fanno_total_pressure_ratio_ratio, fanno_total_pressure_ratio_u, fanno_velocity_ratio,
    fanno_velocity_ratio_propagate, fanno_velocity_ratio_ratio, fanno_velocity_ratio_u,
};
pub use fanno_inverse::{
    fanno_mach_from_friction_parameter, fanno_mach_from_friction_parameter_propagate,
    fanno_mach_from_friction_parameter_ratio, fanno_mach_from_friction_parameter_u,
    fanno_mach_from_pressure_ratio, fanno_mach_from_pressure_ratio_propagate,
    fanno_mach_from_pressure_ratio_ratio, fanno_mach_from_pressure_ratio_u,
    fanno_mach_from_temperature_ratio, fanno_mach_from_temperature_ratio_propagate,
    fanno_mach_from_temperature_ratio_ratio, fanno_mach_from_temperature_ratio_u,
    fanno_mach_from_total_pressure_ratio, fanno_mach_from_total_pressure_ratio_propagate,
    fanno_mach_from_total_pressure_ratio_ratio, fanno_mach_from_total_pressure_ratio_u,
};
pub use isentropic::{
    isentropic_area_ratio, isentropic_area_ratio_propagate, isentropic_area_ratio_ratio,
    isentropic_area_ratio_u, isentropic_density_ratio, isentropic_density_ratio_propagate,
    isentropic_density_ratio_ratio, isentropic_density_ratio_u, isentropic_pressure_ratio,
    isentropic_pressure_ratio_propagate, isentropic_pressure_ratio_ratio,
    isentropic_pressure_ratio_u, isentropic_temperature_ratio,
    isentropic_temperature_ratio_propagate, isentropic_temperature_ratio_ratio,
    isentropic_temperature_ratio_u,
};
pub use isentropic_inverse::{
    isentropic_mach_from_area_ratio, isentropic_mach_from_density_ratio,
    isentropic_mach_from_density_ratio_ratio, isentropic_mach_from_pressure_ratio,
    isentropic_mach_from_pressure_ratio_propagate, isentropic_mach_from_pressure_ratio_ratio,
    isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_temperature_ratio,
    isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_temperature_ratio_ratio,
    isentropic_mach_from_temperature_ratio_u,
};
pub use normal_shock::{
    normal_shock_density_ratio, normal_shock_density_ratio_ratio, normal_shock_mach,
    normal_shock_mach_ratio, normal_shock_pitot_ratio, normal_shock_pitot_ratio_ratio,
    normal_shock_pressure_ratio, normal_shock_pressure_ratio_ratio, normal_shock_temperature_ratio,
    normal_shock_temperature_ratio_ratio, normal_shock_total_pressure_ratio,
    normal_shock_total_pressure_ratio_ratio,
};
pub use normal_shock_inverse::{
    normal_shock_mach_from_density_ratio, normal_shock_mach_from_density_ratio_ratio,
    normal_shock_mach_from_downstream_mach, normal_shock_mach_from_downstream_mach_ratio,
    normal_shock_mach_from_pressure_ratio, normal_shock_mach_from_pressure_ratio_ratio,
    normal_shock_mach_from_temperature_ratio, normal_shock_mach_from_temperature_ratio_ratio,
    normal_shock_mach_from_total_pressure_ratio, normal_shock_mach_from_total_pressure_ratio_ratio,
};
pub use oblique::{
    oblique_shock_deflection, oblique_shock_deflection_ratio, oblique_shock_downstream_mach,
    oblique_shock_downstream_mach_ratio, oblique_shock_max_deflection,
    oblique_shock_max_deflection_ratio, oblique_shock_max_deflection_wave_angle,
    oblique_shock_max_deflection_wave_angle_ratio, oblique_shock_sonic_deflection,
    oblique_shock_sonic_deflection_ratio, oblique_shock_sonic_wave_angle,
    oblique_shock_sonic_wave_angle_ratio,
};
pub use oblique_wave::oblique_shock_wave_angle;
pub use prandtl_meyer::{
    expansion_fan_mach, expansion_fan_mach_ratio, mach_angle, mach_angle_ratio,
    prandtl_meyer_angle, prandtl_meyer_angle_ratio, prandtl_meyer_mach, prandtl_meyer_mach_ratio,
    prandtl_meyer_max_angle, prandtl_meyer_max_angle_ratio,
};
pub use rayleigh::{
    rayleigh_density_ratio, rayleigh_density_ratio_ratio, rayleigh_pressure_ratio,
    rayleigh_pressure_ratio_ratio, rayleigh_temperature_ratio, rayleigh_temperature_ratio_ratio,
    rayleigh_total_pressure_ratio, rayleigh_total_pressure_ratio_ratio,
    rayleigh_total_temperature_ratio, rayleigh_total_temperature_ratio_ratio,
    rayleigh_velocity_ratio, rayleigh_velocity_ratio_ratio,
};
pub use rayleigh_inverse::{
    rayleigh_mach_from_pressure_ratio, rayleigh_mach_from_pressure_ratio_ratio,
    rayleigh_mach_from_total_pressure_ratio, rayleigh_mach_from_total_pressure_ratio_ratio,
    rayleigh_mach_from_total_temperature_ratio, rayleigh_mach_from_total_temperature_ratio_ratio,
};
pub use uncertain_conical::{
    conical_shock_flow_taylor_maccoll_propagate, conical_shock_flow_taylor_maccoll_u,
    conical_shock_max_cone_angle_taylor_maccoll_propagate,
    conical_shock_max_cone_angle_taylor_maccoll_u,
    conical_shock_wave_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u,
};
pub use uncertain_flow::{
    expansion_fan_mach_propagate, expansion_fan_mach_u, mach_angle_propagate, mach_angle_u,
    prandtl_meyer_angle_propagate, prandtl_meyer_angle_u, prandtl_meyer_mach_propagate,
    prandtl_meyer_mach_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_max_angle_u,
    rayleigh_density_ratio_propagate, rayleigh_density_ratio_u, rayleigh_pressure_ratio_propagate,
    rayleigh_pressure_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_temperature_ratio_u,
    rayleigh_velocity_ratio_propagate, rayleigh_velocity_ratio_u,
};
pub use uncertain_part4::{
    RegularReflectionPropagated, RegularReflectionUncertain, ShockPolarPressurePropagated,
    ShockPolarPressureUncertain, ShockPolarVelocityPropagated, ShockPolarVelocityUncertain,
    VibrationalShockPropagated, VibrationalShockUncertain,
    end_wall_reflected_shock_pressure_ratio_propagate, end_wall_reflected_shock_pressure_ratio_u,
    oblique_shock_regular_reflection_propagate, oblique_shock_regular_reflection_u,
    rayleigh_mach_from_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u,
    rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u,
    rayleigh_mach_from_total_temperature_ratio_propagate,
    rayleigh_mach_from_total_temperature_ratio_u, rayleigh_total_pressure_ratio_propagate,
    rayleigh_total_pressure_ratio_u, rayleigh_total_temperature_ratio_propagate,
    rayleigh_total_temperature_ratio_u, shock_polar_pressure_propagate, shock_polar_pressure_u,
    shock_polar_velocity_propagate, shock_polar_velocity_u, vibrational_gamma_propagate,
    vibrational_gamma_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_mach_u,
    vibrational_isentropic_pressure_ratio_propagate, vibrational_isentropic_pressure_ratio_u,
    vibrational_normal_shock_propagate, vibrational_normal_shock_u,
};
pub use uncertain_shock::{
    isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u,
    isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u,
    normal_shock_density_ratio_propagate, normal_shock_density_ratio_u,
    normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u,
    normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u,
    normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u,
    normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u,
    normal_shock_mach_from_total_pressure_ratio_propagate,
    normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate,
    normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u,
    normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u,
    normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u,
    normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u,
    oblique_shock_deflection_propagate, oblique_shock_deflection_u,
    oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u,
    oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u,
};
pub use uncertain_wave::{
    oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_max_deflection_wave_angle_u,
    oblique_shock_sonic_deflection_propagate, oblique_shock_sonic_deflection_u,
    oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_wave_angle_u,
    oblique_shock_wave_angle_propagate, oblique_shock_wave_angle_u,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}

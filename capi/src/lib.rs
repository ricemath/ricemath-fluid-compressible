//! C ABI for compressible flow, with stateless error codes.
use core::{ffi::c_char, panic::AssertUnwindSafe};
use ricemath_fluid_compressible::{self as math, Error, Regime, ShockBranch};
use std::panic::catch_unwind;
pub mod nozzle_pipeline;
#[rustfmt::skip]
pub mod number_forms;
pub mod pipe_flow;
pub mod ratio;
pub mod uncertain;
pub mod uncertain_calls;
pub mod x28;
/// Success.
pub const RM_COMP_OK: i32 = 0;
/// An input is outside its domain.
pub const RM_COMP_INVALID_INPUT: i32 = 1;
/// No finite value exists for the inputs.
pub const RM_COMP_NO_VALUE: i32 = 2;
/// The solver did not converge.
pub const RM_COMP_NO_CONVERGENCE: i32 = 3;
/// The output pointer is null.
pub const RM_COMP_NULL_POINTER: i32 = 4;
/// The core call panicked.
pub const RM_COMP_PANIC: i32 = 5;
/// An unrecognized core error variant.
pub const RM_COMP_UNKNOWN_ERROR: i32 = 6;
/// Subsonic regime.
pub const RM_COMP_SUBSONIC: i32 = 0;
/// Supersonic regime.
pub const RM_COMP_SUPERSONIC: i32 = 1;
/// Weak shock branch.
pub const RM_COMP_WEAK: i32 = 0;
/// Strong shock branch.
pub const RM_COMP_STRONG: i32 = 1;
/// The value of `set` bit: `expected` is valid.
pub const RM_COMP_DETAIL_EXPECTED: u32 = 1;
/// The value of `set` bit: `found` is valid.
pub const RM_COMP_DETAIL_FOUND: u32 = 2;
/// The value of `set` bit: `index` is valid.
pub const RM_COMP_DETAIL_INDEX: u32 = 4;
/// The value of `set` bit: `expected_value` is valid.
pub const RM_COMP_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The value of `set` bit: `found_value` is valid.
pub const RM_COMP_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error details; the library keeps no copy.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCompErrorDetail {
    /// The status code that the function returned.
    pub code: i32,
    /// Bits `RM_COMP_DETAIL_*`: which numbers are valid.
    pub set: u32,
    /// An expected count, valid if its bit is set.
    pub expected: u64,
    /// A found count, valid if its bit is set.
    pub found: u64,
    /// An index, valid if its bit is set.
    pub index: u64,
    /// An expected value, valid if its bit is set.
    pub expected_value: f64,
    /// A found value, valid if its bit is set.
    pub found_value: f64,
    /// The NUL-terminated name of the argument, or empty.
    pub field: [c_char; 32],
    /// The NUL-terminated reason text, or empty.
    pub reason: [c_char; 128],
}
impl RmCompErrorDetail {
    const ZERO: Self = Self {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
}
/// Maps a core error to a stable error kind.
#[must_use]
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => RM_COMP_INVALID_INPUT,
        Error::NoValue { .. } => RM_COMP_NO_VALUE,
        Error::NoConvergence { .. } => RM_COMP_NO_CONVERGENCE,
        _ => RM_COMP_UNKNOWN_ERROR,
    }
}
/// Converts a C regime code, rejecting all other values.
#[must_use]
pub fn regime_from_code(code: i32) -> Option<Regime> {
    match code {
        RM_COMP_SUBSONIC => Some(Regime::Subsonic),
        RM_COMP_SUPERSONIC => Some(Regime::Supersonic),
        _ => None,
    }
}
/// Converts a C shock branch code, rejecting all other values.
#[must_use]
pub fn branch_from_code(code: i32) -> Option<ShockBranch> {
    match code {
        RM_COMP_WEAK => Some(ShockBranch::Weak),
        RM_COMP_STRONG => Some(ShockBranch::Strong),
        _ => None,
    }
}
fn error_code(kind: i32, name: &str, arguments: &[&str]) -> i32 {
    let position = arguments
        .iter()
        .position(|&argument| argument == name)
        .and_then(|position| i32::try_from(position).ok())
        .map_or(0, |position| 256 * (position + 1));
    kind + position
}
/// One error as plain text, without a buffer.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
/// Builds the fault of a core error: the code of `error_code` and the texts of the error.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (name, field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", "", *reason),
        _ => ("", "", ""),
    };
    let kind = error_status(e);
    Fault {
        code: error_code(kind, name, inputs),
        field,
        reason,
    }
}
fn copy_text(target: &mut [c_char], text: &str) {
    let mut end = text.len().min(target.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let bytes = text.as_bytes().get(..end).unwrap_or_default();
    for (slot, byte) in target.iter_mut().zip(bytes) {
        *slot = c_char::from_ne_bytes([*byte]);
    }
}
impl Fault {
    /// Builds the detail struct of this fault; every byte after a text is zero.
    #[must_use]
    pub fn detail(&self) -> RmCompErrorDetail {
        let mut detail = RmCompErrorDetail::ZERO;
        detail.code = self.code;
        copy_text(&mut detail.field, self.field);
        copy_text(&mut detail.reason, self.reason);
        detail
    }
}
fn finish(result: Result<(), Fault>, detail: *mut RmCompErrorDetail) -> i32 {
    let (code, value) = match result {
        Ok(()) => (RM_COMP_OK, RmCompErrorDetail::ZERO),
        Err(fault) => (fault.code, fault.detail()),
    };
    if !detail.is_null() {
        // SAFETY: the caller guarantees that a non-null detail is aligned and valid for one write.
        unsafe { detail.write(value) };
    }
    code
}
fn invoke<T, A>(
    null: bool,
    arguments: &[&str],
    validate: impl FnOnce() -> Result<A, Error>,
    call: impl FnOnce(A) -> Result<T, Error>,
    write: impl FnOnce(T),
) -> Result<(), Fault> {
    if null {
        return Err(Fault {
            code: error_code(RM_COMP_NULL_POINTER, "out", arguments),
            field: "out",
            reason: "the pointer is null",
        });
    }
    let result = match validate() {
        Err(error) => Err(error),
        Ok(args) => match catch_unwind(AssertUnwindSafe(|| call(args))) {
            Ok(result) => result,
            Err(_) => {
                return Err(Fault {
                    code: RM_COMP_PANIC,
                    field: "",
                    reason: "the library had an internal error",
                });
            }
        },
    };
    match result {
        Ok(value) => {
            write(value);
            Ok(())
        }
        Err(error) => Err(fault_of(&error, arguments)),
    }
}
macro_rules! export {
    ($double:ident, $single:ident, $module:ident::$core:ident $args:tt, $code:ident => $convert:ident, $reason:literal, $doc:literal) => {
        export!(@coded $double, f64, $module::$core $args, $code => $convert, $reason, $doc);
        export!(@coded $single, f32, $module::$core $args, $code => $convert, $reason, $doc);
    };
    (@coded $name:ident, $float:ty, $module:ident::$core:ident($($arg:ident),+), $code:ident => $convert:ident, $reason:literal, $doc:literal) => {
        #[doc = $doc]
        ///
        /// Writes `out` only on success and returns the status code.
        /// # Safety
        /// `out` must point to one writable value (aligned, exclusive access), or be null.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap another
        /// argument (the library does not check this). A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $float,)+ $code: i32, out: *mut $float, detail: *mut RmCompErrorDetail) -> i32 {
            finish(invoke(out.is_null(), &[$(stringify!($arg),)+ stringify!($code), stringify!(out)], || $convert($code).ok_or(Error::InvalidInput {
                name: stringify!($code), reason: $reason,
            }), |code| math::$module::$core($($arg,)+ code), |value| {
                // SAFETY: invoke checked non-null; the caller guarantees valid exclusive storage.
                unsafe { *out = value; }
            }), detail)
        }
    };

    ($double:ident, $single:ident, $module:ident::$core:ident, $arg:ident $(, $code:ident => $convert:ident, $reason:literal)?) => {
        export!(@one $double, f64, $module::$core, $arg $(, $code => $convert, $reason)?);
        export!(@one $single, f32, $module::$core, $arg $(, $code => $convert, $reason)?);
    };
    ($double:ident, $single:ident, $module:ident::$core:ident $args:tt, $doc:literal) => {
        export!(@forward $double, f64, $module::$core $args, $doc);
        export!(@forward $single, f32, $module::$core $args, $doc);
    };
    (@forward $name:ident, $float:ty, $module:ident::$core:ident($($arg:ident),+), $doc:literal) => {
        #[doc = $doc]
        ///
        /// Writes `out` only on success and returns the status code.
        /// # Safety
        /// `out` must point to one writable value (aligned, exclusive access), or be null.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap another
        /// argument (the library does not check this). A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $float,)+ out: *mut $float, detail: *mut RmCompErrorDetail) -> i32 {
            finish(invoke(out.is_null(), &[$(stringify!($arg),)+ stringify!(out)], || Ok(()), |()| math::$module::$core($($arg),+), |value| {
                // SAFETY: invoke checked non-null; the caller guarantees valid exclusive storage.
                unsafe { *out = value; }
            }), detail)
        }
    };
    (@one $name:ident, $float:ty, $module:ident::$core:ident, $arg:ident$(, $code:ident => $convert:ident, $reason:literal)?) => {
        #[doc = concat!("C interface to `", stringify!($core), "`. Writes out only on success.")]
        /// # Safety
        /// A non-null out must point to an aligned, writable value with exclusive access.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap another
        /// argument (the library does not check this). A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(gamma: $float, $arg: $float, $($code: i32,)? out: *mut $float, detail: *mut RmCompErrorDetail) -> i32 {
            finish(invoke(out.is_null(), &[stringify!(gamma), stringify!($arg), $(stringify!($code),)? stringify!(out)], || Ok(($($convert($code).ok_or(Error::InvalidInput { name: stringify!($code), reason: $reason })?,)?)),
                |($($code,)?)| math::$module::$core(gamma, $arg $(, $code)?),
                |value| {
                    // SAFETY: invoke checked non-null; the caller guarantees valid exclusive storage.
                    unsafe { *out = value; }
                }), detail)
        }
    };
}
export! { rm_comp_isentropic_temperature_ratio, rm_comp_isentropic_temperature_ratio_f32, isentropic::isentropic_temperature_ratio, mach }
export! { rm_comp_isentropic_pressure_ratio, rm_comp_isentropic_pressure_ratio_f32, isentropic::isentropic_pressure_ratio, mach }
export! { rm_comp_isentropic_density_ratio, rm_comp_isentropic_density_ratio_f32, isentropic::isentropic_density_ratio, mach }
export! { rm_comp_isentropic_area_ratio, rm_comp_isentropic_area_ratio_f32, isentropic::isentropic_area_ratio, mach }
export! { rm_comp_isentropic_mach_from_temperature_ratio, rm_comp_isentropic_mach_from_temperature_ratio_f32, isentropic_inverse::isentropic_mach_from_temperature_ratio, ratio }
export! { rm_comp_isentropic_mach_from_pressure_ratio, rm_comp_isentropic_mach_from_pressure_ratio_f32, isentropic_inverse::isentropic_mach_from_pressure_ratio, ratio }
export! { rm_comp_isentropic_mach_from_density_ratio, rm_comp_isentropic_mach_from_density_ratio_f32, isentropic_inverse::isentropic_mach_from_density_ratio, ratio }
export! { rm_comp_isentropic_mach_from_area_ratio, rm_comp_isentropic_mach_from_area_ratio_f32, isentropic_inverse::isentropic_mach_from_area_ratio, ratio, regime => regime_from_code, "must be 0 (subsonic) or 1 (supersonic)" }
export! { rm_comp_normal_shock_mach, rm_comp_normal_shock_mach_f32, normal_shock::normal_shock_mach(gamma, mach), "The downstream Mach number of a normal shock. Inputs: finite `gamma > 1` and upstream `mach >= 1`." }
export! { rm_comp_normal_shock_pressure_ratio, rm_comp_normal_shock_pressure_ratio_f32, normal_shock::normal_shock_pressure_ratio(gamma, mach), "The static pressure ratio `p2/p1`. Inputs: finite `gamma > 1` and upstream `mach >= 1`." }
export! { rm_comp_normal_shock_density_ratio, rm_comp_normal_shock_density_ratio_f32, normal_shock::normal_shock_density_ratio(gamma, mach), "The density ratio `rho2/rho1`. Inputs: finite `gamma > 1` and upstream `mach >= 1`." }
export! { rm_comp_normal_shock_temperature_ratio, rm_comp_normal_shock_temperature_ratio_f32, normal_shock::normal_shock_temperature_ratio(gamma, mach), "The temperature ratio `T2/T1`. Inputs: finite `gamma > 1` and upstream `mach >= 1`." }
export! { rm_comp_normal_shock_total_pressure_ratio, rm_comp_normal_shock_total_pressure_ratio_f32, normal_shock::normal_shock_total_pressure_ratio(gamma, mach), "The stagnation pressure ratio across a normal shock. Inputs: finite `gamma > 1` and upstream `mach >= 1`." }
export! { rm_comp_normal_shock_pitot_ratio, rm_comp_normal_shock_pitot_ratio_f32, normal_shock::normal_shock_pitot_ratio(gamma, mach), "The pitot pressure ratio `p02/p1`. Inputs: finite `gamma > 1` and upstream `mach >= 1`." }
export! { rm_comp_oblique_shock_deflection, rm_comp_oblique_shock_deflection_f32, oblique::oblique_shock_deflection(gamma, mach, beta), "Flow deflection of an oblique shock, in radians. Inputs: finite `gamma > 1`, `mach >= 1`, and `0 < beta <= pi/2`; no value below the Mach angle." }
export! { rm_comp_oblique_shock_downstream_mach, rm_comp_oblique_shock_downstream_mach_f32, oblique::oblique_shock_downstream_mach(gamma, mach, beta), "Downstream Mach number of an oblique shock. Inputs: finite `gamma > 1`, `mach >= 1`, and `0 < beta <= pi/2`; no value below the Mach angle." }
export! { rm_comp_oblique_shock_max_deflection, rm_comp_oblique_shock_max_deflection_f32, oblique::oblique_shock_max_deflection(gamma, mach), "Maximum attached shock deflection, in radians. Inputs: finite `gamma > 1` and finite `mach >= 1`." }
export! { rm_comp_oblique_shock_max_deflection_wave_angle, rm_comp_oblique_shock_max_deflection_wave_angle_f32, oblique::oblique_shock_max_deflection_wave_angle(gamma, mach), "Wave angle at maximum attached shock deflection, in radians. Inputs: finite `gamma > 1` and finite `mach >= 1`." }
export! { rm_comp_oblique_shock_sonic_wave_angle, rm_comp_oblique_shock_sonic_wave_angle_f32, oblique::oblique_shock_sonic_wave_angle(gamma, mach), "Wave angle where the downstream Mach number is 1, in radians. Inputs: finite `gamma > 1` and finite `mach >= 1`." }
export! { rm_comp_oblique_shock_sonic_deflection, rm_comp_oblique_shock_sonic_deflection_f32, oblique::oblique_shock_sonic_deflection(gamma, mach), "Deflection where the downstream Mach number is 1, in radians. Inputs: finite `gamma > 1` and finite `mach >= 1`." }
export! { rm_comp_prandtl_meyer_angle, rm_comp_prandtl_meyer_angle_f32, prandtl_meyer::prandtl_meyer_angle(gamma, mach), "The Prandtl-Meyer angle in radians. Inputs: finite `gamma > 1` and finite `mach >= 1`." }
export! { rm_comp_prandtl_meyer_max_angle, rm_comp_prandtl_meyer_max_angle_f32, prandtl_meyer::prandtl_meyer_max_angle(gamma), "The limiting Prandtl-Meyer angle as Mach tends to infinity, in radians. Input: finite `gamma > 1`." }
export! { rm_comp_prandtl_meyer_mach, rm_comp_prandtl_meyer_mach_f32, prandtl_meyer::prandtl_meyer_mach(gamma, nu), "The Mach number whose Prandtl-Meyer angle is `nu` radians. Inputs: finite `gamma > 1` and `nu >= 0`; no value at or above the limiting angle." }
export! { rm_comp_expansion_fan_mach, rm_comp_expansion_fan_mach_f32, prandtl_meyer::expansion_fan_mach(gamma, mach, turn), "The Mach number after an expansion of `turn` radians. Inputs: finite `gamma > 1`, `mach >= 1` and `turn >= 0`." }
export! { rm_comp_mach_angle, rm_comp_mach_angle_f32, prandtl_meyer::mach_angle(mach), "The Mach angle `asin(1 / mach)` in radians. Input: finite `mach >= 1`." }
export! { rm_comp_fanno_temperature_ratio, rm_comp_fanno_temperature_ratio_f32, fanno::fanno_temperature_ratio(gamma, mach), "The Fanno static temperature ratio `T/T*`. Inputs: finite `gamma > 1` and finite `mach >= 0`." }
export! { rm_comp_fanno_pressure_ratio, rm_comp_fanno_pressure_ratio_f32, fanno::fanno_pressure_ratio(gamma, mach), "The Fanno static pressure ratio `p/p*`. Inputs: finite `gamma > 1` and finite `mach > 0`." }
export! { rm_comp_fanno_density_ratio, rm_comp_fanno_density_ratio_f32, fanno::fanno_density_ratio(gamma, mach), "The Fanno density ratio `rho/rho*`. Inputs: finite `gamma > 1` and finite `mach > 0`." }
export! { rm_comp_fanno_velocity_ratio, rm_comp_fanno_velocity_ratio_f32, fanno::fanno_velocity_ratio(gamma, mach), "The Fanno velocity ratio `V/V*`. Inputs: finite `gamma > 1` and finite `mach >= 0`." }
export! { rm_comp_fanno_total_pressure_ratio, rm_comp_fanno_total_pressure_ratio_f32, fanno::fanno_total_pressure_ratio(gamma, mach), "The Fanno total pressure ratio `p0/p0*`. Inputs: finite `gamma > 1` and finite `mach > 0`." }
export! { rm_comp_fanno_friction_parameter, rm_comp_fanno_friction_parameter_f32, fanno::fanno_friction_parameter(gamma, mach), "The friction parameter `4 f L* / D`, with the Fanning factor `f`. Inputs: finite `gamma > 1` and finite `mach > 0`." }
export! { rm_comp_rayleigh_pressure_ratio, rm_comp_rayleigh_pressure_ratio_f32, rayleigh::rayleigh_pressure_ratio(gamma, mach), "The Rayleigh pressure ratio `p/p*`. Inputs: finite `gamma > 1` and finite `mach >= 0`." }
export! { rm_comp_rayleigh_temperature_ratio, rm_comp_rayleigh_temperature_ratio_f32, rayleigh::rayleigh_temperature_ratio(gamma, mach), "The Rayleigh temperature ratio `T/T*`. Inputs: finite `gamma > 1` and finite `mach >= 0`." }
export! { rm_comp_rayleigh_density_ratio, rm_comp_rayleigh_density_ratio_f32, rayleigh::rayleigh_density_ratio(gamma, mach), "The Rayleigh density ratio `rho/rho*`. Inputs: finite `gamma > 1` and finite `mach > 0`." }
export! { rm_comp_rayleigh_velocity_ratio, rm_comp_rayleigh_velocity_ratio_f32, rayleigh::rayleigh_velocity_ratio(gamma, mach), "The Rayleigh velocity ratio `V/V*`. Inputs: finite `gamma > 1` and finite `mach >= 0`." }
export! { rm_comp_rayleigh_total_temperature_ratio, rm_comp_rayleigh_total_temperature_ratio_f32, rayleigh::rayleigh_total_temperature_ratio(gamma, mach), "The Rayleigh stagnation-temperature ratio `T0/T0*`. Inputs: finite `gamma > 1` and finite `mach >= 0`." }
export! { rm_comp_rayleigh_total_pressure_ratio, rm_comp_rayleigh_total_pressure_ratio_f32, rayleigh::rayleigh_total_pressure_ratio(gamma, mach), "The Rayleigh stagnation-pressure ratio `p0/p0*`. Inputs: finite `gamma > 1` and finite `mach >= 0`." }
export! { rm_comp_normal_shock_mach_from_pressure_ratio, rm_comp_normal_shock_mach_from_pressure_ratio_f32, normal_shock_inverse::normal_shock_mach_from_pressure_ratio(gamma, ratio), "Upstream Mach number from the normal-shock static pressure ratio `p2/p1`. Inputs: finite `gamma > 1` and finite `ratio >= 0`; no value for unattainable inputs." }
export! { rm_comp_normal_shock_mach_from_density_ratio, rm_comp_normal_shock_mach_from_density_ratio_f32, normal_shock_inverse::normal_shock_mach_from_density_ratio(gamma, ratio), "Upstream Mach number from the normal-shock density ratio `rho2/rho1`. Inputs: finite `gamma > 1` and finite `ratio >= 0`; no value for unattainable inputs." }
export! { rm_comp_normal_shock_mach_from_temperature_ratio, rm_comp_normal_shock_mach_from_temperature_ratio_f32, normal_shock_inverse::normal_shock_mach_from_temperature_ratio(gamma, ratio), "Upstream Mach number from the normal-shock temperature ratio `T2/T1`. Inputs: finite `gamma > 1` and finite `ratio >= 0`; no value for unattainable inputs." }
export! { rm_comp_normal_shock_mach_from_total_pressure_ratio, rm_comp_normal_shock_mach_from_total_pressure_ratio_f32, normal_shock_inverse::normal_shock_mach_from_total_pressure_ratio(gamma, ratio), "Upstream Mach number from the normal-shock stagnation pressure ratio `p02/p01`. Inputs: finite `gamma > 1` and finite `ratio >= 0`; no value for unattainable inputs." }
export! { rm_comp_normal_shock_mach_from_downstream_mach, rm_comp_normal_shock_mach_from_downstream_mach_f32, normal_shock_inverse::normal_shock_mach_from_downstream_mach(gamma, mach2), "Upstream Mach number from the downstream Mach number `mach2`. Inputs: finite `gamma > 1` and finite `mach2 >= 0`; no value for unattainable inputs." }
export! { rm_comp_fanno_mach_from_temperature_ratio, rm_comp_fanno_mach_from_temperature_ratio_f32, fanno_inverse::fanno_mach_from_temperature_ratio(gamma, ratio), "Fanno Mach number from the static temperature ratio `T/T*`. Inputs: finite `gamma > 1` and finite `ratio >= 0`; no value for unattainable inputs." }
export! { rm_comp_fanno_mach_from_pressure_ratio, rm_comp_fanno_mach_from_pressure_ratio_f32, fanno_inverse::fanno_mach_from_pressure_ratio(gamma, ratio), "Fanno Mach number from the static pressure ratio `p/p*`. Inputs: finite `gamma > 1` and finite `ratio >= 0`; no value for unattainable inputs." }
export! { rm_comp_rayleigh_mach_from_pressure_ratio, rm_comp_rayleigh_mach_from_pressure_ratio_f32, rayleigh_inverse::rayleigh_mach_from_pressure_ratio(gamma, ratio), "Rayleigh Mach number from the static pressure ratio `p/p*`. Inputs: finite `gamma > 1` and finite `ratio >= 0`; no value for unattainable inputs." }
export! { rm_comp_fanno_mach_from_friction_parameter, rm_comp_fanno_mach_from_friction_parameter_f32, fanno_inverse::fanno_mach_from_friction_parameter(gamma, value), regime => regime_from_code, "must be 0 (subsonic) or 1 (supersonic)", "Mach number from the Fanno friction parameter `4 f L* / D`. Inputs: finite `gamma > 1`, finite `value >= 0`, and `regime`: 0 subsonic, 1 supersonic; no value outside the branch range." }
export! { rm_comp_fanno_mach_from_total_pressure_ratio, rm_comp_fanno_mach_from_total_pressure_ratio_f32, fanno_inverse::fanno_mach_from_total_pressure_ratio(gamma, ratio), regime => regime_from_code, "must be 0 (subsonic) or 1 (supersonic)", "Mach number from the Fanno stagnation pressure ratio `p0/p0*`. Inputs: finite `gamma > 1`, finite `ratio >= 0`, and `regime`: 0 subsonic, 1 supersonic; no value outside the branch range." }
export! { rm_comp_rayleigh_mach_from_total_temperature_ratio, rm_comp_rayleigh_mach_from_total_temperature_ratio_f32, rayleigh_inverse::rayleigh_mach_from_total_temperature_ratio(gamma, ratio), regime => regime_from_code, "must be 0 (subsonic) or 1 (supersonic)", "Mach number from the Rayleigh stagnation temperature ratio `T0/T0*`. Inputs: finite `gamma > 1`, finite `ratio >= 0`, and `regime`: 0 subsonic, 1 supersonic; no value outside the branch range." }
export! { rm_comp_rayleigh_mach_from_total_pressure_ratio, rm_comp_rayleigh_mach_from_total_pressure_ratio_f32, rayleigh_inverse::rayleigh_mach_from_total_pressure_ratio(gamma, ratio), regime => regime_from_code, "must be 0 (subsonic) or 1 (supersonic)", "Mach number from the Rayleigh stagnation pressure ratio `p0/p0*`. Inputs: finite `gamma > 1`, finite `ratio >= 0`, and `regime`: 0 subsonic, 1 supersonic; no value outside the branch range." }
export! { rm_comp_oblique_shock_wave_angle, rm_comp_oblique_shock_wave_angle_f32, oblique_wave::oblique_shock_wave_angle(gamma, mach, theta), branch => branch_from_code, "must be 0 (weak) or 1 (strong)", "Attached oblique shock wave angle in radians. Inputs: finite `gamma > 1`, finite `mach >= 1`, finite deflection `theta >= 0` in radians, and `branch`: 0 weak, 1 strong; no value for detached shocks." }
/// Returns the kind carried by an error code.
#[unsafe(no_mangle)]
#[must_use]
pub extern "C" fn rm_comp_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns the static name of the kind carried by an error code.
#[unsafe(no_mangle)]
#[must_use]
pub extern "C" fn rm_comp_error_kind_name(code: i32) -> *const c_char {
    rm_comp_status_name(rm_comp_error_kind(code))
}
/// Returns a static NUL-terminated status name, or "unknown" for unrecognized codes.
#[unsafe(no_mangle)]
#[must_use]
pub extern "C" fn rm_comp_status_name(status: i32) -> *const c_char {
    match status {
        RM_COMP_OK => c"ok",
        RM_COMP_INVALID_INPUT => c"invalid_input",
        RM_COMP_NO_VALUE => c"no_value",
        RM_COMP_NO_CONVERGENCE => c"no_convergence",
        RM_COMP_NULL_POINTER => c"null_pointer",
        RM_COMP_PANIC => c"panic",
        RM_COMP_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Returns the core version as a static NUL-terminated string.
#[unsafe(no_mangle)]
#[must_use]
pub extern "C" fn rm_comp_version() -> *const c_char {
    static VERSION: [u8; math::VERSION.len() + 1] = const {
        let mut bytes = [0; math::VERSION.len() + 1];
        let mut source = math::VERSION.as_bytes();
        let mut target: &mut [u8] = &mut bytes;
        while let ([byte, source_rest @ ..], [slot, target_rest @ ..]) = (source, target) {
            *slot = *byte;
            source = source_rest;
            target = target_rest;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_fluid_compressible::{
        isentropic::{
            isentropic_area_ratio, isentropic_density_ratio, isentropic_pressure_ratio,
            isentropic_temperature_ratio,
        },
        isentropic_inverse::{
            isentropic_mach_from_area_ratio, isentropic_mach_from_density_ratio,
            isentropic_mach_from_pressure_ratio, isentropic_mach_from_temperature_ratio,
        },
    };
    use std::ffi::CStr;
    fn detail_text(bytes: &[c_char]) -> String {
        let end = bytes.iter().position(|&b| b == 0).unwrap();
        assert!(bytes[end..].iter().all(|&b| b == 0));
        String::from_utf8(bytes[..end].iter().map(|b| b.to_ne_bytes()[0]).collect()).unwrap()
    }
    #[test]
    fn detail_text_cuts_at_utf8_boundaries() {
        for name in ["a".repeat(31), "b".repeat(32), "c".repeat(40)] {
            let name = Box::leak(name.into_boxed_str());
            let fault = fault_of(
                &Error::InvalidInput {
                    name,
                    reason: "reason",
                },
                &[name],
            );
            let d = fault.detail();
            assert_eq!(detail_text(&d.field), name[..31]);
            assert_eq!(detail_text(&d.reason), "reason");
        }
        let reason = Box::leak(format!("{}é", "r".repeat(126)).into_boxed_str());
        let d = fault_of(
            &Error::InvalidInput {
                name: "field",
                reason,
            },
            &["field"],
        )
        .detail();
        assert_eq!(detail_text(&d.reason), "r".repeat(126));
        assert_eq!(detail_text(&d.field), "field");
    }
    #[test]
    fn panic_finishes_with_detail() {
        let result = invoke(
            false,
            &["out"],
            || Ok(()),
            |()| -> Result<(), Error> {
                panic!("test panic");
            },
            |()| panic!("must not write"),
        );
        let mut d = RmCompErrorDetail::ZERO;
        assert_eq!(finish(result, &raw mut d), 5);
        assert_eq!(d.code, 5);
        assert_eq!(detail_text(&d.field), "");
        assert_eq!(detail_text(&d.reason), "the library had an internal error");
    }
    #[test]
    fn four_threads_keep_their_own_error_details() {
        let start = std::sync::Barrier::new(4);
        std::thread::scope(|scope| {
            for worker in 0..4 {
                let start = &start;
                scope.spawn(move || {
                    let mut d = RmCompErrorDetail::ZERO;
                    let mut out = -123.0;
                    start.wait();
                    for _ in 0..20 {
                        let (code, field, reason) = match worker {
                            0 => {
                                // SAFETY: out and d are valid exclusive, distinct storage.
                                let code = unsafe {
                                    rm_comp_isentropic_pressure_ratio(
                                        1.0,
                                        2.0,
                                        &raw mut out,
                                        &raw mut d,
                                    )
                                };
                                (code, "gamma", "must be finite and greater than 1")
                            }
                            1 => {
                                // SAFETY: out and d are valid exclusive, distinct storage.
                                let code = unsafe {
                                    rm_comp_isentropic_pressure_ratio(
                                        1.4,
                                        -1.0,
                                        &raw mut out,
                                        &raw mut d,
                                    )
                                };
                                (code, "mach", "must be finite and at least 0")
                            }
                            2 => {
                                // SAFETY: out and d are valid exclusive, distinct storage.
                                let code = unsafe {
                                    rm_comp_oblique_shock_wave_angle(
                                        1.4,
                                        2.0,
                                        0.1,
                                        9,
                                        &raw mut out,
                                        &raw mut d,
                                    )
                                };
                                (code, "branch", "must be 0 (weak) or 1 (strong)")
                            }
                            _ => {
                                // SAFETY: out and d are valid exclusive, distinct storage.
                                let code = unsafe {
                                    rm_comp_isentropic_mach_from_temperature_ratio(
                                        1.4,
                                        0.5,
                                        &raw mut out,
                                        &raw mut d,
                                    )
                                };
                                (code, "", "no Mach number gives a ratio below 1")
                            }
                        };
                        assert_eq!(code, [257, 513, 1025, 2][worker]);
                        assert_eq!(d.code, code);
                        assert_eq!(detail_text(&d.field), field);
                        assert_eq!(detail_text(&d.reason), reason);
                        assert_eq!(out, -123.0);
                    }
                });
            }
        });
    }
    fn assert_success<B: Copy + PartialEq + core::fmt::Debug>(status: i32, got: B, want: B) {
        assert_eq!(status, RM_COMP_OK);
        assert_eq!(got, want);
    }
    fn expected_code(error: &Error, arguments: &[&str]) -> i32 {
        let name = match error {
            Error::InvalidInput { name, .. } => *name,
            _ => "",
        };
        error_code(error_status(error), name, arguments)
    }
    macro_rules! parity {
        ($ty:ty, $export:ident, $core:ident, $input:expr $(, $code:expr, $regime:expr)?) => {{
            let mut out: $ty = -123.0;
            let gamma: $ty = 1.4;
            let input: $ty = $input;
            let expected = $core(gamma, input $(, $regime)?).unwrap();
            // SAFETY: out is writable and correctly aligned.
            let status = unsafe { $export(gamma, input, $($code,)? &mut out, core::ptr::null_mut()) };
            assert_success(status, out.to_bits(), expected.to_bits());
        }};
    }
    #[test]
    fn exact_core_bits_f64() {
        parity! { f64, rm_comp_isentropic_temperature_ratio, isentropic_temperature_ratio, 2.0 }
        parity! { f64, rm_comp_isentropic_pressure_ratio, isentropic_pressure_ratio, 2.0 }
        parity! { f64, rm_comp_isentropic_density_ratio, isentropic_density_ratio, 2.0 }
        parity! { f64, rm_comp_isentropic_area_ratio, isentropic_area_ratio, 2.0 }
        parity! { f64, rm_comp_isentropic_mach_from_temperature_ratio, isentropic_mach_from_temperature_ratio, 1.8 }
        parity! { f64, rm_comp_isentropic_mach_from_pressure_ratio, isentropic_mach_from_pressure_ratio, 7.824_449 }
        parity! { f64, rm_comp_isentropic_mach_from_density_ratio, isentropic_mach_from_density_ratio, 4.0 }
        parity! { f64, rm_comp_isentropic_mach_from_area_ratio, isentropic_mach_from_area_ratio, 1.6875, 0, Regime::Subsonic }
        parity! { f64, rm_comp_isentropic_mach_from_area_ratio, isentropic_mach_from_area_ratio, 1.6875, 1, Regime::Supersonic }
    }
    #[test]
    fn exact_core_bits_f32() {
        parity! { f32, rm_comp_isentropic_temperature_ratio_f32, isentropic_temperature_ratio, 2.0 }
        parity! { f32, rm_comp_isentropic_pressure_ratio_f32, isentropic_pressure_ratio, 2.0 }
        parity! { f32, rm_comp_isentropic_density_ratio_f32, isentropic_density_ratio, 2.0 }
        parity! { f32, rm_comp_isentropic_area_ratio_f32, isentropic_area_ratio, 2.0 }
        parity! { f32, rm_comp_isentropic_mach_from_temperature_ratio_f32, isentropic_mach_from_temperature_ratio, 1.8 }
        parity! { f32, rm_comp_isentropic_mach_from_pressure_ratio_f32, isentropic_mach_from_pressure_ratio, 7.824_449 }
        parity! { f32, rm_comp_isentropic_mach_from_density_ratio_f32, isentropic_mach_from_density_ratio, 4.0 }
        parity! { f32, rm_comp_isentropic_mach_from_area_ratio_f32, isentropic_mach_from_area_ratio, 1.6875, 0, Regime::Subsonic }
        parity! { f32, rm_comp_isentropic_mach_from_area_ratio_f32, isentropic_mach_from_area_ratio, 1.6875, 1, Regime::Supersonic }
    }
    macro_rules! errors {
        ($test:ident, $ty:ty, $pressure:ident, $temperature:ident, $area:ident) => {
            #[test]
            fn $test() {
                let mut out: $ty = -123.0;
                let untouched = out.to_bits();
                let bad_gamma: $ty = 1.0;
                let gamma: $ty = 1.4;
                let mach: $ty = 2.0;
                let low: $ty = 0.5;
                let ratio: $ty = 1.6875;
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $pressure(bad_gamma, mach, &mut out, core::ptr::null_mut()) };
                assert_eq!(status, 257);
                assert_eq!(out.to_bits(), untouched);
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $temperature(gamma, low, &mut out, core::ptr::null_mut()) };
                assert_eq!(status, RM_COMP_NO_VALUE);
                assert_eq!(out.to_bits(), untouched);
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $area(bad_gamma, ratio, 2, &mut out, core::ptr::null_mut()) };
                assert_eq!(status, 769);
                assert_eq!(out.to_bits(), untouched);
                // SAFETY: null output is supported and takes precedence over invalid inputs.
                let status = unsafe {
                    $area(
                        bad_gamma,
                        ratio,
                        2,
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(status, 1028);
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $pressure(gamma, mach, &mut out, core::ptr::null_mut()) };
                assert_eq!(status, RM_COMP_OK);
            }
        };
    }
    errors! { error_contracts_f64, f64, rm_comp_isentropic_pressure_ratio, rm_comp_isentropic_mach_from_temperature_ratio, rm_comp_isentropic_mach_from_area_ratio }
    errors! { error_contracts_f32, f32, rm_comp_isentropic_pressure_ratio_f32, rm_comp_isentropic_mach_from_temperature_ratio_f32, rm_comp_isentropic_mach_from_area_ratio_f32 }
    macro_rules! bits {
        ($ty:ty, $export:ident, $module:ident::$core:ident($($input:literal),+)) => {{
            let mut out: $ty = -123.0;
            let expected = math::$module::$core::<$ty>($($input),+).unwrap();
            // SAFETY: out is writable and correctly aligned.
            let status = unsafe { $export($($input,)+ &mut out, core::ptr::null_mut()) };
            assert_success(status, out.to_bits(), expected.to_bits());
        }};
    }
    macro_rules! both {
        ($double:ident, $single:ident, $module:ident::$core:ident $inputs:tt) => {
            bits! { f64, $double, $module::$core $inputs }
            bits! { f32, $single, $module::$core $inputs }
        };
    }
    #[test]
    fn forward_core_bits() {
        both! { rm_comp_normal_shock_mach, rm_comp_normal_shock_mach_f32, normal_shock::normal_shock_mach(1.4, 2.0) }
        both! { rm_comp_normal_shock_pressure_ratio, rm_comp_normal_shock_pressure_ratio_f32, normal_shock::normal_shock_pressure_ratio(1.4, 2.0) }
        both! { rm_comp_normal_shock_density_ratio, rm_comp_normal_shock_density_ratio_f32, normal_shock::normal_shock_density_ratio(1.4, 2.0) }
        both! { rm_comp_normal_shock_temperature_ratio, rm_comp_normal_shock_temperature_ratio_f32, normal_shock::normal_shock_temperature_ratio(1.4, 2.0) }
        both! { rm_comp_normal_shock_total_pressure_ratio, rm_comp_normal_shock_total_pressure_ratio_f32, normal_shock::normal_shock_total_pressure_ratio(1.4, 2.0) }
        both! { rm_comp_normal_shock_pitot_ratio, rm_comp_normal_shock_pitot_ratio_f32, normal_shock::normal_shock_pitot_ratio(1.4, 2.0) }
        both! { rm_comp_oblique_shock_max_deflection, rm_comp_oblique_shock_max_deflection_f32, oblique::oblique_shock_max_deflection(1.4, 2.0) }
        both! { rm_comp_oblique_shock_max_deflection_wave_angle, rm_comp_oblique_shock_max_deflection_wave_angle_f32, oblique::oblique_shock_max_deflection_wave_angle(1.4, 2.0) }
        both! { rm_comp_oblique_shock_sonic_wave_angle, rm_comp_oblique_shock_sonic_wave_angle_f32, oblique::oblique_shock_sonic_wave_angle(1.4, 2.0) }
        both! { rm_comp_oblique_shock_sonic_deflection, rm_comp_oblique_shock_sonic_deflection_f32, oblique::oblique_shock_sonic_deflection(1.4, 2.0) }
        both! { rm_comp_prandtl_meyer_angle, rm_comp_prandtl_meyer_angle_f32, prandtl_meyer::prandtl_meyer_angle(1.4, 2.0) }
        both! { rm_comp_fanno_temperature_ratio, rm_comp_fanno_temperature_ratio_f32, fanno::fanno_temperature_ratio(1.4, 0.5) }
        both! { rm_comp_fanno_temperature_ratio, rm_comp_fanno_temperature_ratio_f32, fanno::fanno_temperature_ratio(1.4, 2.0) }
        both! { rm_comp_fanno_pressure_ratio, rm_comp_fanno_pressure_ratio_f32, fanno::fanno_pressure_ratio(1.4, 0.5) }
        both! { rm_comp_fanno_pressure_ratio, rm_comp_fanno_pressure_ratio_f32, fanno::fanno_pressure_ratio(1.4, 2.0) }
        both! { rm_comp_fanno_density_ratio, rm_comp_fanno_density_ratio_f32, fanno::fanno_density_ratio(1.4, 0.5) }
        both! { rm_comp_fanno_density_ratio, rm_comp_fanno_density_ratio_f32, fanno::fanno_density_ratio(1.4, 2.0) }
        both! { rm_comp_fanno_velocity_ratio, rm_comp_fanno_velocity_ratio_f32, fanno::fanno_velocity_ratio(1.4, 0.5) }
        both! { rm_comp_fanno_velocity_ratio, rm_comp_fanno_velocity_ratio_f32, fanno::fanno_velocity_ratio(1.4, 2.0) }
        both! { rm_comp_fanno_total_pressure_ratio, rm_comp_fanno_total_pressure_ratio_f32, fanno::fanno_total_pressure_ratio(1.4, 0.5) }
        both! { rm_comp_fanno_total_pressure_ratio, rm_comp_fanno_total_pressure_ratio_f32, fanno::fanno_total_pressure_ratio(1.4, 2.0) }
        both! { rm_comp_fanno_friction_parameter, rm_comp_fanno_friction_parameter_f32, fanno::fanno_friction_parameter(1.4, 0.5) }
        both! { rm_comp_fanno_friction_parameter, rm_comp_fanno_friction_parameter_f32, fanno::fanno_friction_parameter(1.4, 2.0) }
        both! { rm_comp_rayleigh_pressure_ratio, rm_comp_rayleigh_pressure_ratio_f32, rayleigh::rayleigh_pressure_ratio(1.4, 0.5) }
        both! { rm_comp_rayleigh_pressure_ratio, rm_comp_rayleigh_pressure_ratio_f32, rayleigh::rayleigh_pressure_ratio(1.4, 2.0) }
        both! { rm_comp_rayleigh_temperature_ratio, rm_comp_rayleigh_temperature_ratio_f32, rayleigh::rayleigh_temperature_ratio(1.4, 0.5) }
        both! { rm_comp_rayleigh_temperature_ratio, rm_comp_rayleigh_temperature_ratio_f32, rayleigh::rayleigh_temperature_ratio(1.4, 2.0) }
        both! { rm_comp_rayleigh_density_ratio, rm_comp_rayleigh_density_ratio_f32, rayleigh::rayleigh_density_ratio(1.4, 0.5) }
        both! { rm_comp_rayleigh_density_ratio, rm_comp_rayleigh_density_ratio_f32, rayleigh::rayleigh_density_ratio(1.4, 2.0) }
        both! { rm_comp_rayleigh_velocity_ratio, rm_comp_rayleigh_velocity_ratio_f32, rayleigh::rayleigh_velocity_ratio(1.4, 0.5) }
        both! { rm_comp_rayleigh_velocity_ratio, rm_comp_rayleigh_velocity_ratio_f32, rayleigh::rayleigh_velocity_ratio(1.4, 2.0) }
        both! { rm_comp_rayleigh_total_temperature_ratio, rm_comp_rayleigh_total_temperature_ratio_f32, rayleigh::rayleigh_total_temperature_ratio(1.4, 0.5) }
        both! { rm_comp_rayleigh_total_temperature_ratio, rm_comp_rayleigh_total_temperature_ratio_f32, rayleigh::rayleigh_total_temperature_ratio(1.4, 2.0) }
        both! { rm_comp_rayleigh_total_pressure_ratio, rm_comp_rayleigh_total_pressure_ratio_f32, rayleigh::rayleigh_total_pressure_ratio(1.4, 0.5) }
        both! { rm_comp_rayleigh_total_pressure_ratio, rm_comp_rayleigh_total_pressure_ratio_f32, rayleigh::rayleigh_total_pressure_ratio(1.4, 2.0) }
        both! { rm_comp_oblique_shock_deflection, rm_comp_oblique_shock_deflection_f32, oblique::oblique_shock_deflection(1.4, 2.0, 0.7) }
        both! { rm_comp_oblique_shock_downstream_mach, rm_comp_oblique_shock_downstream_mach_f32, oblique::oblique_shock_downstream_mach(1.4, 2.0, 0.7) }
        both! { rm_comp_expansion_fan_mach, rm_comp_expansion_fan_mach_f32, prandtl_meyer::expansion_fan_mach(1.4, 2.0, 0.1) }
        both! { rm_comp_prandtl_meyer_mach, rm_comp_prandtl_meyer_mach_f32, prandtl_meyer::prandtl_meyer_mach(1.4, 0.5) }
        both! { rm_comp_prandtl_meyer_max_angle, rm_comp_prandtl_meyer_max_angle_f32, prandtl_meyer::prandtl_meyer_max_angle(1.4) }
        both! { rm_comp_mach_angle, rm_comp_mach_angle_f32, prandtl_meyer::mach_angle(2.0) }
    }
    macro_rules! forward_contracts {
        ($test:ident, $ty:ty, $rayleigh:ident, $fanno:ident, $fan:ident, $shock:ident, $deflection:ident, $inverse:ident, $angle:ident, $max:ident) => {
            #[test]
            fn $test() {
                let mut out: $ty = -123.0;
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $rayleigh(3.0, 0.0, &mut out, core::ptr::null_mut()) };
                assert_success(status, out.to_bits(), <$ty>::to_bits(4.0));
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $fanno(1.4, 1.0, &mut out, core::ptr::null_mut()) };
                assert_success(status, out.to_bits(), <$ty>::to_bits(0.0));
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $fan(1.4, 1.0, 0.0, &mut out, core::ptr::null_mut()) };
                assert_success(status, out.to_bits(), <$ty>::to_bits(1.0));

                out = -123.0;
                let untouched = out.to_bits();
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $shock(1.4, 0.5, &mut out, core::ptr::null_mut()) };
                let error = math::normal_shock::normal_shock_mach::<$ty>(1.4, 0.5).unwrap_err();
                assert_eq!(status, expected_code(&error, &["gamma", "mach", "out"]));
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $deflection(1.4, 2.0, 0.3, &mut out, core::ptr::null_mut()) };
                let error =
                    math::oblique::oblique_shock_deflection::<$ty>(1.4, 2.0, 0.3).unwrap_err();
                assert_eq!(
                    status,
                    expected_code(&error, &["gamma", "mach", "beta", "out"])
                );
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $inverse(1.4, 3.0, &mut out, core::ptr::null_mut()) };
                let error = math::prandtl_meyer::prandtl_meyer_mach::<$ty>(1.4, 3.0).unwrap_err();
                assert_eq!(status, expected_code(&error, &["gamma", "nu", "out"]));
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $angle(0.5, &mut out, core::ptr::null_mut()) };
                assert_eq!(status, 257);
                assert_eq!(out.to_bits(), untouched);

                // SAFETY: null output pointers are explicitly supported.
                unsafe {
                    assert_eq!($max(1.4, core::ptr::null_mut(), core::ptr::null_mut()), 516);
                    assert_eq!(
                        $shock(1.4, 2.0, core::ptr::null_mut(), core::ptr::null_mut()),
                        772
                    );
                    assert_eq!(
                        $fan(1.4, 2.0, 0.1, core::ptr::null_mut(), core::ptr::null_mut()),
                        1028
                    );
                }
            }
        };
    }
    forward_contracts! { forward_contracts_f64, f64, rm_comp_rayleigh_pressure_ratio, rm_comp_fanno_friction_parameter, rm_comp_expansion_fan_mach, rm_comp_normal_shock_mach, rm_comp_oblique_shock_deflection, rm_comp_prandtl_meyer_mach, rm_comp_mach_angle, rm_comp_prandtl_meyer_max_angle }
    forward_contracts! { forward_contracts_f32, f32, rm_comp_rayleigh_pressure_ratio_f32, rm_comp_fanno_friction_parameter_f32, rm_comp_expansion_fan_mach_f32, rm_comp_normal_shock_mach_f32, rm_comp_oblique_shock_deflection_f32, rm_comp_prandtl_meyer_mach_f32, rm_comp_mach_angle_f32, rm_comp_prandtl_meyer_max_angle_f32 }
    macro_rules! inverse_bits {
        ($double:ident, $single:ident, $module:ident::$inverse:ident, $forward_module:ident::$forward:ident, $mach:expr $(, $code:expr, $regime:expr)?) => {{
            macro_rules! check {
                ($ty:ty, $export:ident) => {{
                    let gamma: $ty = 1.4;
                    let mach: $ty = $mach;
                    let input = math::$forward_module::$forward(gamma, mach).unwrap();
                    let expected = math::$module::$inverse(gamma, input $(, $regime)?).unwrap();
                    let mut out: $ty = -123.0;
                    // SAFETY: out is writable and correctly aligned.
                    let status = unsafe { $export(gamma, input, $($code,)? &mut out, core::ptr::null_mut()) };
                    assert_success(status, out.to_bits(), expected.to_bits());
                }};
            }
            check!(f64, $double);
            check!(f32, $single);
        }};
    }
    #[test]
    fn inverse_core_bits() {
        inverse_bits! { rm_comp_normal_shock_mach_from_pressure_ratio, rm_comp_normal_shock_mach_from_pressure_ratio_f32, normal_shock_inverse::normal_shock_mach_from_pressure_ratio, normal_shock::normal_shock_pressure_ratio, 2.0 }
        inverse_bits! { rm_comp_normal_shock_mach_from_density_ratio, rm_comp_normal_shock_mach_from_density_ratio_f32, normal_shock_inverse::normal_shock_mach_from_density_ratio, normal_shock::normal_shock_density_ratio, 2.0 }
        inverse_bits! { rm_comp_normal_shock_mach_from_temperature_ratio, rm_comp_normal_shock_mach_from_temperature_ratio_f32, normal_shock_inverse::normal_shock_mach_from_temperature_ratio, normal_shock::normal_shock_temperature_ratio, 2.0 }
        inverse_bits! { rm_comp_normal_shock_mach_from_total_pressure_ratio, rm_comp_normal_shock_mach_from_total_pressure_ratio_f32, normal_shock_inverse::normal_shock_mach_from_total_pressure_ratio, normal_shock::normal_shock_total_pressure_ratio, 2.0 }
        inverse_bits! { rm_comp_normal_shock_mach_from_downstream_mach, rm_comp_normal_shock_mach_from_downstream_mach_f32, normal_shock_inverse::normal_shock_mach_from_downstream_mach, normal_shock::normal_shock_mach, 2.0 }
        inverse_bits! { rm_comp_fanno_mach_from_temperature_ratio, rm_comp_fanno_mach_from_temperature_ratio_f32, fanno_inverse::fanno_mach_from_temperature_ratio, fanno::fanno_temperature_ratio, 2.0 }
        inverse_bits! { rm_comp_fanno_mach_from_pressure_ratio, rm_comp_fanno_mach_from_pressure_ratio_f32, fanno_inverse::fanno_mach_from_pressure_ratio, fanno::fanno_pressure_ratio, 2.0 }
        inverse_bits! { rm_comp_rayleigh_mach_from_pressure_ratio, rm_comp_rayleigh_mach_from_pressure_ratio_f32, rayleigh_inverse::rayleigh_mach_from_pressure_ratio, rayleigh::rayleigh_pressure_ratio, 2.0 }
        inverse_bits! { rm_comp_fanno_mach_from_friction_parameter, rm_comp_fanno_mach_from_friction_parameter_f32, fanno_inverse::fanno_mach_from_friction_parameter, fanno::fanno_friction_parameter, 0.5, 0, Regime::Subsonic }
        inverse_bits! { rm_comp_fanno_mach_from_friction_parameter, rm_comp_fanno_mach_from_friction_parameter_f32, fanno_inverse::fanno_mach_from_friction_parameter, fanno::fanno_friction_parameter, 2.0, 1, Regime::Supersonic }
        inverse_bits! { rm_comp_fanno_mach_from_total_pressure_ratio, rm_comp_fanno_mach_from_total_pressure_ratio_f32, fanno_inverse::fanno_mach_from_total_pressure_ratio, fanno::fanno_total_pressure_ratio, 0.5, 0, Regime::Subsonic }
        inverse_bits! { rm_comp_fanno_mach_from_total_pressure_ratio, rm_comp_fanno_mach_from_total_pressure_ratio_f32, fanno_inverse::fanno_mach_from_total_pressure_ratio, fanno::fanno_total_pressure_ratio, 2.0, 1, Regime::Supersonic }
        inverse_bits! { rm_comp_rayleigh_mach_from_total_temperature_ratio, rm_comp_rayleigh_mach_from_total_temperature_ratio_f32, rayleigh_inverse::rayleigh_mach_from_total_temperature_ratio, rayleigh::rayleigh_total_temperature_ratio, 0.5, 0, Regime::Subsonic }
        inverse_bits! { rm_comp_rayleigh_mach_from_total_temperature_ratio, rm_comp_rayleigh_mach_from_total_temperature_ratio_f32, rayleigh_inverse::rayleigh_mach_from_total_temperature_ratio, rayleigh::rayleigh_total_temperature_ratio, 2.0, 1, Regime::Supersonic }
        inverse_bits! { rm_comp_rayleigh_mach_from_total_pressure_ratio, rm_comp_rayleigh_mach_from_total_pressure_ratio_f32, rayleigh_inverse::rayleigh_mach_from_total_pressure_ratio, rayleigh::rayleigh_total_pressure_ratio, 0.5, 0, Regime::Subsonic }
        inverse_bits! { rm_comp_rayleigh_mach_from_total_pressure_ratio, rm_comp_rayleigh_mach_from_total_pressure_ratio_f32, rayleigh_inverse::rayleigh_mach_from_total_pressure_ratio, rayleigh::rayleigh_total_pressure_ratio, 2.0, 1, Regime::Supersonic }
    }
    macro_rules! inverse_contracts {
        ($test:ident, $angles_test:ident, $ty:ty, $wave:ident, $pressure:ident, $friction:ident) => {
            #[test]
            fn $angles_test() {
                let mut angles: [$ty; 2] = [0.0; 2];
                for (i, branch) in [ShockBranch::Weak, ShockBranch::Strong]
                    .into_iter()
                    .enumerate()
                {
                    let expected =
                        math::oblique_wave::oblique_shock_wave_angle::<$ty>(1.4, 2.0, 0.2, branch)
                            .unwrap();
                    let code = i32::try_from(i).unwrap();
                    // SAFETY: the indexed output is writable and correctly aligned.
                    let status = unsafe {
                        $wave(1.4, 2.0, 0.2, code, &mut angles[i], core::ptr::null_mut())
                    };
                    assert_success(status, angles[i].to_bits(), expected.to_bits());
                    let theta = math::oblique::oblique_shock_deflection::<$ty>(1.4, 2.0, angles[i])
                        .unwrap();
                    let expected = math::oblique_wave::oblique_shock_wave_angle::<$ty>(
                        1.4, 2.0, theta, branch,
                    )
                    .unwrap();
                    // SAFETY: the indexed output is writable and correctly aligned.
                    let status = unsafe {
                        $wave(
                            1.4,
                            2.0,
                            theta,
                            i32::try_from(i).unwrap(),
                            &mut angles[i],
                            core::ptr::null_mut(),
                        )
                    };
                    assert_success(status, angles[i].to_bits(), expected.to_bits());
                }
                assert!(angles[0] < angles[1]);
            }
            #[test]
            fn $test() {
                let mut out: $ty = -123.0;
                let untouched = out.to_bits();
                let check = |status: i32, error: Error, out: $ty, arguments: &[&str]| {
                    assert_eq!(status, expected_code(&error, arguments));
                    assert_eq!(out.to_bits(), untouched);
                };
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $wave(1.4, 2.0, 1.0, 0, &mut out, core::ptr::null_mut()) };
                check(
                    status,
                    math::oblique_wave::oblique_shock_wave_angle::<$ty>(
                        1.4,
                        2.0,
                        1.0,
                        ShockBranch::Weak,
                    )
                    .unwrap_err(),
                    out,
                    &["gamma", "mach", "theta", "branch", "out"],
                );
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $pressure(1.4, 0.5, &mut out, core::ptr::null_mut()) };
                check(
                    status,
                    math::normal_shock_inverse::normal_shock_mach_from_pressure_ratio::<$ty>(
                        1.4, 0.5,
                    )
                    .unwrap_err(),
                    out,
                    &["gamma", "ratio", "out"],
                );
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $friction(0.5, 0.0, 2, &mut out, core::ptr::null_mut()) };
                check(
                    status,
                    Error::InvalidInput {
                        name: "regime",
                        reason: "must be 0 (subsonic) or 1 (supersonic)",
                    },
                    out,
                    &["gamma", "value", "regime", "out"],
                );
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $wave(0.5, 2.0, 0.2, -1, &mut out, core::ptr::null_mut()) };
                check(
                    status,
                    Error::InvalidInput {
                        name: "branch",
                        reason: "must be 0 (weak) or 1 (strong)",
                    },
                    out,
                    &["gamma", "mach", "theta", "branch", "out"],
                );
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $friction(0.5, 0.0, 0, &mut out, core::ptr::null_mut()) };
                check(
                    status,
                    math::fanno_inverse::fanno_mach_from_friction_parameter::<$ty>(
                        0.5,
                        0.0,
                        Regime::Subsonic,
                    )
                    .unwrap_err(),
                    out,
                    &["gamma", "value", "regime", "out"],
                );
                // SAFETY: null output pointers are explicitly supported.
                unsafe {
                    assert_eq!(
                        $friction(0.5, 0.0, 2, core::ptr::null_mut(), core::ptr::null_mut()),
                        1028
                    );
                    assert_eq!(
                        $wave(
                            0.5,
                            2.0,
                            0.2,
                            -1,
                            core::ptr::null_mut(),
                            core::ptr::null_mut()
                        ),
                        1284
                    );
                }
                assert_eq!(out.to_bits(), untouched);
            }
        };
    }
    inverse_contracts! { inverse_contracts_f64, inverse_wave_bits_f64, f64, rm_comp_oblique_shock_wave_angle, rm_comp_normal_shock_mach_from_pressure_ratio, rm_comp_fanno_mach_from_friction_parameter }
    inverse_contracts! { inverse_contracts_f32, inverse_wave_bits_f32, f32, rm_comp_oblique_shock_wave_angle_f32, rm_comp_normal_shock_mach_from_pressure_ratio_f32, rm_comp_fanno_mach_from_friction_parameter_f32 }
    #[test]
    fn panic_and_unmatched_names() {
        assert_eq!(error_code(1, "missing", &["gamma", "mach", "out"]), 1);
        assert_eq!(error_code(6, "", &["gamma", "out"]), 6);
        let status = invoke(
            false,
            &["out"],
            || Ok(()),
            |()| -> Result<(), Error> { panic!("test") },
            |()| panic!("must not write"),
        );
        assert_eq!(status.unwrap_err().code, RM_COMP_PANIC);
    }
    #[test]
    fn kinds_version_and_conversions() {
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"no_convergence"),
            (4, c"null_pointer"),
            (5, c"panic"),
            (6, c"unknown_error"),
            (99, c"unknown"),
        ] {
            // SAFETY: status names are static NUL-terminated strings.
            let actual = unsafe { CStr::from_ptr(rm_comp_status_name(code)) };
            assert_eq!(actual, name);
        }
        // SAFETY: the version is a static NUL-terminated string.
        let version = unsafe { CStr::from_ptr(rm_comp_version()) };
        assert_eq!(version.to_bytes(), math::VERSION.as_bytes());
        assert_eq!(error_status(&Error::NoConvergence { reason: "r" }), 3);
        assert_eq!(regime_from_code(0), Some(Regime::Subsonic));
        assert_eq!(regime_from_code(1), Some(Regime::Supersonic));
        assert_eq!(regime_from_code(-1), None);
        assert_eq!(branch_from_code(0), Some(ShockBranch::Weak));
        assert_eq!(branch_from_code(1), Some(ShockBranch::Strong));
        assert_eq!(branch_from_code(2), None);
    }
}

#[cfg(test)]
mod stateless_tests {
    use super::*;
    macro_rules! codes {
        ($test:ident, $ty:ty, $pressure:ident, $area:ident, $wave:ident, $angle:ident) => {
            #[test]
            fn $test() {
                let mut value: $ty = -123.0;
                // SAFETY: scalar storage is valid and exclusive; null outputs are supported.
                unsafe {
                    assert_eq!(
                        $pressure(1.0, 2.0, &raw mut value, core::ptr::null_mut()),
                        257
                    );
                    assert_eq!(value, -123.0);
                    assert_eq!(
                        $pressure(1.4, -1.0, &raw mut value, core::ptr::null_mut()),
                        513
                    );
                    assert_eq!(value, -123.0);
                    assert_eq!(
                        $pressure(1.4, 2.0, core::ptr::null_mut(), core::ptr::null_mut()),
                        772
                    );
                    assert_eq!(
                        $area(1.4, 2.0, 9, &raw mut value, core::ptr::null_mut()),
                        769
                    );
                    assert_eq!(value, -123.0);
                    assert_eq!(
                        $wave(1.4, 2.0, 0.1, 9, &raw mut value, core::ptr::null_mut()),
                        1025
                    );
                    assert_eq!(value, -123.0);
                    assert_eq!(
                        $angle(2.0, core::ptr::null_mut(), core::ptr::null_mut()),
                        516
                    );
                }
            }
        };
    }
    codes! { codes_f64, f64, rm_comp_isentropic_pressure_ratio, rm_comp_isentropic_mach_from_area_ratio, rm_comp_oblique_shock_wave_angle, rm_comp_mach_angle }
    codes! { codes_f32, f32, rm_comp_isentropic_pressure_ratio_f32, rm_comp_isentropic_mach_from_area_ratio_f32, rm_comp_oblique_shock_wave_angle_f32, rm_comp_mach_angle_f32 }
    #[test]
    fn decode_kinds() {
        assert_eq!(rm_comp_error_kind(513), 1);
        for (kind, name) in (0..=6).zip([
            c"ok",
            c"invalid_input",
            c"no_value",
            c"no_convergence",
            c"null_pointer",
            c"panic",
            c"unknown_error",
        ]) {
            // SAFETY: the name is a static NUL-terminated string.
            let plain = unsafe { std::ffi::CStr::from_ptr(rm_comp_error_kind_name(kind)) };
            // SAFETY: the name is a static NUL-terminated string.
            let positioned =
                unsafe { std::ffi::CStr::from_ptr(rm_comp_error_kind_name(kind + 256)) };
            assert_eq!(plain, name);
            assert_eq!(positioned, name);
        }
        // SAFETY: name is a static NUL-terminated string.
        let unknown = unsafe { std::ffi::CStr::from_ptr(rm_comp_error_kind_name(99)) };
        assert_eq!(unknown, c"unknown");
    }
}

#[cfg(test)]
mod detail_tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    fn dirty() -> RmCompErrorDetail {
        RmCompErrorDetail {
            code: -1,
            set: 31,
            expected: 7,
            found: 7,
            index: 7,
            expected_value: 7.0,
            found_value: 7.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn text(bytes: &[c_char]) -> (String, bool) {
        let end = bytes.iter().position(|&b| b == 0).unwrap();
        let tail = bytes.get(end..).unwrap().iter().all(|&b| b == 0);
        let raw: Vec<u8> = bytes
            .get(..end)
            .unwrap()
            .iter()
            .map(|&b| b.to_ne_bytes()[0])
            .collect();
        (String::from_utf8(raw).unwrap(), tail)
    }
    fn check(d: &RmCompErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!((d.code, d.set), (code, 0));
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!(text(&d.field), (field.to_string(), true));
        assert_eq!(text(&d.reason), (reason.to_string(), true));
    }
    #[test]
    fn layout() {
        assert_eq!(size_of::<RmCompErrorDetail>(), 208);
        assert_eq!(offset_of!(RmCompErrorDetail, code), 0);
        assert_eq!(offset_of!(RmCompErrorDetail, set), 4);
        assert_eq!(offset_of!(RmCompErrorDetail, expected), 8);
        assert_eq!(offset_of!(RmCompErrorDetail, found), 16);
        assert_eq!(offset_of!(RmCompErrorDetail, index), 24);
        assert_eq!(offset_of!(RmCompErrorDetail, expected_value), 32);
        assert_eq!(offset_of!(RmCompErrorDetail, found_value), 40);
        assert_eq!(offset_of!(RmCompErrorDetail, field), 48);
        assert_eq!(offset_of!(RmCompErrorDetail, reason), 80);
    }
    macro_rules! details {
        ($test:ident, $ty:ty, $pressure:ident, $area:ident, $temperature:ident) => {
            #[test]
            fn $test() {
                let mut out: $ty = -123.0;
                let marker = out.to_bits();
                let mut d = dirty();
                // SAFETY: out and d are valid, aligned and distinct.
                let s = unsafe { $pressure(1.0, 2.0, &raw mut out, &raw mut d) };
                assert_eq!(s, 257);
                check(&d, 257, "gamma", "must be finite and greater than 1");
                // SAFETY: as above; a null detail is allowed.
                let s = unsafe { $pressure(1.0, 2.0, &raw mut out, core::ptr::null_mut()) };
                assert_eq!((s, out.to_bits()), (257, marker));
                d = dirty();
                // SAFETY: as above.
                let s = unsafe { $area(1.0, 1.6875, 2, &raw mut out, &raw mut d) };
                assert_eq!(s, 769);
                check(&d, 769, "regime", "must be 0 (subsonic) or 1 (supersonic)");
                d = dirty();
                // SAFETY: a null out is allowed; d is valid.
                let s = unsafe { $area(1.0, 1.6875, 2, core::ptr::null_mut(), &raw mut d) };
                assert_eq!(s, 1028);
                check(&d, 1028, "out", "the pointer is null");
                let null = core::ptr::null_mut();
                // SAFETY: a null out and a null detail are allowed.
                let s = unsafe { $area(1.0, 1.6875, 2, null, core::ptr::null_mut()) };
                assert_eq!(s, 1028);
                d = dirty();
                // SAFETY: as above.
                let s = unsafe { $temperature(1.4, 0.5, &raw mut out, &raw mut d) };
                assert_eq!(s, 2);
                check(&d, 2, "", "no Mach number gives a ratio below 1");
                // SAFETY: as above.
                let s = unsafe { $temperature(1.4, 0.5, &raw mut out, core::ptr::null_mut()) };
                assert_eq!((s, out.to_bits()), (2, marker));
                d = dirty();
                // SAFETY: as above.
                let s = unsafe { $pressure(1.4, 2.0, &raw mut out, &raw mut d) };
                assert_eq!(s, 0);
                assert_eq!(d, RmCompErrorDetail::ZERO);
            }
        };
    }
    details! { details_f64, f64, rm_comp_isentropic_pressure_ratio, rm_comp_isentropic_mach_from_area_ratio, rm_comp_isentropic_mach_from_temperature_ratio }
    details! { details_f32, f32, rm_comp_isentropic_pressure_ratio_f32, rm_comp_isentropic_mach_from_area_ratio_f32, rm_comp_isentropic_mach_from_temperature_ratio_f32 }
    #[test]
    fn faults() {
        let reason = "the bracketing solver reached its step limit";
        let f = fault_of(
            &Error::NoConvergence { reason },
            &["gamma", "ratio", "regime", "out"],
        );
        assert_eq!((f.code, f.field, f.reason), (3, "", reason));
        let e = Error::InvalidInput {
            name: "theta",
            reason: "r",
        };
        let f = fault_of(&e, &["gamma", "mach", "theta", "branch", "out"]);
        assert_eq!((f.code, f.field), (769, "theta"));
        let long = Fault {
            code: 1,
            field: "é",
            reason: "ééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé",
        };
        let d = long.detail();
        assert_eq!(text(&d.reason).0.len(), 126);
    }
}

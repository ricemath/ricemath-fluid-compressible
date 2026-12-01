//! C ABI for compressible flow, with status codes and a calling-thread error record.
use core::{cell::Cell, ffi::c_char, panic::AssertUnwindSafe};
use ricemath_fluid_compressible::{self as math, Error, Regime, ShockBranch};
use std::panic::catch_unwind;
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
/// C error record: initially all zero, then status is set. `InvalidInput` fills name
/// and reason; `NoValue` and `NoConvergence` fill reason. Text is cut at 27 or 95
/// bytes respectively and ends with a zero byte. Size 128; offsets 0, 4, 32.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCompError {
    /// Status code.
    pub status: i32,
    /// NUL-terminated argument name.
    pub name: [c_char; 28],
    /// NUL-terminated explanation.
    pub reason: [c_char; 96],
}
const ZERO: RmCompError = RmCompError {
    status: 0,
    name: [0; 28],
    reason: [0; 96],
};
std::thread_local! { static LAST: Cell<RmCompError> = const { Cell::new(ZERO) }; }
/// Maps a core error to a stable C status code.
#[must_use]
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => RM_COMP_INVALID_INPUT,
        Error::NoValue { .. } => RM_COMP_NO_VALUE,
        Error::NoConvergence { .. } => RM_COMP_NO_CONVERGENCE,
        _ => RM_COMP_UNKNOWN_ERROR,
    }
}
/// Copies a core error into a zero-filled, bounded C record.
#[must_use]
pub fn error_record(e: &Error) -> RmCompError {
    let mut record = RmCompError {
        status: error_status(e),
        ..ZERO
    };
    let (name, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    for (dst, src) in record.name.iter_mut().take(27).zip(name.bytes()) {
        *dst = c_char::from_ne_bytes([src]);
    }
    for (dst, src) in record.reason.iter_mut().take(95).zip(reason.bytes()) {
        *dst = c_char::from_ne_bytes([src]);
    }
    record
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
fn invoke<T, A>(
    null: bool,
    validate: impl FnOnce() -> Result<A, Error>,
    call: impl FnOnce(A) -> Result<T, Error>,
    write: impl FnOnce(T),
) -> i32 {
    let record = if null {
        let mut r = RmCompError {
            status: RM_COMP_NULL_POINTER,
            ..ZERO
        };
        for (dst, src) in r.name.iter_mut().zip(*b"out") {
            *dst = c_char::from_ne_bytes([src]);
        }
        r
    } else {
        match validate() {
            Err(e) => error_record(&e),
            Ok(args) => match catch_unwind(AssertUnwindSafe(|| call(args))) {
                Ok(Ok(value)) => {
                    write(value);
                    ZERO
                }
                Ok(Err(e)) => error_record(&e),
                Err(_) => RmCompError {
                    status: RM_COMP_PANIC,
                    ..ZERO
                },
            },
        }
    };
    LAST.set(record);
    record.status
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $float,)+ $code: i32, out: *mut $float) -> i32 {
            invoke(out.is_null(), || $convert($code).ok_or(Error::InvalidInput {
                name: stringify!($code), reason: $reason,
            }), |code| math::$module::$core($($arg,)+ code), |value| {
                // SAFETY: invoke checked non-null; the caller guarantees valid exclusive storage.
                unsafe { *out = value; }
            })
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $float,)+ out: *mut $float) -> i32 {
            invoke(out.is_null(), || Ok(()), |()| math::$module::$core($($arg),+), |value| {
                // SAFETY: invoke checked non-null; the caller guarantees valid exclusive storage.
                unsafe { *out = value; }
            })
        }
    };
    (@one $name:ident, $float:ty, $module:ident::$core:ident, $arg:ident$(, $code:ident => $convert:ident, $reason:literal)?) => {
        #[doc = concat!("C interface to `", stringify!($core), "`. Writes out only on success.")]
        /// # Safety
        /// A non-null out must point to an aligned, writable value with exclusive access.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(gamma: $float, $arg: $float, $($code: i32,)? out: *mut $float) -> i32 {
            invoke(out.is_null(), || Ok(($($convert($code).ok_or(Error::InvalidInput { name: stringify!($code), reason: $reason })?,)?)),
                |($($code,)?)| math::$module::$core(gamma, $arg $(, $code)?),
                |value| {
                    // SAFETY: invoke checked non-null; the caller guarantees valid exclusive storage.
                    unsafe { *out = value; }
                })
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
/// Copies the calling thread's error without changing it, including for null out.
/// # Safety
/// A non-null out must point to an aligned, writable record with exclusive access.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_comp_last_error(out: *mut RmCompError) -> i32 {
    if out.is_null() {
        return RM_COMP_NULL_POINTER;
    }
    // SAFETY: out is non-null and the caller guarantees valid exclusive storage.
    unsafe {
        *out = LAST.get();
    }
    RM_COMP_OK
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
    use core::mem::offset_of;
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
    fn last() -> RmCompError {
        let mut record = ZERO;
        // SAFETY: record is writable and correctly aligned.
        let status = unsafe { rm_comp_last_error(&raw mut record) };
        assert_eq!(status, RM_COMP_OK);
        record
    }
    fn ch(byte: u8) -> c_char {
        c_char::from_ne_bytes([byte])
    }
    fn assert_success<B: Copy + PartialEq + core::fmt::Debug>(status: i32, got: B, want: B) {
        assert_eq!(status, RM_COMP_OK);
        assert_eq!(got, want);
        assert_eq!(last(), ZERO);
    }
    fn assert_failure(status: i32, want: RmCompError) {
        assert_eq!(status, want.status);
        assert_eq!(last(), want);
    }
    macro_rules! parity {
        ($ty:ty, $export:ident, $core:ident, $input:expr $(, $code:expr, $regime:expr)?) => {{
            let mut out: $ty = -123.0;
            let gamma: $ty = 1.4;
            let input: $ty = $input;
            let expected = $core(gamma, input $(, $regime)?).unwrap();
            // SAFETY: out is writable and correctly aligned.
            let status = unsafe { $export(gamma, input, $($code,)? &mut out) };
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
                let status = unsafe { $pressure(bad_gamma, mach, &mut out) };
                let error = isentropic_pressure_ratio(bad_gamma, mach).unwrap_err();
                assert_eq!(status, RM_COMP_INVALID_INPUT);
                assert_failure(status, error_record(&error));
                assert_eq!(&last().name[..6], &b"gamma\0".map(ch));
                assert_eq!(out.to_bits(), untouched);
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $temperature(gamma, low, &mut out) };
                let error = isentropic_mach_from_temperature_ratio(gamma, low).unwrap_err();
                assert_eq!(status, RM_COMP_NO_VALUE);
                assert_failure(status, error_record(&error));
                assert_eq!(out.to_bits(), untouched);
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $area(bad_gamma, ratio, 2, &mut out) };
                let error = Error::InvalidInput {
                    name: "regime",
                    reason: "must be 0 (subsonic) or 1 (supersonic)",
                };
                assert_failure(status, error_record(&error));
                // SAFETY: a null out pointer is explicitly supported.
                let status = unsafe { $area(bad_gamma, ratio, 2, core::ptr::null_mut()) };
                assert_eq!(status, RM_COMP_NULL_POINTER);
                let record = last();
                assert_eq!(record.status, RM_COMP_NULL_POINTER);
                assert_eq!(&record.name[..4], &b"out\0".map(ch));
                assert_eq!(record.reason, [0; 96]);
                // SAFETY: a null out pointer is explicitly supported.
                let status = unsafe { rm_comp_last_error(core::ptr::null_mut()) };
                assert_failure(status, record);
                assert_eq!(out.to_bits(), untouched);
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $pressure(gamma, mach, &mut out) };
                assert_eq!(status, RM_COMP_OK);
                assert_eq!(last(), ZERO);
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
            let status = unsafe { $export($($input,)+ &mut out) };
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
                let status = unsafe { $rayleigh(3.0, 0.0, &mut out) };
                assert_success(status, out.to_bits(), <$ty>::to_bits(4.0));
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $fanno(1.4, 1.0, &mut out) };
                assert_success(status, out.to_bits(), <$ty>::to_bits(0.0));
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $fan(1.4, 1.0, 0.0, &mut out) };
                assert_success(status, out.to_bits(), <$ty>::to_bits(1.0));

                out = -123.0;
                let untouched = out.to_bits();
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $shock(1.4, 0.5, &mut out) };
                let error = math::normal_shock::normal_shock_mach::<$ty>(1.4, 0.5).unwrap_err();
                assert_eq!(status, RM_COMP_INVALID_INPUT);
                assert_failure(status, error_record(&error));
                assert_eq!(&last().name[..5], &b"mach\0".map(ch));
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $deflection(1.4, 2.0, 0.3, &mut out) };
                let error =
                    math::oblique::oblique_shock_deflection::<$ty>(1.4, 2.0, 0.3).unwrap_err();
                assert_failure(error_status(&error), error_record(&error));
                assert_eq!(status, error_status(&error));
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $inverse(1.4, 3.0, &mut out) };
                let error = math::prandtl_meyer::prandtl_meyer_mach::<$ty>(1.4, 3.0).unwrap_err();
                assert_failure(error_status(&error), error_record(&error));
                assert_eq!(status, error_status(&error));
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $angle(0.5, &mut out) };
                assert_eq!(status, RM_COMP_INVALID_INPUT);
                assert_eq!(&last().name[..5], &b"mach\0".map(ch));
                assert_eq!(out.to_bits(), untouched);

                let null_check = |status: i32| {
                    assert_eq!(status, RM_COMP_NULL_POINTER);
                    assert_eq!(&last().name[..4], &b"out\0".map(ch));
                };
                // SAFETY: a null out pointer is explicitly supported.
                null_check(unsafe { $max(1.4, core::ptr::null_mut()) });
                // SAFETY: a null out pointer is explicitly supported.
                null_check(unsafe { $shock(1.4, 2.0, core::ptr::null_mut()) });
                // SAFETY: a null out pointer is explicitly supported.
                null_check(unsafe { $fan(1.4, 2.0, 0.1, core::ptr::null_mut()) });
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
                    let status = unsafe { $export(gamma, input, $($code,)? &mut out) };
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
                    let status = unsafe { $wave(1.4, 2.0, 0.2, code, &mut angles[i]) };
                    assert_success(status, angles[i].to_bits(), expected.to_bits());
                    let theta = math::oblique::oblique_shock_deflection::<$ty>(1.4, 2.0, angles[i])
                        .unwrap();
                    let expected = math::oblique_wave::oblique_shock_wave_angle::<$ty>(
                        1.4, 2.0, theta, branch,
                    )
                    .unwrap();
                    // SAFETY: the indexed output is writable and correctly aligned.
                    let status = unsafe {
                        $wave(1.4, 2.0, theta, i32::try_from(i).unwrap(), &mut angles[i])
                    };
                    assert_success(status, angles[i].to_bits(), expected.to_bits());
                }
                assert!(angles[0] < angles[1]);
            }
            #[test]
            fn $test() {
                let mut out: $ty = -123.0;
                let untouched = out.to_bits();
                let check = |status: i32, error: Error, out: $ty| {
                    assert_eq!(status, error_status(&error));
                    assert_failure(status, error_record(&error));
                    assert_eq!(out.to_bits(), untouched);
                };
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $wave(1.4, 2.0, 1.0, 0, &mut out) };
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
                );
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $pressure(1.4, 0.5, &mut out) };
                check(
                    status,
                    math::normal_shock_inverse::normal_shock_mach_from_pressure_ratio::<$ty>(
                        1.4, 0.5,
                    )
                    .unwrap_err(),
                    out,
                );
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $friction(0.5, 0.0, 2, &mut out) };
                check(
                    status,
                    Error::InvalidInput {
                        name: "regime",
                        reason: "must be 0 (subsonic) or 1 (supersonic)",
                    },
                    out,
                );
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $wave(0.5, 2.0, 0.2, -1, &mut out) };
                check(
                    status,
                    Error::InvalidInput {
                        name: "branch",
                        reason: "must be 0 (weak) or 1 (strong)",
                    },
                    out,
                );
                // SAFETY: out is writable and correctly aligned.
                let status = unsafe { $friction(0.5, 0.0, 0, &mut out) };
                check(
                    status,
                    math::fanno_inverse::fanno_mach_from_friction_parameter::<$ty>(
                        0.5,
                        0.0,
                        Regime::Subsonic,
                    )
                    .unwrap_err(),
                    out,
                );
                assert_eq!(&last().name[..6], &b"gamma\0".map(ch));
                // SAFETY: null output pointers are explicitly supported.
                let status = unsafe { $friction(0.5, 0.0, 2, core::ptr::null_mut()) };
                assert_failure(
                    status,
                    RmCompError {
                        status: RM_COMP_NULL_POINTER,
                        name: error_record(&Error::InvalidInput {
                            name: "out",
                            reason: "",
                        })
                        .name,
                        ..ZERO
                    },
                );
                // SAFETY: null output pointers are explicitly supported.
                let status = unsafe { $wave(0.5, 2.0, 0.2, -1, core::ptr::null_mut()) };
                assert_eq!(status, RM_COMP_NULL_POINTER);
                assert_eq!(&last().name[..4], &b"out\0".map(ch));
                assert_eq!(out.to_bits(), untouched);
            }
        };
    }
    inverse_contracts! { inverse_contracts_f64, inverse_wave_bits_f64, f64, rm_comp_oblique_shock_wave_angle, rm_comp_normal_shock_mach_from_pressure_ratio, rm_comp_fanno_mach_from_friction_parameter }
    inverse_contracts! { inverse_contracts_f32, inverse_wave_bits_f32, f32, rm_comp_oblique_shock_wave_angle_f32, rm_comp_normal_shock_mach_from_pressure_ratio_f32, rm_comp_fanno_mach_from_friction_parameter_f32 }
    #[test]
    fn bounded_records_and_panic() {
        let e = Error::InvalidInput {
            name: "abcdefghijklmnopqrstuvwxyz0123456789",
            reason: concat!(
                "01234567890123456789012345678901234567890123456789",
                "01234567890123456789012345678901234567890123456789"
            ),
        };
        let r = error_record(&e);
        assert_eq!(r.status, RM_COMP_INVALID_INPUT);
        assert_eq!(r.name[26], ch(b'0'));
        assert_eq!(r.name[27], 0);
        assert_eq!(r.reason[94], ch(b'4'));
        assert_eq!(r.reason[95], 0);
        let r = error_record(&Error::NoConvergence { reason: "r" });
        assert_eq!(r.status, RM_COMP_NO_CONVERGENCE);
        assert_eq!(r.name, [0; 28]);
        assert_eq!(&r.reason[1..], &[0; 95]);
        assert_eq!(r.reason[0], ch(b'r'));
        let status = invoke(
            false,
            || Ok(()),
            |()| -> Result<(), Error> { panic!("test") },
            |()| panic!("must not write"),
        );
        assert_eq!(status, RM_COMP_PANIC);
        let want = RmCompError {
            status: RM_COMP_PANIC,
            ..ZERO
        };
        assert_failure(status, want);
    }
    #[test]
    fn codes_version_and_layout() {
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
        assert_eq!(size_of::<RmCompError>(), 128);
        assert_eq!(offset_of!(RmCompError, status), 0);
        assert_eq!(offset_of!(RmCompError, name), 4);
        assert_eq!(offset_of!(RmCompError, reason), 32);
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
                    assert_eq!($pressure(1.0, 2.0, &mut value), 257);
                    assert_eq!(value, -123.0);
                    assert_eq!($pressure(1.4, -1.0, &mut value), 513);
                    assert_eq!(value, -123.0);
                    assert_eq!($pressure(1.4, 2.0, core::ptr::null_mut()), 772);
                    assert_eq!($area(1.4, 2.0, 9, &mut value), 769);
                    assert_eq!(value, -123.0);
                    assert_eq!($wave(1.4, 2.0, 0.1, 9, &mut value), 1025);
                    assert_eq!(value, -123.0);
                    assert_eq!($angle(2.0, core::ptr::null_mut()), 516);
                }
            }
        };
    }
    codes!(codes_f64, f64, rm_comp_isentropic_pressure_ratio, rm_comp_isentropic_mach_from_area_ratio, rm_comp_oblique_shock_wave_angle, rm_comp_mach_angle);
    codes!(codes_f32, f32, rm_comp_isentropic_pressure_ratio_f32, rm_comp_isentropic_mach_from_area_ratio_f32, rm_comp_oblique_shock_wave_angle_f32, rm_comp_mach_angle_f32);
    #[test]
    fn decode_kinds() {
        assert_eq!(rm_comp_error_kind(513), 1);
        for (kind, name) in (0..=6).zip([c"ok", c"invalid_input", c"no_value", c"no_convergence", c"null_pointer", c"panic", c"unknown_error"]) {
            // SAFETY: names are static NUL-terminated strings.
            unsafe {
                assert_eq!(std::ffi::CStr::from_ptr(rm_comp_error_kind_name(kind)), name);
                assert_eq!(std::ffi::CStr::from_ptr(rm_comp_error_kind_name(kind + 256)), name);
            }
        }
        // SAFETY: name is a static NUL-terminated string.
        assert_eq!(unsafe { std::ffi::CStr::from_ptr(rm_comp_error_kind_name(99)) }, c"unknown");
    }
}

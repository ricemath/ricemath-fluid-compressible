//! `WebAssembly` module for compressible flow: a plain C ABI, no import, one numbered call export
//! for `f64` and one for `f32` that serve all 50 functions.
//!
//! One instance is for one thread. A Rust panic is a trap (`WebAssembly.RuntimeError`).
use core::{
    cell::RefCell,
    ffi::{CStr, c_char},
};
use ricemath_fluid_compressible::{self as math, Error, Float, Regime, ShockBranch};
use ricemath_fluid_compressible_capi::{branch_from_code, error_status, regime_from_code};
pub mod nozzle_pipeline;
pub mod pipe;
pub mod uncertain;
pub mod x28;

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
/// Copies a core error into a zero-filled, bounded C record.
#[must_use]
pub fn error_record(e: &Error) -> RmCompError {
    let mut record = RmCompError {
        status: error_status(e),
        name: [0; 28],
        reason: [0; 96],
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

/// Status code of a bad call: unknown number, wrong argument count or bad branch code.
pub const RM_COMP_WASM_BAD_CALL: i32 = 100;

/// The function names; the index is the function number.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 50] = [
    c"expansion_fan_mach", c"fanno_density_ratio", c"fanno_friction_parameter",
    c"fanno_mach_from_friction_parameter", c"fanno_mach_from_pressure_ratio",
    c"fanno_mach_from_temperature_ratio", c"fanno_mach_from_total_pressure_ratio",
    c"fanno_pressure_ratio", c"fanno_temperature_ratio", c"fanno_total_pressure_ratio",
    c"fanno_velocity_ratio", c"isentropic_area_ratio", c"isentropic_density_ratio",
    c"isentropic_mach_from_area_ratio", c"isentropic_mach_from_density_ratio",
    c"isentropic_mach_from_pressure_ratio", c"isentropic_mach_from_temperature_ratio",
    c"isentropic_pressure_ratio", c"isentropic_temperature_ratio", c"mach_angle",
    c"normal_shock_density_ratio", c"normal_shock_mach", c"normal_shock_mach_from_density_ratio",
    c"normal_shock_mach_from_downstream_mach", c"normal_shock_mach_from_pressure_ratio",
    c"normal_shock_mach_from_temperature_ratio", c"normal_shock_mach_from_total_pressure_ratio",
    c"normal_shock_pitot_ratio", c"normal_shock_pressure_ratio",
    c"normal_shock_temperature_ratio", c"normal_shock_total_pressure_ratio",
    c"oblique_shock_deflection", c"oblique_shock_downstream_mach",
    c"oblique_shock_max_deflection", c"oblique_shock_max_deflection_wave_angle",
    c"oblique_shock_sonic_deflection", c"oblique_shock_sonic_wave_angle",
    c"oblique_shock_wave_angle", c"prandtl_meyer_angle", c"prandtl_meyer_mach",
    c"prandtl_meyer_max_angle", c"rayleigh_density_ratio", c"rayleigh_mach_from_pressure_ratio",
    c"rayleigh_mach_from_total_pressure_ratio", c"rayleigh_mach_from_total_temperature_ratio",
    c"rayleigh_pressure_ratio", c"rayleigh_temperature_ratio", c"rayleigh_total_pressure_ratio",
    c"rayleigh_total_temperature_ratio", c"rayleigh_velocity_ratio",
];

/// Argument count and branch kind (0 none, 1 regime, 2 shock branch) of each function.
#[rustfmt::skip]
const SHAPE: [(u32, u32); 50] = [
    (3, 0), (2, 0), (2, 0), (2, 1), (2, 0), (2, 0), (2, 1), (2, 0), (2, 0), (2, 0),
    (2, 0), (2, 0), (2, 0), (2, 1), (2, 0), (2, 0), (2, 0), (2, 0), (2, 0), (1, 0),
    (2, 0), (2, 0), (2, 0), (2, 0), (2, 0), (2, 0), (2, 0), (2, 0), (2, 0), (2, 0),
    (2, 0), (3, 0), (3, 0), (2, 0), (2, 0), (2, 0), (2, 0), (3, 2), (2, 0), (2, 0),
    (1, 0), (2, 0), (2, 0), (2, 1), (2, 1), (2, 0), (2, 0), (2, 0), (2, 0), (2, 0),
];

#[rustfmt::skip]
mod core_part {
    use super::{math, Error, SHAPE, Float, regime_from_code, Regime, branch_from_code, ShockBranch, RmCompError, RefCell, error_record, RM_COMP_WASM_BAD_CALL, CStr, FUNCTION_NAMES};
/// A failed call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    /// The call itself is wrong (the text says why).
    BadCall(&'static str),
    /// The core function returned an error.
    Core(Error),
}
/// The argument count of a function, or `None` for an unknown number.
#[must_use]
pub fn arity(function: u32) -> Option<u32> { SHAPE.get(usize::try_from(function).ok()?).map(|s| s.0) }
/// The branch kind of a function (0 none, 1 regime, 2 shock branch), or `None`.
#[must_use]
pub fn branch_kind(function: u32) -> Option<u32> { SHAPE.get(usize::try_from(function).ok()?).map(|s| s.1) }
/// Calls the core function with this number. `args` are in the order of the fixture: `gamma`
/// (not for `mach_angle`), then `a1`, then `a2`.
///
/// # Errors
/// [`Fault::BadCall`] for a bad number, argument count or branch code; [`Fault::Core`] for a core error.
pub fn call<T: Float>(function: u32, branch: i32, args: &[f64]) -> Result<f64, Fault> {
    use math::{fanno as f, fanno_inverse as fi, isentropic as i, isentropic_inverse as ii, normal_shock as n};
    use math::{normal_shock_inverse as ni, oblique as o, oblique_wave as ow, prandtl_meyer as p};
    use math::{rayleigh as y, rayleigh_inverse as yi};
    let want = arity(function).ok_or(Fault::BadCall("unknown function number"))?;
    if u32::try_from(args.len()) != Ok(want) {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let kind = branch_kind(function).unwrap_or(0);
    let regime = regime_from_code(branch).unwrap_or(Regime::Subsonic);
    let shock = branch_from_code(branch).unwrap_or(ShockBranch::Weak);
    if kind != 0 && !(0..=1).contains(&branch) {
        return Err(Fault::BadCall("branch code must be 0 or 1"));
    }
    let mut v = [T::from_f64(0.0); 3];
    for (d, s) in v.iter_mut().zip(args) {
        *d = T::from_f64(*s);
    }
    let [v0, v1, v2] = v;
    let res = match function {
        0 => p::expansion_fan_mach(v0, v1, v2), 1 => f::fanno_density_ratio(v0, v1),
        2 => f::fanno_friction_parameter(v0, v1), 3 => fi::fanno_mach_from_friction_parameter(v0, v1, regime),
        4 => fi::fanno_mach_from_pressure_ratio(v0, v1), 5 => fi::fanno_mach_from_temperature_ratio(v0, v1),
        6 => fi::fanno_mach_from_total_pressure_ratio(v0, v1, regime), 7 => f::fanno_pressure_ratio(v0, v1),
        8 => f::fanno_temperature_ratio(v0, v1), 9 => f::fanno_total_pressure_ratio(v0, v1),
        10 => f::fanno_velocity_ratio(v0, v1), 11 => i::isentropic_area_ratio(v0, v1),
        12 => i::isentropic_density_ratio(v0, v1), 13 => ii::isentropic_mach_from_area_ratio(v0, v1, regime),
        14 => ii::isentropic_mach_from_density_ratio(v0, v1), 15 => ii::isentropic_mach_from_pressure_ratio(v0, v1),
        16 => ii::isentropic_mach_from_temperature_ratio(v0, v1), 17 => i::isentropic_pressure_ratio(v0, v1),
        18 => i::isentropic_temperature_ratio(v0, v1), 19 => p::mach_angle(v0),
        20 => n::normal_shock_density_ratio(v0, v1), 21 => n::normal_shock_mach(v0, v1),
        22 => ni::normal_shock_mach_from_density_ratio(v0, v1),
        23 => ni::normal_shock_mach_from_downstream_mach(v0, v1),
        24 => ni::normal_shock_mach_from_pressure_ratio(v0, v1),
        25 => ni::normal_shock_mach_from_temperature_ratio(v0, v1),
        26 => ni::normal_shock_mach_from_total_pressure_ratio(v0, v1), 27 => n::normal_shock_pitot_ratio(v0, v1),
        28 => n::normal_shock_pressure_ratio(v0, v1), 29 => n::normal_shock_temperature_ratio(v0, v1),
        30 => n::normal_shock_total_pressure_ratio(v0, v1), 31 => o::oblique_shock_deflection(v0, v1, v2),
        32 => o::oblique_shock_downstream_mach(v0, v1, v2), 33 => o::oblique_shock_max_deflection(v0, v1),
        34 => o::oblique_shock_max_deflection_wave_angle(v0, v1), 35 => o::oblique_shock_sonic_deflection(v0, v1),
        36 => o::oblique_shock_sonic_wave_angle(v0, v1), 37 => ow::oblique_shock_wave_angle(v0, v1, v2, shock),
        38 => p::prandtl_meyer_angle(v0, v1), 39 => p::prandtl_meyer_mach(v0, v1),
        40 => p::prandtl_meyer_max_angle(v0), 41 => y::rayleigh_density_ratio(v0, v1),
        42 => yi::rayleigh_mach_from_pressure_ratio(v0, v1),
        43 => yi::rayleigh_mach_from_total_pressure_ratio(v0, v1, regime),
        44 => yi::rayleigh_mach_from_total_temperature_ratio(v0, v1, regime),
        45 => y::rayleigh_pressure_ratio(v0, v1), 46 => y::rayleigh_temperature_ratio(v0, v1),
        47 => y::rayleigh_total_pressure_ratio(v0, v1), 48 => y::rayleigh_total_temperature_ratio(v0, v1),
        49 => y::rayleigh_velocity_ratio(v0, v1),
        _ => return Err(Fault::BadCall("unknown function number")),
    };
    res.map(Float::to_f64).map_err(Fault::Core)
}
#[repr(C)]
struct State { record: RmCompError, results: [f64; 6] }
const ZERO: RmCompError = RmCompError { status: 0, name: [0; 28], reason: [0; 96] };
std::thread_local! { static LAST: RefCell<State> = const { RefCell::new(State { record: ZERO, results: [f64::NAN; 6] }) }; }
fn run<T: Float>(function: u32, branch: i32, args: &[f64]) -> i32 {
    let (record, result) = match call::<T>(function, branch, args) {
        Ok(value) => (ZERO, value),
        Err(Fault::Core(e)) => (error_record(&e), f64::NAN),
        Err(Fault::BadCall(text)) => {
            let mut r = error_record(&Error::NoValue { reason: text });
            r.status = RM_COMP_WASM_BAD_CALL;
            (r, f64::NAN)
        }
    };
    store(record, [result, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN])
}
pub(super) fn store(record: RmCompError, results: [f64; 6]) -> i32 { LAST.with(|s| *s.borrow_mut() = State { record, results }); record.status }
/// Result `index` of the last X28 call; NaN after a failure and past the last result.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_x28_result(index: u32) -> f64 { LAST.with(|s| usize::try_from(index).ok().and_then(|i| s.borrow().results.get(i).copied()).unwrap_or(f64::NAN)) }
fn address<P>(p: *const P) -> u32 { u32::try_from(p.addr()).unwrap_or(0) }
fn status_text(status: i32) -> &'static CStr {
    match status {
        RM_COMP_WASM_BAD_CALL => c"bad_call",
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"no_convergence",
        4 => c"null_pointer",
        5 => c"panic",
        6 => c"unknown_error",
        _ => c"unknown",
    }
}
static VERSION: [u8; math::VERSION.len() + 1] = const {
    let mut bytes = [0; math::VERSION.len() + 1];
    let mut source = math::VERSION.as_bytes();
    let mut target: &mut [u8] = &mut bytes;
    while let ([byte, source_rest @ ..], [slot, target_rest @ ..]) = (source, target) {
        *slot = *byte; source = source_rest; target = target_rest;
    }
    bytes
};
fn version_text() -> &'static CStr { CStr::from_bytes_with_nul(&VERSION).unwrap_or(c"") }
fn run_count<T: Float>(function: u32, branch: i32, count: u32, a: [f64; 3]) -> i32 { run::<T>(function, branch, a.get(..usize::try_from(count).unwrap_or(4)).unwrap_or(&[0.0; 4])) }
/// Calls function number `function` in `f64` on the first `count` of `a0`, `a1`, `a2`. Returns
/// the status; the value is in `rm_comp_wasm_result`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_call(function: u32, branch: i32, count: u32, a0: f64, a1: f64, a2: f64) -> i32 { run_count::<f64>(function, branch, count, [a0, a1, a2]) }
/// The same as `rm_comp_wasm_call`, computed in `f32`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_call_f32(function: u32, branch: i32, count: u32, a0: f64, a1: f64, a2: f64) -> i32 { run_count::<f32>(function, branch, count, [a0, a1, a2]) }
/// The result of the last call (NaN after a failure).
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_result() -> f64 { LAST.with(|s| s.borrow().results[0]) }
/// The address of the error record (size 128) of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_error_ptr() -> u32 { LAST.with(|s| address(s.as_ptr())) }
/// The number of functions (50).
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_function_count() -> u32 { 50 }
/// The address of the NUL-terminated name of a function, 0 above 49.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |n| address(n.as_ptr()))
}
/// The argument count of a function, 0 above 49.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_function_arity(function: u32) -> u32 { arity(function).unwrap_or(0) }
/// The branch kind of a function (0 none, 1 regime, 2 shock branch), 0 above 49.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_function_branch(function: u32) -> u32 { branch_kind(function).unwrap_or(0) }
/// The address of the NUL-terminated name of a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_status_name(status: i32) -> u32 { address(status_text(status).as_ptr()) }
/// The address of the NUL-terminated core version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_version() -> u32 { address(version_text().as_ptr()) }
#[cfg(test)]
mod tests {
    use super::*;
    use math::{fanno_inverse::fanno_mach_from_friction_parameter as ffp, isentropic::isentropic_pressure_ratio as ipr};
    use math::{isentropic_inverse::isentropic_mach_from_area_ratio, normal_shock::normal_shock_mach};
    use math::{oblique_wave::oblique_shock_wave_angle, prandtl_meyer::{mach_angle, prandtl_meyer_max_angle}};
    use ricemath_fluid_compressible_capi::error_status;
    fn last() -> RmCompError { LAST.with(|s| s.borrow().record) }
    fn num(name: &str) -> u32 {
        u32::try_from(FUNCTION_NAMES.iter().position(|c| c.to_str() == Ok(name)).unwrap()).unwrap()
    }
    fn replay<T: Float>(text: &str, eps: f64) {
        let t: Vec<Vec<&str>> = text.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect()).collect();
        let col = |n: &str| t[0].iter().position(|c| *c == n).unwrap();
        let (f, e, b, o) = (col("function"), col("error"), col("branch"), col("o"));
        for (number, name) in FUNCTION_NAMES.iter().enumerate() {
            let name = name.to_str().unwrap();
            let r = t[1..].iter().find(|r| r[f] == name && r[e] == "-").unwrap();
            let args: Vec<f64> = ["gamma", "a1", "a2"].iter().map(|c| r[col(c)]).filter(|v| *v != "-").map(|v| v.parse().unwrap()).collect();
            let number = u32::try_from(number).unwrap();
            assert_eq!(arity(number), u32::try_from(args.len()).ok(), "{name}");
            let want: f64 = r[o].parse().unwrap();
            let got = call::<T>(number, i32::from(r[b] == "supersonic" || r[b] == "strong"), &args).unwrap();
            let bound = r[col("k")].parse::<f64>().unwrap() * eps * r[col("scale")].parse::<f64>().unwrap();
            assert!((got - want).abs() <= bound, "{name}: {got} {want}");
        }
    }
    #[test]
    fn first_value_rows_f64() { replay::<f64>(include_str!("../../tests/fixtures/values.tsv"), 2f64.powi(-52)); }
    #[test]
    fn first_value_rows_f32() { replay::<f32>(include_str!("../../tests/fixtures/values_f32.tsv"), 2f64.powi(-23)); }
    #[test]
    fn core_bits() {
        let c = |n: &str, br: i32, a: &[f64]| call::<f64>(num(n), br, a).unwrap().to_bits();
        let g = 1.4;
        assert_eq!(c("isentropic_pressure_ratio", 0, &[g, 2.0]), ipr(g, 2.0).unwrap().to_bits());
        assert_eq!(call::<f32>(num("isentropic_pressure_ratio"), 0, &[g, 2.0]).unwrap().to_bits(), f64::from(ipr(1.4f32, 2.0).unwrap()).to_bits());
        assert_eq!(c("normal_shock_mach", 0, &[g, 2.0]), normal_shock_mach(g, 2.0).unwrap().to_bits());
        assert_eq!(c("fanno_mach_from_friction_parameter", 1, &[g, 0.5]), ffp(g, 0.5, Regime::Supersonic).unwrap().to_bits());
        assert_eq!(c("oblique_shock_wave_angle", 0, &[g, 2.0, 0.1]), oblique_shock_wave_angle(g, 2.0, 0.1, ShockBranch::Weak).unwrap().to_bits());
        assert_eq!(c("prandtl_meyer_max_angle", 0, &[g]), prandtl_meyer_max_angle(g).unwrap().to_bits());
        assert_eq!(c("mach_angle", 0, &[2.0]), mach_angle(2.0_f64).unwrap().to_bits());
        assert_eq!(call::<f32>(num("mach_angle"), 0, &[2.0]).unwrap().to_bits(), f64::from(mach_angle(2.0f32).unwrap()).to_bits());
    }
    #[test]
    fn core_error_and_bad_calls() {
        let e = ipr(1.0, 2.0).unwrap_err();
        assert_eq!(run::<f64>(17, 0, &[1.0, 2.0]), 1);
        assert_eq!(last(), error_record(&e));
        assert!(last().name[..6].iter().zip(b"gamma\0").all(|(c, b)| c.to_ne_bytes()[0] == *b));
        assert!(rm_comp_wasm_result().is_nan());
        assert_eq!(run::<f64>(50, 0, &[1.4, 2.0]), 100);
        assert_eq!(run::<f64>(17, 0, &[1.4]), 100);
        assert_eq!(rm_comp_wasm_call(17, 0, 4, 1.4, 2.0, 0.0), 100);
        assert!(rm_comp_wasm_result().is_nan());
        assert_eq!(rm_comp_wasm_call(13, 2, 2, 1.4, 1.6875, 0.0), 100);
        assert_eq!(last().status, 100);
        assert_eq!(rm_comp_wasm_call(13, 1, 2, 1.4, 1.6875, 0.0), 0);
        assert_eq!(rm_comp_wasm_result().to_bits(), isentropic_mach_from_area_ratio(1.4_f64, 1.6875, Regime::Supersonic).unwrap().to_bits());
        assert_eq!(last(), ZERO);
    }
    #[test]
    fn record_layout_and_bounded_text() {
        use core::ffi::c_char;
        assert_eq!(size_of::<RmCompError>(), 128);
        assert_eq!(core::mem::offset_of!(RmCompError, status), 0);
        assert_eq!(core::mem::offset_of!(RmCompError, name), 4);
        assert_eq!(core::mem::offset_of!(RmCompError, reason), 32);
        let record = error_record(&Error::InvalidInput {
            name: "abcdefghijklmnopqrstuvwxyz0123456789",
            reason: concat!("01234567890123456789012345678901234567890123456789",
                            "01234567890123456789012345678901234567890123456789"),
        });
        assert_eq!(record.status, 1);
        assert_eq!(record.name[26], c_char::from_ne_bytes(*b"0"));
        assert_eq!(record.name[27], 0);
        assert_eq!(record.reason[94], c_char::from_ne_bytes(*b"4"));
        assert_eq!(record.reason[95], 0);
        for error in [Error::NoValue { reason: "r" }, Error::NoConvergence { reason: "r" }] {
            let record = error_record(&error);
            assert_eq!(record.status, error_status(&error));
            assert_eq!(record.name, [0; 28]);
            assert_eq!(record.reason[0], c_char::from_ne_bytes(*b"r"));
            assert_eq!(&record.reason[1..], &[0; 95]);
        }
    }
    #[test]
    fn names_and_texts() {
        let plan = include_str!("../../tests/fixtures.rs").split("const PLAN").nth(1).unwrap().split("];").next().unwrap();
        let names: Vec<&str> = plan.lines().filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix("\",")).collect();
        assert_eq!(names.len(), 50);
        for (n, c) in names.iter().zip(FUNCTION_NAMES) { assert_eq!(c.to_str(), Ok(*n)); }
        assert_eq!(status_text(100), c"bad_call");
        assert_eq!(version_text().to_bytes(), math::VERSION.as_bytes());
        assert_eq!(error_status(&Error::NoValue { reason: "r" }), 2);
    }
}
}
pub use core_part::*;

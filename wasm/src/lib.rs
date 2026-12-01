//! `WebAssembly` module for compressible flow: a plain C ABI, no import, one numbered call export
//! for `f64` and one for `f32` that serve all 50 functions.
//!
//! One instance is for one thread. A Rust panic is a trap (`WebAssembly.RuntimeError`).
use core::{cell::RefCell, ffi::CStr};
use ricemath_fluid_compressible::{self as math, Error, Float, Regime, ShockBranch};
use ricemath_fluid_compressible_capi::{
    RmCompError, branch_from_code, error_record, regime_from_code,
};

/// Status code of a bad call: unknown number, wrong argument count or bad branch code.
pub const RM_COMP_WASM_BAD_CALL: i32 = 100;

/// The function names; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 50] = [
    c"expansion_fan_mach",
    c"fanno_density_ratio",
    c"fanno_friction_parameter",
    c"fanno_mach_from_friction_parameter",
    c"fanno_mach_from_pressure_ratio",
    c"fanno_mach_from_temperature_ratio",
    c"fanno_mach_from_total_pressure_ratio",
    c"fanno_pressure_ratio",
    c"fanno_temperature_ratio",
    c"fanno_total_pressure_ratio",
    c"fanno_velocity_ratio",
    c"isentropic_area_ratio",
    c"isentropic_density_ratio",
    c"isentropic_mach_from_area_ratio",
    c"isentropic_mach_from_density_ratio",
    c"isentropic_mach_from_pressure_ratio",
    c"isentropic_mach_from_temperature_ratio",
    c"isentropic_pressure_ratio",
    c"isentropic_temperature_ratio",
    c"mach_angle",
    c"normal_shock_density_ratio",
    c"normal_shock_mach",
    c"normal_shock_mach_from_density_ratio",
    c"normal_shock_mach_from_downstream_mach",
    c"normal_shock_mach_from_pressure_ratio",
    c"normal_shock_mach_from_temperature_ratio",
    c"normal_shock_mach_from_total_pressure_ratio",
    c"normal_shock_pitot_ratio",
    c"normal_shock_pressure_ratio",
    c"normal_shock_temperature_ratio",
    c"normal_shock_total_pressure_ratio",
    c"oblique_shock_deflection",
    c"oblique_shock_downstream_mach",
    c"oblique_shock_max_deflection",
    c"oblique_shock_max_deflection_wave_angle",
    c"oblique_shock_sonic_deflection",
    c"oblique_shock_sonic_wave_angle",
    c"oblique_shock_wave_angle",
    c"prandtl_meyer_angle",
    c"prandtl_meyer_mach",
    c"prandtl_meyer_max_angle",
    c"rayleigh_density_ratio",
    c"rayleigh_mach_from_pressure_ratio",
    c"rayleigh_mach_from_total_pressure_ratio",
    c"rayleigh_mach_from_total_temperature_ratio",
    c"rayleigh_pressure_ratio",
    c"rayleigh_temperature_ratio",
    c"rayleigh_total_pressure_ratio",
    c"rayleigh_total_temperature_ratio",
    c"rayleigh_velocity_ratio",
];

/// Argument count and branch kind (0 none, 1 regime, 2 shock branch) of each function.
const SHAPE: [(u32, u32); 50] = [
    (3, 0),
    (2, 0),
    (2, 0),
    (2, 1),
    (2, 0),
    (2, 0),
    (2, 1),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 1),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (1, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (3, 0),
    (3, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (3, 2),
    (2, 0),
    (2, 0),
    (1, 0),
    (2, 0),
    (2, 0),
    (2, 1),
    (2, 1),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
    (2, 0),
];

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
pub fn arity(function: u32) -> Option<u32> {
    SHAPE.get(usize::try_from(function).ok()?).map(|s| s.0)
}

/// The branch kind of a function (0 none, 1 regime, 2 shock branch), or `None`.
#[must_use]
pub fn branch_kind(function: u32) -> Option<u32> {
    SHAPE.get(usize::try_from(function).ok()?).map(|s| s.1)
}

/// Calls the core function with this number. `args` are in the order of the fixture: `gamma`
/// (not for `mach_angle`), then `a1`, then `a2`.
///
/// # Errors
/// [`Fault::BadCall`] for a bad number, argument count or branch code; [`Fault::Core`] for a core error.
pub fn call<T: Float>(function: u32, branch: i32, args: &[f64]) -> Result<f64, Fault> {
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
    let r = match function {
        0 => math::prandtl_meyer::expansion_fan_mach(v0, v1, v2),
        1 => math::fanno::fanno_density_ratio(v0, v1),
        2 => math::fanno::fanno_friction_parameter(v0, v1),
        3 => math::fanno_inverse::fanno_mach_from_friction_parameter(v0, v1, regime),
        4 => math::fanno_inverse::fanno_mach_from_pressure_ratio(v0, v1),
        5 => math::fanno_inverse::fanno_mach_from_temperature_ratio(v0, v1),
        6 => math::fanno_inverse::fanno_mach_from_total_pressure_ratio(v0, v1, regime),
        7 => math::fanno::fanno_pressure_ratio(v0, v1),
        8 => math::fanno::fanno_temperature_ratio(v0, v1),
        9 => math::fanno::fanno_total_pressure_ratio(v0, v1),
        10 => math::fanno::fanno_velocity_ratio(v0, v1),
        11 => math::isentropic::isentropic_area_ratio(v0, v1),
        12 => math::isentropic::isentropic_density_ratio(v0, v1),
        13 => math::isentropic_inverse::isentropic_mach_from_area_ratio(v0, v1, regime),
        14 => math::isentropic_inverse::isentropic_mach_from_density_ratio(v0, v1),
        15 => math::isentropic_inverse::isentropic_mach_from_pressure_ratio(v0, v1),
        16 => math::isentropic_inverse::isentropic_mach_from_temperature_ratio(v0, v1),
        17 => math::isentropic::isentropic_pressure_ratio(v0, v1),
        18 => math::isentropic::isentropic_temperature_ratio(v0, v1),
        19 => math::prandtl_meyer::mach_angle(v0),
        20 => math::normal_shock::normal_shock_density_ratio(v0, v1),
        21 => math::normal_shock::normal_shock_mach(v0, v1),
        22 => math::normal_shock_inverse::normal_shock_mach_from_density_ratio(v0, v1),
        23 => math::normal_shock_inverse::normal_shock_mach_from_downstream_mach(v0, v1),
        24 => math::normal_shock_inverse::normal_shock_mach_from_pressure_ratio(v0, v1),
        25 => math::normal_shock_inverse::normal_shock_mach_from_temperature_ratio(v0, v1),
        26 => math::normal_shock_inverse::normal_shock_mach_from_total_pressure_ratio(v0, v1),
        27 => math::normal_shock::normal_shock_pitot_ratio(v0, v1),
        28 => math::normal_shock::normal_shock_pressure_ratio(v0, v1),
        29 => math::normal_shock::normal_shock_temperature_ratio(v0, v1),
        30 => math::normal_shock::normal_shock_total_pressure_ratio(v0, v1),
        31 => math::oblique::oblique_shock_deflection(v0, v1, v2),
        32 => math::oblique::oblique_shock_downstream_mach(v0, v1, v2),
        33 => math::oblique::oblique_shock_max_deflection(v0, v1),
        34 => math::oblique::oblique_shock_max_deflection_wave_angle(v0, v1),
        35 => math::oblique::oblique_shock_sonic_deflection(v0, v1),
        36 => math::oblique::oblique_shock_sonic_wave_angle(v0, v1),
        37 => math::oblique_wave::oblique_shock_wave_angle(v0, v1, v2, shock),
        38 => math::prandtl_meyer::prandtl_meyer_angle(v0, v1),
        39 => math::prandtl_meyer::prandtl_meyer_mach(v0, v1),
        40 => math::prandtl_meyer::prandtl_meyer_max_angle(v0),
        41 => math::rayleigh::rayleigh_density_ratio(v0, v1),
        42 => math::rayleigh_inverse::rayleigh_mach_from_pressure_ratio(v0, v1),
        43 => math::rayleigh_inverse::rayleigh_mach_from_total_pressure_ratio(v0, v1, regime),
        44 => math::rayleigh_inverse::rayleigh_mach_from_total_temperature_ratio(v0, v1, regime),
        45 => math::rayleigh::rayleigh_pressure_ratio(v0, v1),
        46 => math::rayleigh::rayleigh_temperature_ratio(v0, v1),
        47 => math::rayleigh::rayleigh_total_pressure_ratio(v0, v1),
        48 => math::rayleigh::rayleigh_total_temperature_ratio(v0, v1),
        49 => math::rayleigh::rayleigh_velocity_ratio(v0, v1),
        _ => return Err(Fault::BadCall("unknown function number")),
    };
    r.map(Float::to_f64).map_err(Fault::Core)
}

#[repr(C)]
struct State {
    record: RmCompError,
    result: f64,
}

const ZERO: RmCompError = RmCompError {
    status: 0,
    name: [0; 28],
    reason: [0; 96],
};

std::thread_local! { static LAST: RefCell<State> = const { RefCell::new(State { record: ZERO, result: f64::NAN }) }; }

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
    let status = record.status;
    LAST.with(|s| *s.borrow_mut() = State { record, result });
    status
}

fn address<P>(p: *const P) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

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
    let mut i = 0;
    while i < math::VERSION.len() {
        bytes[i] = math::VERSION.as_bytes()[i];
        i += 1;
    }
    bytes
};

fn version_text() -> &'static CStr {
    CStr::from_bytes_with_nul(&VERSION).unwrap_or(c"")
}
fn run_count<T: Float>(function: u32, branch: i32, count: u32, a: [f64; 3]) -> i32 {
    let n = usize::try_from(count).unwrap_or(4);
    run::<T>(function, branch, a.get(..n).unwrap_or(&[0.0; 4]))
}

/// Calls function number `function` in `f64` on the first `count` of `a0`, `a1`, `a2`. Returns
/// the status; the value is in `rm_comp_wasm_result`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_call(
    function: u32,
    branch: i32,
    count: u32,
    a0: f64,
    a1: f64,
    a2: f64,
) -> i32 {
    run_count::<f64>(function, branch, count, [a0, a1, a2])
}

/// The same as `rm_comp_wasm_call`, computed in `f32`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_call_f32(
    function: u32,
    branch: i32,
    count: u32,
    a0: f64,
    a1: f64,
    a2: f64,
) -> i32 {
    run_count::<f32>(function, branch, count, [a0, a1, a2])
}

/// The result of the last call (NaN after a failure).
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_result() -> f64 {
    LAST.with(|s| s.borrow().result)
}

/// The address of the error record (size 128) of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_error_ptr() -> u32 {
    LAST.with(|s| address(s.as_ptr()))
}

/// The number of functions (50).
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_function_count() -> u32 {
    50
}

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
pub extern "C" fn rm_comp_wasm_function_arity(function: u32) -> u32 {
    arity(function).unwrap_or(0)
}

/// The branch kind of a function (0 none, 1 regime, 2 shock branch), 0 above 49.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_function_branch(function: u32) -> u32 {
    branch_kind(function).unwrap_or(0)
}

/// The address of the NUL-terminated name of a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_status_name(status: i32) -> u32 {
    address(status_text(status).as_ptr())
}

/// The address of the NUL-terminated core version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_version() -> u32 {
    address(version_text().as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;
    use math::{
        fanno_inverse::fanno_mach_from_friction_parameter,
        isentropic::isentropic_pressure_ratio,
        isentropic_inverse::isentropic_mach_from_area_ratio,
        normal_shock::normal_shock_mach,
        oblique_wave::oblique_shock_wave_angle,
        prandtl_meyer::{mach_angle, prandtl_meyer_max_angle},
    };
    use ricemath_fluid_compressible_capi::error_status;

    fn last() -> RmCompError {
        LAST.with(|s| s.borrow().record)
    }

    fn rows(text: &str) -> Vec<Vec<&str>> {
        text.lines()
            .filter(|l| !l.starts_with('#'))
            .map(|l| l.split('\t').collect())
            .collect()
    }

    fn replay<T: Float>(text: &str, eps: f64) {
        let t = rows(text);
        let col = |n: &str| t[0].iter().position(|c| *c == n).unwrap();
        let (f, g, b, a1, a2, e, o, s, k) = (
            col("function"),
            col("gamma"),
            col("branch"),
            col("a1"),
            col("a2"),
            col("error"),
            col("o"),
            col("scale"),
            col("k"),
        );
        for (number, name) in FUNCTION_NAMES.iter().enumerate() {
            let name = name.to_str().unwrap();
            let r = t[1..].iter().find(|r| r[f] == name && r[e] == "-").unwrap();
            let args: Vec<f64> = [g, a1, a2]
                .iter()
                .filter(|c| r[**c] != "-")
                .map(|c| r[*c].parse().unwrap())
                .collect();
            let branch = i32::from(r[b] == "supersonic" || r[b] == "strong");
            let number = u32::try_from(number).unwrap();
            assert_eq!(arity(number), u32::try_from(args.len()).ok(), "{name}");
            let want: f64 = r[o].parse().unwrap();
            let got = call::<T>(number, branch, &args).unwrap();
            let bound = r[k].parse::<f64>().unwrap() * eps * r[s].parse::<f64>().unwrap();
            assert!((got - want).abs() <= bound, "{name}: {got} {want}");
        }
    }

    #[test]
    fn first_value_rows_f64() {
        replay::<f64>(
            include_str!("../../tests/fixtures/values.tsv"),
            2f64.powi(-52),
        );
    }

    #[test]
    fn first_value_rows_f32() {
        replay::<f32>(
            include_str!("../../tests/fixtures/values_f32.tsv"),
            2f64.powi(-23),
        );
    }

    #[test]
    fn core_bits() {
        let b = |x: f64| x.to_bits();
        let w = |x: f32| f64::from(x).to_bits();
        let i = |n: &str| {
            u32::try_from(
                FUNCTION_NAMES
                    .iter()
                    .position(|c| c.to_str() == Ok(n))
                    .unwrap(),
            )
            .unwrap()
        };
        let g = 1.4;
        assert_eq!(
            b(call::<f64>(i("isentropic_pressure_ratio"), 0, &[g, 2.0]).unwrap()),
            b(isentropic_pressure_ratio(g, 2.0).unwrap())
        );
        assert_eq!(
            call::<f32>(i("isentropic_pressure_ratio"), 0, &[g, 2.0])
                .unwrap()
                .to_bits(),
            w(isentropic_pressure_ratio(1.4f32, 2.0).unwrap())
        );
        assert_eq!(
            b(call::<f64>(i("normal_shock_mach"), 0, &[g, 2.0]).unwrap()),
            b(normal_shock_mach(g, 2.0).unwrap())
        );
        assert_eq!(
            b(call::<f64>(i("fanno_mach_from_friction_parameter"), 1, &[g, 0.5]).unwrap()),
            b(fanno_mach_from_friction_parameter(g, 0.5, Regime::Supersonic).unwrap())
        );
        assert_eq!(
            b(call::<f64>(i("oblique_shock_wave_angle"), 0, &[g, 2.0, 0.1]).unwrap()),
            b(oblique_shock_wave_angle(g, 2.0, 0.1, ShockBranch::Weak).unwrap())
        );
        assert_eq!(
            b(call::<f64>(i("prandtl_meyer_max_angle"), 0, &[g]).unwrap()),
            b(prandtl_meyer_max_angle(g).unwrap())
        );
        assert_eq!(
            b(call::<f64>(i("mach_angle"), 0, &[2.0]).unwrap()),
            b(mach_angle(2.0).unwrap())
        );
        assert_eq!(
            w(mach_angle(2.0f32).unwrap()),
            call::<f32>(i("mach_angle"), 0, &[2.0]).unwrap().to_bits()
        );
    }

    #[test]
    fn core_error_and_bad_calls() {
        let e = isentropic_pressure_ratio(1.0, 2.0).unwrap_err();
        assert_eq!(run::<f64>(18 - 1, 0, &[1.0, 2.0]), 1);
        assert_eq!(last(), error_record(&e));
        assert_eq!(last().name[..6], b"gamma\0".map(|c| i8::from_ne_bytes([c])));
        assert!(rm_comp_wasm_result().is_nan());
        assert_eq!(run::<f64>(50, 0, &[1.4, 2.0]), 100);
        assert_eq!(run::<f64>(17, 0, &[1.4]), 100);
        assert_eq!(rm_comp_wasm_call(17, 0, 4, 1.4, 2.0, 0.0), 100);
        assert!(rm_comp_wasm_result().is_nan());
        assert_eq!(rm_comp_wasm_call(13, 2, 2, 1.4, 1.6875, 0.0), 100);
        assert_eq!(last().status, 100);
        assert_eq!(rm_comp_wasm_call(13, 1, 2, 1.4, 1.6875, 0.0), 0);
        assert_eq!(
            rm_comp_wasm_result().to_bits(),
            isentropic_mach_from_area_ratio(1.4, 1.6875, Regime::Supersonic)
                .unwrap()
                .to_bits()
        );
        assert_eq!(last(), ZERO);
    }

    #[test]
    fn names_and_texts() {
        let plan = include_str!("../../tests/fixtures.rs");
        let plan = plan
            .split("const PLAN")
            .nth(1)
            .unwrap()
            .split("];")
            .next()
            .unwrap();
        let names: Vec<&str> = plan
            .lines()
            .filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix("\","))
            .collect();
        assert_eq!(names.len(), 50);
        for (n, c) in names.iter().zip(FUNCTION_NAMES) {
            assert_eq!(c.to_str(), Ok(*n));
        }
        assert_eq!(status_text(100), c"bad_call");
        assert_eq!(version_text().to_bytes(), math::VERSION.as_bytes());
        assert_eq!(error_status(&Error::NoValue { reason: "r" }), 2);
    }
}

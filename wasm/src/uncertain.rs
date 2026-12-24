//! Optional measured inputs for the numbered calls: independent inputs through the `_propagate` forms
//! of the C library. The plain exports are unchanged. One instance is for one thread.
//!
//! JavaScript writes three values and three standard deviations at `rm_comp_wasm_u_input_ptr`, calls
//! `rm_comp_wasm_u_call`, then reads seven numbers at `rm_comp_wasm_u_output_ptr`: value, standard
//! deviation, gradient (three places), note and the argument count.
use super::{FUNCTION_NAMES, RmCompError, arity, branch_kind};
use core::{cell::RefCell, ffi::c_char};
use ricemath_fluid_compressible_capi::{
    RmCompErrorDetail,
    uncertain::{RmMeasuredOut, rm_fluid_compressible_u_status_name},
    uncertain_calls::{
        rm_comp_expansion_fan_mach_propagate, rm_comp_fanno_density_ratio_propagate,
        rm_comp_fanno_friction_parameter_propagate,
        rm_comp_fanno_mach_from_friction_parameter_propagate,
        rm_comp_fanno_mach_from_pressure_ratio_propagate,
        rm_comp_fanno_mach_from_temperature_ratio_propagate,
        rm_comp_fanno_mach_from_total_pressure_ratio_propagate,
        rm_comp_fanno_pressure_ratio_propagate, rm_comp_fanno_temperature_ratio_propagate,
        rm_comp_fanno_total_pressure_ratio_propagate, rm_comp_fanno_velocity_ratio_propagate,
        rm_comp_isentropic_area_ratio_propagate, rm_comp_isentropic_density_ratio_propagate,
        rm_comp_isentropic_mach_from_area_ratio_propagate,
        rm_comp_isentropic_mach_from_density_ratio_propagate,
        rm_comp_isentropic_mach_from_pressure_ratio_propagate,
        rm_comp_isentropic_mach_from_temperature_ratio_propagate,
        rm_comp_isentropic_pressure_ratio_propagate,
        rm_comp_isentropic_temperature_ratio_propagate, rm_comp_mach_angle_propagate,
        rm_comp_normal_shock_density_ratio_propagate,
        rm_comp_normal_shock_mach_from_density_ratio_propagate,
        rm_comp_normal_shock_mach_from_downstream_mach_propagate,
        rm_comp_normal_shock_mach_from_pressure_ratio_propagate,
        rm_comp_normal_shock_mach_from_temperature_ratio_propagate,
        rm_comp_normal_shock_mach_from_total_pressure_ratio_propagate,
        rm_comp_normal_shock_mach_propagate, rm_comp_normal_shock_pitot_ratio_propagate,
        rm_comp_normal_shock_pressure_ratio_propagate,
        rm_comp_normal_shock_temperature_ratio_propagate,
        rm_comp_normal_shock_total_pressure_ratio_propagate,
        rm_comp_oblique_shock_deflection_propagate,
        rm_comp_oblique_shock_downstream_mach_propagate,
        rm_comp_oblique_shock_max_deflection_propagate,
        rm_comp_oblique_shock_max_deflection_wave_angle_propagate,
        rm_comp_oblique_shock_sonic_deflection_propagate,
        rm_comp_oblique_shock_sonic_wave_angle_propagate,
        rm_comp_oblique_shock_wave_angle_propagate, rm_comp_prandtl_meyer_angle_propagate,
        rm_comp_prandtl_meyer_mach_propagate, rm_comp_prandtl_meyer_max_angle_propagate,
        rm_comp_rayleigh_density_ratio_propagate,
        rm_comp_rayleigh_mach_from_pressure_ratio_propagate,
        rm_comp_rayleigh_mach_from_total_pressure_ratio_propagate,
        rm_comp_rayleigh_mach_from_total_temperature_ratio_propagate,
        rm_comp_rayleigh_pressure_ratio_propagate, rm_comp_rayleigh_temperature_ratio_propagate,
        rm_comp_rayleigh_total_pressure_ratio_propagate,
        rm_comp_rayleigh_total_temperature_ratio_propagate,
        rm_comp_rayleigh_velocity_ratio_propagate,
    },
};

/// Status of a bad uncertain call (same value as the plain bad call).
const BAD_CALL: i32 = 100;
/// The list of uncertain calls, read for the names of the arguments.
const LIST: &str = include_str!("../../capi/src/uncertain_calls_list.rs");

type Plain = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    *mut RmMeasuredOut,
    *mut f64,
    *mut RmCompErrorDetail,
) -> i32;
type Coded = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    i32,
    *mut RmMeasuredOut,
    *mut f64,
    *mut RmCompErrorDetail,
) -> i32;
/// A propagate form, with or without a branch code.
#[derive(Clone, Copy)]
enum Form {
    P(Plain),
    C(Coded),
}
use Form::{C, P};

/// The forms, in the order of `FUNCTION_NAMES`.
#[rustfmt::skip]
static FORMS: [Form; 50] = [
    P(rm_comp_expansion_fan_mach_propagate), P(rm_comp_fanno_density_ratio_propagate),
    P(rm_comp_fanno_friction_parameter_propagate), C(rm_comp_fanno_mach_from_friction_parameter_propagate),
    P(rm_comp_fanno_mach_from_pressure_ratio_propagate), P(rm_comp_fanno_mach_from_temperature_ratio_propagate),
    C(rm_comp_fanno_mach_from_total_pressure_ratio_propagate), P(rm_comp_fanno_pressure_ratio_propagate),
    P(rm_comp_fanno_temperature_ratio_propagate), P(rm_comp_fanno_total_pressure_ratio_propagate),
    P(rm_comp_fanno_velocity_ratio_propagate), P(rm_comp_isentropic_area_ratio_propagate),
    P(rm_comp_isentropic_density_ratio_propagate), C(rm_comp_isentropic_mach_from_area_ratio_propagate),
    P(rm_comp_isentropic_mach_from_density_ratio_propagate), P(rm_comp_isentropic_mach_from_pressure_ratio_propagate),
    P(rm_comp_isentropic_mach_from_temperature_ratio_propagate), P(rm_comp_isentropic_pressure_ratio_propagate),
    P(rm_comp_isentropic_temperature_ratio_propagate), P(rm_comp_mach_angle_propagate),
    P(rm_comp_normal_shock_density_ratio_propagate), P(rm_comp_normal_shock_mach_propagate),
    P(rm_comp_normal_shock_mach_from_density_ratio_propagate), P(rm_comp_normal_shock_mach_from_downstream_mach_propagate),
    P(rm_comp_normal_shock_mach_from_pressure_ratio_propagate), P(rm_comp_normal_shock_mach_from_temperature_ratio_propagate),
    P(rm_comp_normal_shock_mach_from_total_pressure_ratio_propagate), P(rm_comp_normal_shock_pitot_ratio_propagate),
    P(rm_comp_normal_shock_pressure_ratio_propagate), P(rm_comp_normal_shock_temperature_ratio_propagate),
    P(rm_comp_normal_shock_total_pressure_ratio_propagate), P(rm_comp_oblique_shock_deflection_propagate),
    P(rm_comp_oblique_shock_downstream_mach_propagate), P(rm_comp_oblique_shock_max_deflection_propagate),
    P(rm_comp_oblique_shock_max_deflection_wave_angle_propagate), P(rm_comp_oblique_shock_sonic_deflection_propagate),
    P(rm_comp_oblique_shock_sonic_wave_angle_propagate), C(rm_comp_oblique_shock_wave_angle_propagate),
    P(rm_comp_prandtl_meyer_angle_propagate), P(rm_comp_prandtl_meyer_mach_propagate),
    P(rm_comp_prandtl_meyer_max_angle_propagate), P(rm_comp_rayleigh_density_ratio_propagate),
    P(rm_comp_rayleigh_mach_from_pressure_ratio_propagate), C(rm_comp_rayleigh_mach_from_total_pressure_ratio_propagate),
    C(rm_comp_rayleigh_mach_from_total_temperature_ratio_propagate), P(rm_comp_rayleigh_pressure_ratio_propagate),
    P(rm_comp_rayleigh_temperature_ratio_propagate), P(rm_comp_rayleigh_total_pressure_ratio_propagate),
    P(rm_comp_rayleigh_total_temperature_ratio_propagate), P(rm_comp_rayleigh_velocity_ratio_propagate),
];

/// Inputs, outputs, error record and the text of the names of the arguments of the last call.
#[repr(C)]
struct State {
    input: [f64; 6],
    output: [f64; 7],
    error: RmCompError,
    names: Vec<u8>,
}
const EMPTY_ERROR: RmCompError = RmCompError {
    status: 0,
    name: [0; 28],
    reason: [0; 96],
};
thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { input: [0.0; 6], output: [f64::NAN; 7], error: EMPTY_ERROR, names: Vec::new() }) };
}
fn address<P>(p: *const P) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
fn copy_text(dst: &mut [c_char], src: &[c_char]) {
    let end = src.iter().position(|c| *c == 0).unwrap_or(src.len());
    let room = dst.len().saturating_sub(1);
    for (d, s) in dst.iter_mut().zip(src.iter().take(end)).take(room) {
        *d = *s;
    }
}
fn bad_call(reason: &str) -> i32 {
    STATE.with(|s| {
        let mut record = EMPTY_ERROR;
        record.status = BAD_CALL;
        for (d, b) in record.reason.iter_mut().take(95).zip(reason.bytes()) {
            *d = c_char::from_ne_bytes([b]);
        }
        s.borrow_mut().error = record;
    });
    BAD_CALL
}

/// The address of the input area: three values, then three standard deviations (`f64`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_u_input_ptr() -> u32 {
    STATE.with(|s| address(s.as_ptr()))
}
/// The address of the output area: value, deviation, three gradient places, note, count (`f64`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_u_output_ptr() -> u32 {
    STATE.with(|s| address(s.borrow().output.as_ptr()))
}
/// The address of the error record (size 128) of the last uncertain call. The status is the
/// full code of the C library: kind in the low eight bits, argument position times 256 above.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_u_error_ptr() -> u32 {
    STATE.with(|s| address(&raw const s.borrow().error))
}
/// The address of the NUL-terminated name of a status of an uncertain call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_u_status_name(status: i32) -> u32 {
    address(rm_fluid_compressible_u_status_name(status).cast::<u8>())
}
/// The address of the NUL-terminated, space separated argument names of a function, 0 if unknown.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_u_arg_names(function: u32) -> u32 {
    let Some(name) = usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .and_then(|c| c.to_str().ok())
    else {
        return 0;
    };
    let key = format!("rm_comp_{name}_u, ");
    let names = LIST
        .lines()
        .find(|l| l.starts_with("forms! { ") && l[9..].starts_with(&key))
        .and_then(|l| l.split_once('[')?.1.split_once(']'))
        .map(|(inside, _)| inside.replace(',', ""))
        .unwrap_or_default();
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.names = names.into_bytes();
        s.names.push(0);
        address(s.names.as_ptr())
    })
}

/// Calls the uncertain form of function number `function` on the first `count` inputs, independent.
/// Returns 0 or the status of the C library; failure leaves the output area at NaN.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_u_call(function: u32, branch: i32, count: u32) -> i32 {
    let Some(want) = arity(function) else {
        return bad_call("unknown function number");
    };
    if count != want {
        return bad_call("wrong argument count");
    }
    let kind = branch_kind(function).unwrap_or(0);
    if (kind != 0 && !(0..=1).contains(&branch)) || (kind == 0 && branch != 0) {
        return bad_call("bad branch code");
    }
    let Some(form) = usize::try_from(function)
        .ok()
        .and_then(|i| FORMS.get(i))
        .copied()
    else {
        return bad_call("unknown function number");
    };
    let (values, devs) = STATE.with(|s| {
        let s = s.borrow();
        (
            [s.input[0], s.input[1], s.input[2]],
            [s.input[3], s.input[4], s.input[5]],
        )
    });
    let mut out = RmMeasuredOut {
        value: f64::NAN,
        std_dev: f64::NAN,
        note: 0,
    };
    let mut grad = [f64::NAN; 3];
    let mut detail = RmCompErrorDetail {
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
    // SAFETY: `values`, `devs` and `grad` hold three numbers, enough for every function (at most
    // three arguments); the correlation is null (independent inputs); `out` and `detail` are
    // valid, aligned locals that live for the call.
    let status = match form {
        // SAFETY: as above.
        P(f) => unsafe {
            f(
                values.as_ptr(),
                devs.as_ptr(),
                core::ptr::null(),
                &raw mut out,
                grad.as_mut_ptr(),
                &raw mut detail,
            )
        },
        // SAFETY: as above.
        C(f) => unsafe {
            f(
                values.as_ptr(),
                devs.as_ptr(),
                core::ptr::null(),
                branch,
                &raw mut out,
                grad.as_mut_ptr(),
                &raw mut detail,
            )
        },
    };
    store(status, &out, grad, &detail, want);
    status
}

/// Keeps the output or the error record of a call.
fn store(status: i32, out: &RmMeasuredOut, grad: [f64; 3], detail: &RmCompErrorDetail, want: u32) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if status == 0 {
            s.output = [
                out.value,
                out.std_dev,
                grad[0],
                grad[1],
                grad[2],
                f64::from(out.note),
                f64::from(want),
            ];
            s.error = EMPTY_ERROR;
        } else {
            s.output = [f64::NAN; 7];
            let mut record = EMPTY_ERROR;
            record.status = status;
            copy_text(&mut record.name, &detail.field);
            copy_text(&mut record.reason, &detail.reason);
            s.error = record;
        }
    });
}

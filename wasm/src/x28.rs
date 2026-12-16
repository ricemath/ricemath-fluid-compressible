//! Exports of the conical, shock-polar, reflection and vibrational functions. They have their own
//! numbered call, because a call can give up to six results. The numbers and the argument order
//! are those of `ricemath_fluid_compressible_capi::x28`.
use super::{RM_COMP_WASM_BAD_CALL, RmCompError, error_record};
use core::cell::RefCell;
use ricemath_fluid_compressible::{Error, Float};
use ricemath_fluid_compressible_capi::{branch_from_code, x28};

#[derive(Clone, Copy)]
struct State {
    record: RmCompError,
    results: [f64; 6],
}
const ZERO: RmCompError = RmCompError {
    status: 0,
    name: [0; 28],
    reason: [0; 96],
};
std::thread_local! {
    static LAST: RefCell<State> = const { RefCell::new(State { record: ZERO, results: [f64::NAN; 6] }) };
}

fn bad_call(reason: &'static str) -> RmCompError {
    let mut record = error_record(&Error::NoValue { reason });
    record.status = RM_COMP_WASM_BAD_CALL;
    record
}

fn run<T: Float>(function: u32, branch: i32, count: u32, args: [f64; 4]) -> i32 {
    let mut state = State {
        record: ZERO,
        results: [f64::NAN; 6],
    };
    let args = args.map(T::from_f64);
    let used = usize::try_from(count).ok().and_then(|n| args.get(..n));
    match (branch_from_code(branch), used) {
        (Some(branch), Some(used)) => match x28::call_by_number(function, branch, used) {
            Ok(out) => {
                for (slot, value) in state.results.iter_mut().zip(out.values).take(out.count) {
                    *slot = value.to_f64();
                }
            }
            Err(Error::InvalidInput {
                name: "function",
                reason,
            }) => state.record = bad_call(reason),
            Err(error) => state.record = error_record(&error),
        },
        _ => state.record = bad_call("bad branch code or argument count"),
    }
    LAST.with(|last| *last.borrow_mut() = state);
    state.record.status
}

/// Calls X28 function number `function` in `f64` on the first `count` arguments. `branch` is 0
/// (weak) or 1 (strong); functions without a branch ignore it but need 0 or 1. Returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_x28_call(
    function: u32,
    branch: i32,
    count: u32,
    a0: f64,
    a1: f64,
    a2: f64,
    a3: f64,
) -> i32 {
    run::<f64>(function, branch, count, [a0, a1, a2, a3])
}
/// The same as `rm_comp_wasm_x28_call`, computed in `f32`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_x28_call_f32(
    function: u32,
    branch: i32,
    count: u32,
    a0: f64,
    a1: f64,
    a2: f64,
    a3: f64,
) -> i32 {
    run::<f32>(function, branch, count, [a0, a1, a2, a3])
}
/// Result number `index` of the last X28 call; NaN after a failure and past the last result.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_x28_result(index: u32) -> f64 {
    LAST.with(|last| {
        usize::try_from(index)
            .ok()
            .and_then(|i| last.borrow().results.get(i).copied())
            .unwrap_or(f64::NAN)
    })
}
/// The address of the error record (size 128) of the last X28 call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_x28_error_ptr() -> u32 {
    LAST.with(|last| u32::try_from(last.as_ptr().addr()).unwrap_or(0))
}

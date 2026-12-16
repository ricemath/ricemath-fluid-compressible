//! Exports of the X28 functions. A call can give up to six results, so they have their own
//! numbered call; numbers and argument order are those of the C crate's `x28::call_by_number`.
use super::{RM_COMP_WASM_BAD_CALL, RmCompError, error_record};
use core::cell::RefCell;
use ricemath_fluid_compressible::{Error, Float};
use ricemath_fluid_compressible_capi::{branch_from_code, x28};

const OK: RmCompError = RmCompError {
    status: 0,
    name: [0; 28],
    reason: [0; 96],
};
std::thread_local! {
    static LAST: RefCell<(RmCompError, [f64; 6])> = const { RefCell::new((OK, [f64::NAN; 6])) };
}

fn run<T: Float>(n: u32, branch: i32, count: u32, args: [f64; 4]) -> i32 {
    let args = args.map(T::from_f64);
    let used = usize::try_from(count).ok().and_then(|c| args.get(..c));
    let out = branch_from_code(branch)
        .zip(used)
        .ok_or(Error::InvalidInput {
            name: "call",
            reason: "bad branch code or argument count",
        })
        .and_then(|(branch, used)| x28::call_by_number(n, branch, used));
    let mut state = (OK, [f64::NAN; 6]);
    match out {
        Ok((values, size)) => {
            for (slot, value) in state.1.iter_mut().zip(values).take(size) {
                *slot = value.to_f64();
            }
        }
        Err(error) => {
            state.0 = error_record(&error);
            if matches!(error, Error::InvalidInput { name: "call", .. }) {
                state.0.status = RM_COMP_WASM_BAD_CALL;
            }
        }
    }
    LAST.with(|last| *last.borrow_mut() = state);
    state.0.status
}

macro_rules! export {
    ($name:ident, $t:ty) => {
        /// Calls X28 function `n` on the first `count` arguments. `branch` is 0 (weak) or 1
        /// (strong); give 0 to a function without a branch. Returns the status.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name(
            n: u32,
            branch: i32,
            count: u32,
            a: f64,
            b: f64,
            c: f64,
            d: f64,
        ) -> i32 {
            run::<$t>(n, branch, count, [a, b, c, d])
        }
    };
}
export!(rm_comp_wasm_x28_call, f64);
export!(rm_comp_wasm_x28_call_f32, f32);

/// Result number `index` of the last X28 call; NaN after a failure and past the last result.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_x28_result(index: u32) -> f64 {
    let index = usize::try_from(index).unwrap_or(usize::MAX);
    LAST.with(|last| last.borrow().1.get(index).copied().unwrap_or(f64::NAN))
}
/// The address of the error record (size 128) of the last X28 call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_comp_wasm_x28_error_ptr() -> u32 {
    LAST.with(|last| u32::try_from(core::ptr::from_ref(&last.borrow().0).addr()).unwrap_or(0))
}

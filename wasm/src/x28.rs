//! Export of the X28 functions. A call can give up to six results; numbers and argument order
//! are those of the C crate's `x28::call_by_number`. Results and errors use the state of `lib.rs`.
use super::{RM_COMP_WASM_BAD_CALL, core_part::store, error_record};
use ricemath_fluid_compressible::{Error, Float};
use ricemath_fluid_compressible_capi::{branch_from_code, x28};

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
    let mut results = [f64::NAN; 6];
    let mut record = error_record(&Error::NoValue { reason: "" });
    record.status = 0;
    match out {
        Ok((values, size)) => {
            for (slot, value) in results.iter_mut().zip(values).take(size) {
                *slot = value.to_f64();
            }
        }
        Err(error) => {
            record = error_record(&error);
            if matches!(error, Error::InvalidInput { name: "call", .. }) {
                record.status = RM_COMP_WASM_BAD_CALL;
            }
        }
    }
    store(record, results)
}

/// Calls X28 function `n` on the first `count` arguments, in `f32` if `single` is not 0.
/// `branch` is 0 (weak) or 1 (strong); give 0 to a function without a branch. Returns the status.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_comp_wasm_x28_call(single: i32, n: u32, branch: i32, count: u32, a: f64, b: f64, c: f64, d: f64) -> i32 {
    let call = if single == 0 { run::<f64> } else { run::<f32> };
    call(n, branch, count, [a, b, c, d])
}

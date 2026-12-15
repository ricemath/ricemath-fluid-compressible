//! Scalar lane kernel. Calls preserve all scalar checks and operation order.
use super::BatchError;
use crate::{Error, Float};

pub(super) fn scalar<T: Float>(
    gamma: &[T],
    mach: &[T],
    out: &mut [Result<T, Error>],
    relation: fn(T, T) -> Result<T, Error>,
    shock: bool,
) -> Result<(), BatchError> {
    let _ = shock;
    for (input, actual) in [("gamma", gamma.len()), ("mach", mach.len())] {
        if actual != out.len() {
            return Err(BatchError::LengthMismatch {
                input,
                expected: out.len(),
                actual,
            });
        }
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if crate::x86_64::apply(gamma, mach, out, shock) {
        return Ok(());
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
    if crate::aarch64::apply(gamma, mach, out, shock) {
        return Ok(());
    }
    for ((gamma, mach), out) in gamma
        .chunks(64)
        .zip(mach.chunks(64))
        .zip(out.chunks_mut(64))
    {
        let mut lanes = [Ok(T::ZERO); 64];
        for ((g, m), lane) in gamma.iter().zip(mach).zip(&mut lanes) {
            *lane = relation(*g, *m);
        }
        for (target, lane) in out.iter_mut().zip(lanes) {
            *target = lane;
        }
    }
    Ok(())
}

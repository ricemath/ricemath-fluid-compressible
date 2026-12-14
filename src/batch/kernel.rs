//! Scalar lane kernel. Calls preserve all scalar checks and operation order.
use super::BatchError;
use crate::{Error, Float};

pub(super) fn scalar<T: Float>(
    gamma: &[T],
    mach: &[T],
    out: &mut [Result<T, Error>],
    relation: fn(T, T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    for (input, actual) in [("gamma", gamma.len()), ("mach", mach.len())] {
        if actual != out.len() {
            return Err(BatchError::LengthMismatch {
                input,
                expected: out.len(),
                actual,
            });
        }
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

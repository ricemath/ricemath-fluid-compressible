//! AVX2 arithmetic in scalar operation order. No fused operations are used.
use super::BatchError;
use crate::error::{check_at_least_one, check_gamma, check_non_negative, value};
use crate::{Error, Float};
use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd,
    _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

// Each function accepts complete arrays, so unaligned loads and stores stay in bounds.
macro_rules! arithmetic {
    ($name:ident, $t:ty, $n:expr, $load:ident, $store:ident, $set:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $name(gamma: &[$t; $n], mach: &[$t; $n], shock: bool) -> [$t; $n] {
            // SAFETY: The input array has exactly the required number of lanes.
            let g = unsafe { $load(gamma.as_ptr()) };
            // SAFETY: The input array has exactly the required number of lanes.
            let m = unsafe { $load(mach.as_ptr()) };
            let one = $set(1.0);
            let two = $set(2.0);
            let result = if shock {
                let w = $mul($sub(m, one), $add(m, one));
                let factor = $div($mul(two, g), $add(g, one));
                $add(one, $mul(factor, w))
            } else {
                let q = $mul($mul($mul($sub(g, one), m), m), $set(0.5));
                $add(one, q)
            };
            let mut out = [0.0; $n];
            // SAFETY: The output array has exactly the required number of lanes.
            unsafe { $store(out.as_mut_ptr(), result) };
            out
        }
    };
}
arithmetic!(
    lanes64,
    f64,
    4,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd
);
arithmetic!(
    lanes32,
    f32,
    8,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps
);

pub(super) fn batch<T: Float>(
    gamma: &[T],
    mach: &[T],
    out: &mut [Result<T, Error>],
    shock: bool,
    scalar: fn(T, T) -> Result<T, Error>,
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
    let width = if T::MANTISSA_DIGITS == 24 { 8 } else { 4 };
    for ((g, m), out) in gamma
        .chunks(width)
        .zip(mach.chunks(width))
        .zip(out.chunks_mut(width))
    {
        if out.len() != width {
            for ((g, m), out) in g.iter().zip(m).zip(out) {
                *out = scalar(*g, *m);
            }
            continue;
        }
        let mut results = [T::ZERO; 8];
        if T::MANTISSA_DIGITS == 24 {
            let mut gs = [0.0_f32; 8];
            let mut ms = [0.0_f32; 8];
            for ((g, m), (gt, mt)) in g.iter().zip(m).zip(gs.iter_mut().zip(&mut ms)) {
                *gt = <f32 as Float>::from_f64(g.to_f64());
                *mt = <f32 as Float>::from_f64(m.to_f64());
            }
            // SAFETY: The caller dispatches here only after runtime AVX2 detection.
            let values = unsafe { lanes32(&gs, &ms, shock) };
            for (result, v) in results.iter_mut().zip(values) {
                *result = T::from_f64(f64::from(v));
            }
        } else {
            let mut gs = [0.0; 4];
            let mut ms = [0.0; 4];
            for ((g, m), (gt, mt)) in g.iter().zip(m).zip(gs.iter_mut().zip(&mut ms)) {
                *gt = g.to_f64();
                *mt = m.to_f64();
            }
            // SAFETY: The caller dispatches here only after runtime AVX2 detection.
            let values = unsafe { lanes64(&gs, &ms, shock) };
            for (result, v) in results.iter_mut().zip(values) {
                *result = T::from_f64(v);
            }
        }
        for (((g, m), out), result) in g.iter().zip(m).zip(out).zip(results) {
            *out = check_gamma(*g)
                .and_then(|()| {
                    if shock {
                        check_at_least_one("mach", *m)
                    } else {
                        check_non_negative("mach", *m)
                    }
                })
                .and_then(|()| value(result));
        }
    }
    Ok(())
}

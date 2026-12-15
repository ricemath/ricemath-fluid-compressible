//! AVX2 arithmetic in scalar operation order. No fused operations are used.
#![expect(
    unsafe_code,
    reason = "AVX2 intrinsics require unsafe; callers check CPU support, types and bounds"
)]
use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd,
    _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

use crate::error::{check_at_least_one, check_gamma, check_non_negative, value};
use crate::{Error, Float};

pub(crate) fn available() -> bool {
    std::is_x86_feature_detected!("avx2")
        && std::env::var_os("RICEMATH_COMPRESSIBLE_FORCE_SCALAR").is_none()
}

fn inputs<T: Float>(g: T, m: T, shock: bool) -> Result<(), Error> {
    check_gamma(g)?;
    if shock {
        check_at_least_one("mach", m)
    } else {
        check_non_negative("mach", m)
    }
}

pub(crate) fn apply<T: Float>(
    gamma: &[T],
    mach: &[T],
    out: &mut [Result<T, Error>],
    shock: bool,
) -> bool {
    if !available() || gamma.len() != out.len() || mach.len() != out.len() {
        return false;
    }
    if T::MANTISSA_DIGITS == 24 {
        // SAFETY: AVX2 was detected. Float is sealed to f32/f64; 24 identifies f32.
        unsafe { lanes32(gamma, mach, out, shock) };
    } else {
        // SAFETY: AVX2 was detected. The other sealed Float implementation is f64.
        unsafe { lanes64(gamma, mach, out, shock) };
    }
    true
}

macro_rules! lanes {
    ($name:ident, $ty:ty, $n:literal, $load:ident, $store:ident, $set:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident) => {
        // Caller checks AVX2, equal slice lengths, and that T is the native lane type.
        #[target_feature(enable = "avx2")]
        unsafe fn $name<T: Float>(
            gamma: &[T],
            mach: &[T],
            out: &mut [Result<T, Error>],
            shock: bool,
        ) {
            let scalar = if shock {
                crate::normal_shock_pressure_ratio::<T>
            } else {
                crate::isentropic_temperature_ratio::<T>
            };
            let mut g_chunks = gamma.chunks_exact($n);
            let mut m_chunks = mach.chunks_exact($n);
            let mut o_chunks = out.chunks_exact_mut($n);
            for ((g, m), o) in g_chunks
                .by_ref()
                .zip(m_chunks.by_ref())
                .zip(o_chunks.by_ref())
            {
                // Invalid chunks follow the scalar checks without vector arithmetic.
                if g.iter().zip(m).any(|(&g, &m)| inputs(g, m, shock).is_err()) {
                    for ((&g, &m), o) in g.iter().zip(m).zip(o) {
                        *o = scalar(g, m);
                    }
                    continue;
                }
                // SAFETY: g contains exactly n elements of the checked native type.
                let gv = unsafe { $load(g.as_ptr().cast::<$ty>()) };
                // SAFETY: m contains exactly n elements of the checked native type.
                let mv = unsafe { $load(m.as_ptr().cast::<$ty>()) };
                let one = $set(1.0);
                let result = if shock {
                    let w = $mul($sub(mv, one), $add(mv, one));
                    $add(one, $mul($div($mul($set(2.0), gv), $add(gv, one)), w))
                } else {
                    let q = $mul($mul($mul($sub(gv, one), mv), mv), $set(0.5));
                    $add(one, q)
                };
                let mut values = [0.0; $n];
                // SAFETY: values has space for exactly n native elements; no alignment required.
                unsafe { $store(values.as_mut_ptr(), result) };
                for (o, v) in o.iter_mut().zip(values) {
                    *o = value(T::from_f64(f64::from(v)));
                }
            }
            for ((&g, &m), o) in g_chunks
                .remainder()
                .iter()
                .zip(m_chunks.remainder())
                .zip(o_chunks.into_remainder())
            {
                *o = scalar(g, m);
            }
        }
    };
}

lanes!(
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
lanes!(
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

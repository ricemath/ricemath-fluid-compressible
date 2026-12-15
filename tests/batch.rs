//! Exact scalar parity and length checks for the batch API.
mod common;

use ricemath_fluid_compressible::{self as r, BatchError, Error, Float};

type Scalar<T> = fn(T, T) -> Result<T, Error>;
type Batch<T> = fn(&[T], &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

fn relations<T: Float>() -> [(&'static str, Scalar<T>, Batch<T>); 2] {
    [
        (
            "isentropic_temperature_ratio",
            r::isentropic_temperature_ratio,
            r::isentropic_temperature_ratio_batch,
        ),
        (
            "normal_shock_pressure_ratio",
            r::normal_shock_pressure_ratio,
            r::normal_shock_pressure_ratio_batch,
        ),
    ]
}

fn equal<T: Float>(actual: Result<T, Error>, expected: Result<T, Error>) {
    assert_eq!(
        actual.map(|x| x.to_f64().to_bits()),
        expected.map(|x| x.to_f64().to_bits())
    );
}

fn fixture_lanes<T: Float>() {
    for (name, scalar, batch) in relations::<T>() {
        let inputs = core::cell::RefCell::new(Vec::new());
        // Given oracle rows, replay the batch lane against routes O, X and P.
        let report = common::replay::<T, _>(name, |_, args| {
            let mut lane = [Ok(T::ZERO)];
            let g = args.first().copied().unwrap_or(T::NAN);
            let m = args.get(1).copied().unwrap_or(T::NAN);
            inputs.borrow_mut().push((g, m));
            assert_eq!(batch(&[g], &[m], &mut lane), Ok(()));
            lane.into_iter().next().unwrap_or(Ok(T::NAN))
        });
        assert!(report.rows > 0);
        let (gamma, mach): (Vec<_>, Vec<_>) = inputs.into_inner().into_iter().unzip();
        // Given fixture lanes, chunk boundaries and repeated inputs retain scalar bits.
        for count in [0, 1, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200, gamma.len()] {
            let g: Vec<_> = gamma.iter().copied().cycle().take(count).collect();
            let m: Vec<_> = mach.iter().copied().cycle().take(count).collect();
            let mut out = vec![Ok(T::ZERO); count];
            assert_eq!(batch(&g, &m, &mut out), Ok(()));
            for ((g, m), result) in g.iter().zip(&m).zip(out) {
                equal(result, scalar(*g, *m));
            }
        }
    }
}

fn exceptional_lanes<T: Float>() {
    for (_, scalar, batch) in relations::<T>() {
        for bad in [T::NAN, T::from_f64(f64::INFINITY), -T::ONE, T::MAX] {
            for lane in [0, 63, 64, 199] {
                for bad_gamma in [false, true] {
                    let mut gamma = [T::from_f64(1.4); 200];
                    let mut mach = [T::TWO; 200];
                    let input = if bad_gamma { &mut gamma } else { &mut mach };
                    for value in input.iter_mut().skip(lane).take(1) {
                        *value = bad;
                    }
                    let mut out = [Ok(T::ZERO); 200];
                    assert_eq!(batch(&gamma, &mach, &mut out), Ok(()));
                    for ((g, m), result) in gamma.iter().zip(&mach).zip(out) {
                        equal(result, scalar(*g, *m));
                    }
                }
            }
        }
    }
}

fn wrong_lengths<T: Float>() {
    for (_, _, batch) in relations::<T>() {
        for (ng, nm, no) in
            (0..4).flat_map(|g| (0..4).flat_map(move |m| (0..4).map(move |o| (g, m, o))))
        {
            let Some((input, actual)) = [("gamma", ng), ("mach", nm)]
                .into_iter()
                .find(|(_, n)| *n != no)
            else {
                continue;
            };
            let gamma = vec![T::NAN; ng];
            let mach = vec![T::NAN; nm];
            let sentinel = Err(Error::NoValue {
                reason: "unchanged",
            });
            let mut out = vec![sentinel; no];
            let error = BatchError::LengthMismatch {
                input,
                expected: no,
                actual,
            };
            assert_eq!(batch(&gamma, &mach, &mut out), Err(error));
            for result in out {
                equal(result, sentinel);
            }
        }
    }
}

#[test]
fn fixture_bits() {
    fixture_lanes::<f64>();
    fixture_lanes::<f32>();
}
#[test]
fn isolated_errors() {
    exceptional_lanes::<f64>();
    exceptional_lanes::<f32>();
}
#[test]
fn length_errors_write_nothing() {
    wrong_lengths::<f64>();
    wrong_lengths::<f32>();
    assert_eq!(r::batch_kernel(), expected_kernel());
}

fn expected_kernel() -> &'static str {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2")
        && std::env::var_os("RICEMATH_COMPRESSIBLE_FORCE_SCALAR").is_none()
    {
        return "avx2";
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
    if std::env::var_os("RICEMATH_COMPRESSIBLE_FORCE_SCALAR").is_none() {
        return "neon";
    }
    "scalar"
}

#[test]
fn runtime_dispatch() {
    // Given the feature and CPU, when dispatch is queried, then it selects the supported kernel.
    assert_eq!(r::batch_kernel(), expected_kernel());
}

#[test]
fn finite_bit_patterns() {
    // Given finite inputs across exponent ranges, when vector chunks and tails run,
    // then every lane has the scalar bits, including overflow and subnormal cases.
    fn check<T: Float>() {
        let mut state = 1_u64;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let v = if T::MANTISSA_DIGITS == 24 {
                f64::from(f32::from_bits(u32::try_from(state >> 32).unwrap()))
            } else {
                f64::from_bits(state)
            };
            T::from_f64(v).abs()
        };
        for (_, scalar, batch) in relations::<T>() {
            let gamma: Vec<_> = (0..1025)
                .map(|_| {
                    let g = next();
                    if g.is_finite() && g > T::ONE {
                        g
                    } else {
                        T::ONE + T::EPSILON
                    }
                })
                .collect();
            let mach: Vec<_> = (0..1025)
                .map(|_| {
                    let m = next();
                    if m.is_finite() { m.max(T::ONE) } else { T::ONE }
                })
                .collect();
            let mut out = vec![Ok(T::ZERO); gamma.len()];
            batch(&gamma, &mach, &mut out).unwrap();
            for ((&g, &m), o) in gamma.iter().zip(&mach).zip(out) {
                equal(o, scalar(g, m));
            }
            for m in [T::ZERO, -T::ZERO, T::MIN_POSITIVE * T::EPSILON] {
                let mut out = [Ok(T::ZERO); 9];
                batch(&[T::TWO; 9], &[m; 9], &mut out).unwrap();
                for o in out {
                    equal(o, scalar(T::TWO, m));
                }
            }
        }
    }
    check::<f32>();
    check::<f64>();
}

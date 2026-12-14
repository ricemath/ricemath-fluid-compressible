//! Exact scalar parity and length checks for the batch API.
mod common;

use ricemath_fluid_compressible::{
    BatchError, Error, Float, batch_kernel, isentropic_temperature_ratio,
    isentropic_temperature_ratio_batch, normal_shock_density_ratio,
    normal_shock_density_ratio_batch, normal_shock_mach, normal_shock_mach_batch,
    normal_shock_pressure_ratio, normal_shock_pressure_ratio_batch, normal_shock_temperature_ratio,
    normal_shock_temperature_ratio_batch,
};

type Scalar<T> = fn(T, T) -> Result<T, Error>;
type Batch<T> = fn(&[T], &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

fn relations<T: Float>() -> [(&'static str, Scalar<T>, Batch<T>); 5] {
    [
        (
            "isentropic_temperature_ratio",
            isentropic_temperature_ratio,
            isentropic_temperature_ratio_batch,
        ),
        (
            "normal_shock_mach",
            normal_shock_mach,
            normal_shock_mach_batch,
        ),
        (
            "normal_shock_pressure_ratio",
            normal_shock_pressure_ratio,
            normal_shock_pressure_ratio_batch,
        ),
        (
            "normal_shock_density_ratio",
            normal_shock_density_ratio,
            normal_shock_density_ratio_batch,
        ),
        (
            "normal_shock_temperature_ratio",
            normal_shock_temperature_ratio,
            normal_shock_temperature_ratio_batch,
        ),
    ]
}

trait Bits: Float {
    fn bits(self) -> u64;
}
impl Bits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Bits for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}

fn equal<T: Bits>(actual: Result<T, Error>, expected: Result<T, Error>) {
    assert_eq!(actual.map(Bits::bits), expected.map(Bits::bits));
}

fn fixture_lanes<T: Bits>() {
    let table = common::Table::read::<T>();
    for (name, scalar, batch) in relations::<T>() {
        // Given oracle rows, replay the batch lane against routes O, X and P.
        let report = common::replay::<T, _>(name, |_, args| {
            let mut lane = [Ok(T::ZERO)];
            assert_eq!(
                batch(
                    &[args.first().copied().unwrap_or(T::NAN)],
                    &[args.get(1).copied().unwrap_or(T::NAN)],
                    &mut lane,
                ),
                Ok(())
            );
            lane.into_iter().next().unwrap_or(Ok(T::NAN))
        });
        assert!(report.rows > 0);
        let mut gamma = Vec::new();
        let mut mach = Vec::new();
        for row in &table.rows {
            if row.get(table.col("function")).map(String::as_str) == Some(name) {
                for (column, values) in [("gamma", &mut gamma), ("a1", &mut mach)] {
                    let field = row.get(table.col(column));
                    assert!(field.is_some());
                    values.push(T::from_f64(common::num(field.map_or("", String::as_str))));
                }
            }
        }
        assert_ne!(gamma.len(), 0);
        let mut out = vec![Ok(T::ZERO); gamma.len()];
        assert_eq!(batch(&gamma, &mach, &mut out), Ok(()));
        for ((g, m), result) in gamma.iter().zip(&mach).zip(out) {
            equal(result, scalar(*g, *m));
        }
        // Given fixture lanes, chunk boundaries and repeated inputs retain scalar bits.
        for count in [0, 1, 63, 64, 65, 200] {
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

fn exceptional_lanes<T: Bits>() {
    for (_, scalar, batch) in relations::<T>() {
        for bad in [T::NAN, T::from_f64(f64::INFINITY), -T::ONE, T::MAX] {
            for lane in [0, 63, 64, 199] {
                for bad_gamma in [false, true] {
                    let mut gamma = [T::from_f64(1.4); 200];
                    let mut mach = [T::TWO; 200];
                    let target = if bad_gamma {
                        gamma.get_mut(lane)
                    } else {
                        mach.get_mut(lane)
                    };
                    assert!(target.is_some());
                    if let Some(target) = target {
                        *target = bad;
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

fn wrong_lengths<T: Bits>() {
    for (_, _, batch) in relations::<T>() {
        for (ng, nm, no, input, expected, actual) in [
            (1, 2, 2, "gamma", 2, 1),
            (3, 2, 2, "gamma", 2, 3),
            (2, 1, 2, "mach", 2, 1),
            (2, 3, 2, "mach", 2, 3),
            (2, 2, 1, "gamma", 1, 2),
            (2, 2, 3, "gamma", 3, 2),
            (0, 1, 0, "mach", 0, 1),
            (1, 0, 0, "gamma", 0, 1),
        ] {
            let gamma = vec![T::NAN; ng];
            let mach = vec![T::NAN; nm];
            let sentinel = Err(Error::NoValue {
                reason: "unchanged",
            });
            let mut out = vec![sentinel; no];
            let error = BatchError::LengthMismatch {
                input,
                expected,
                actual,
            };
            assert_eq!(batch(&gamma, &mach, &mut out), Err(error));
            for result in out {
                equal(result, sentinel);
            }
            assert_ne!(error.to_string(), "");
            let error: &dyn core::error::Error = &error;
            assert!(error.source().is_none());
        }
    }
}

#[test]
fn fixture_bits_f64() {
    fixture_lanes::<f64>();
}
#[test]
fn fixture_bits_f32() {
    fixture_lanes::<f32>();
}
#[test]
fn isolated_errors_f64() {
    exceptional_lanes::<f64>();
}
#[test]
fn isolated_errors_f32() {
    exceptional_lanes::<f32>();
}
#[test]
fn length_errors_write_nothing() {
    wrong_lengths::<f64>();
    wrong_lengths::<f32>();
}
#[test]
fn kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}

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
        let inputs = |column| {
            table
                .rows
                .iter()
                .filter(|row| row.get(table.col("function")).map(String::as_str) == Some(name))
                .map(|row| {
                    T::from_f64(common::num(
                        row.get(table.col(column)).map_or("", String::as_str),
                    ))
                })
                .collect::<Vec<_>>()
        };
        let gamma = inputs("gamma");
        let mach = inputs("a1");
        // Given fixture lanes, chunk boundaries and repeated inputs retain scalar bits.
        for count in [0, 1, 63, 64, 65, 200, gamma.len()] {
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
    assert_eq!(r::batch_kernel(), "scalar");
}

//! Dependency-free batch timings and checks for the published benchmark table.

use std::fs;

const HEADER: &str = "| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |";
const RULE: &str = "|---|---|---:|---:|---:|---:|";
const FUNCTIONS: [&str; 2] = [
    "isentropic_temperature_ratio_batch",
    "normal_shock_pressure_ratio_batch",
];
const SIZES: [usize; 3] = [64, 1_000, 100_000];

#[test]
fn benchmark_document_has_complete_measurement_table() -> Result<(), Box<dyn core::error::Error>> {
    // Given the document, when its table is read, then each function, type and size has three timings.
    let document = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/benchmarks.md"))?;
    let mut lines = document.lines().skip_while(|line| *line != HEADER);
    assert_eq!(lines.next(), Some(HEADER));
    assert_eq!(lines.next(), Some(RULE));
    for function in FUNCTIONS {
        for ty in ["f32", "f64"] {
            for size in SIZES {
                let row = lines.next().ok_or("missing measurement row")?;
                let fields: Vec<_> = row.split('|').map(str::trim).collect();
                assert_eq!(fields.len(), 8, "{row}");
                assert_eq!(fields.first(), Some(&""));
                assert_eq!(fields.last(), Some(&""));
                let mut values = fields.iter().skip(1);
                assert_eq!(values.next(), Some(&function));
                assert_eq!(values.next(), Some(&ty));
                assert_eq!(values.next().ok_or("missing size")?.parse::<usize>()?, size);
                for value in values.take(3) {
                    let timing = value.parse::<f64>()?;
                    assert!(timing.is_finite() && timing > 0.0, "{row}");
                }
            }
        }
    }
    assert!(!lines.next().is_some_and(|line| line.starts_with('|')));
    assert!(document.contains("Processor family:"));
    assert!(document.contains("Compiler: rustc "));
    assert!(document.contains("cargo test --offline --locked -j 2 --release --bench batch"));
    assert!(document.contains("RICEMATH_COMPRESSIBLE_FORCE_SCALAR=1"));
    assert!(document.contains("--features simd"));
    Ok(())
}

#[test]
fn readme_explains_simd_and_equal_bits() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README, when SIMD instructions are read, then they enable the feature and promise equal bits.
    let readme = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))?;
    assert!(readme.contains("cargo add ricemath-fluid-compressible --features simd"));
    assert!(readme.contains("SIMD is off by default."));
    assert!(readme.contains("Results have the same bits as the scalar functions."));
    assert!(readme.contains("docs/benchmarks.md"));
    Ok(())
}

use core::hint::black_box;
use core::time::Duration;
use ricemath_fluid_compressible::{
    BatchError, Error, Float, batch_kernel, isentropic_temperature_ratio,
    isentropic_temperature_ratio_batch, normal_shock_pressure_ratio,
    normal_shock_pressure_ratio_batch,
};
use std::io::{self, Write};
use std::time::Instant;

type Scalar<T> = fn(T, T) -> Result<T, Error>;
type Batch<T> = fn(&[T], &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

// Warm up once, then report the median of five samples of at least 10 ms each.
fn measure(mut run: impl FnMut()) -> f64 {
    run();
    let mut samples = [0.0; 5];
    for sample in &mut samples {
        let start = Instant::now();
        let mut calls = 0_u32;
        while start.elapsed() < Duration::from_millis(10) {
            run();
            calls += 1;
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(calls);
    }
    samples.sort_by(f64::total_cmp);
    samples.into_iter().nth(2).unwrap_or_default()
}

fn relation<T: Float>(
    output: &mut impl Write,
    name: &str,
    ty: &str,
    scalar: Scalar<T>,
    batch: Batch<T>,
    bits: fn(T) -> u64,
) -> Result<(), Box<dyn core::error::Error>> {
    for size in SIZES {
        // Vary both inputs. All lanes use the finite, valid arithmetic path.
        let gamma: Vec<_> = (0_u32..31)
            .map(|i| T::from_f64(1.1 + f64::from(i) / 100.0))
            .cycle()
            .take(size)
            .collect();
        let mach: Vec<_> = (0_u32..101)
            .map(|i| T::from_f64(1.0 + f64::from(i) / 20.0))
            .cycle()
            .take(size)
            .collect();
        let mut out = vec![Ok(T::ZERO); size];
        let scalar_time = measure(|| {
            for ((&g, &m), lane) in black_box(&gamma).iter().zip(black_box(&mach)).zip(&mut out) {
                *lane = scalar(g, m);
            }
            black_box(&out);
        });
        let expected = out.clone();
        batch(&gamma, &mach, &mut out)?;
        for (actual, expected) in out.iter().zip(expected) {
            assert_eq!(
                actual.as_ref().map(|x| bits(*x)),
                expected.as_ref().map(|x| bits(*x))
            );
        }
        let batch_time = measure(|| {
            assert!(
                black_box(batch(
                    black_box(&gamma),
                    black_box(&mach),
                    black_box(&mut out)
                ))
                .is_ok()
            );
            black_box(&out);
        });
        let elements = f64::from(u32::try_from(size)?);
        writeln!(
            output,
            "| {name} | {ty} | {size} | {:.3} | {} | {:.3} |",
            scalar_time / elements,
            batch_kernel(),
            batch_time / elements
        )?;
    }
    Ok(())
}

#[test]
#[ignore = "manual release timing; see docs/benchmarks.md"]
fn benchmark_batches() -> Result<(), Box<dyn core::error::Error>> {
    let mut output = io::stdout().lock();
    writeln!(
        output,
        "| Function | Type | Elements | Scalar loop ns/element | Kernel | Batch ns/element |"
    )?;
    writeln!(output, "|---|---|---:|---:|---|---:|")?;
    macro_rules! run {
        ($scalar:ident, $batch:ident) => {
            relation(
                &mut output,
                stringify!($batch),
                "f32",
                $scalar::<f32>,
                $batch::<f32>,
                |x| u64::from(x.to_bits()),
            )?;
            relation(
                &mut output,
                stringify!($batch),
                "f64",
                $scalar::<f64>,
                $batch::<f64>,
                f64::to_bits,
            )?;
        };
    }
    run!(
        isentropic_temperature_ratio,
        isentropic_temperature_ratio_batch
    );
    run!(
        normal_shock_pressure_ratio,
        normal_shock_pressure_ratio_batch
    );
    Ok(())
}

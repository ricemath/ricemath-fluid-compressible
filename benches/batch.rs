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

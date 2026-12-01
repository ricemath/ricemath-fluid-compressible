//! Executable README examples and checks that the landing page matches the public API.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_fluid_compressible::Error> {
    use ricemath_fluid_compressible::{
        Error, isentropic_density_ratio, isentropic_pressure_ratio, isentropic_temperature_ratio,
    };
    let gamma = 1.4_f64;
    let mach = 2.0;
    let temperature_ratio = isentropic_temperature_ratio(gamma, mach)?;
    let pressure_ratio = isentropic_pressure_ratio(gamma, mach)?;
    let density_ratio = isentropic_density_ratio(gamma, mach)?;
    assert!((pressure_ratio / density_ratio - temperature_ratio).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn readme_sections_follow_the_requested_order() {
    // Given the landing page, when headings are read, then all sections appear in order.
    let headings: Vec<_> = include_str!("../README.md")
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## What you can compute",
            "## Install and compute stagnation ratios",
            "## Function index",
            "## Errors and input rules",
            "## Accuracy and validation",
            "## Other languages",
            "## Citations and licence",
        ]
    );
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, when the index is read, then every function has one row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let names = declaration.split_once("::{").map_or_else(
            || declaration.rsplit("::").next().unwrap_or_default(),
            |(_, names)| names,
        );
        for name in names.split([',', '}']).map(str::trim) {
            if name.starts_with(char::is_lowercase) {
                assert_eq!(
                    readme.matches(&format!("| `{name}` |")).count(),
                    1,
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn readme_rust_blocks_match_executable_examples() {
    // Given the Rust block, when compared with its test body, then no example can drift.
    let readme = include_str!("../README.md");
    assert_eq!(readme.matches("```rust\n").count(), 1);
    let block = readme
        .split("```rust\n")
        .nth(1)
        .unwrap_or_default()
        .split("\n```")
        .next()
        .unwrap_or_default();
    let source = include_str!("doc_examples.rs");
    let body = source
        .split(
            "fn readme_quick_start_block_1() -> Result<(), ricemath_fluid_compressible::Error> {\n",
        )
        .nth(1)
        .unwrap_or_default()
        .split("\n}")
        .next()
        .unwrap_or_default();
    let unindented: Vec<_> = body
        .lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect();
    assert_eq!(block, unindented.join("\n"));
}

# Worker notes demand-7ecd04fece7940a4ae2f6c04b9b930cb
- Plan: add src/number.rs from the task text, adapt to src/error.rs constructors, wire lib.rs, lint baseline, CHANGELOG line, README lines.
- Check: num_core dependency present? error.rs API. Run focused cargo tests only (no tools/gate.sh).
- wrote src/number.rs (Error::InvalidInput/NoValue mapped); next: lib.rs wiring, test
- README and CHANGELOG.d part written; next: join changelog? clippy
- python/pyo3 Cargo.toml + lock updated via cargo metadata; gate not run

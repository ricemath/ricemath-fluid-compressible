# SVERIF report: check of the code against docs/sverif/dod.md
Base: 9e21fd1222b69b268060e5c65c768128ef724c2e (first check); recheck 1 base: 5429c92ec29135a0da5c5048236581b4ab56cc91. Grade: C. No code under src/, capi/, wasm/, go/, python/ or spec/ was changed by a SVERIF check row.
Retained oracle evidence (ad33940): `python3 -I tools/sverif/fresh_points.py` wrote 289 rows (50 functions, exact in f32, none equal to a fixture row; mpmath 1.3.0, numpy 2.3.5 for route X). Fresh rows pass at f64 and f32 and oracle values above the type maximum give NoValue (D3.14). The stub grep of src/ is empty. `python3 -I tools/lint/check_fn_docs.py`: ok. 50 functions in src/ and in the Go pure module.
Recheck 1 (after COMPRESSIBLE-SVERIF-FIX-1-EDGE-AND-PROPERTY-TESTS, merged b30fc6b): `cargo test --offline --test sverif` -> `27 passed; 0 failed; 2 ignored` in 0.14 s. `cargo test --offline --test sverif -- --ignored` -> `0 passed; 2 failed`: `rayleigh_tiny_total_temperature_f64` panics with `ratio 5e-324: NoConvergence { reason: "the bracketing solver reached its step limit" }`; `rayleigh_tiny_total_temperature_f32` panics with `ratio 1.401298464324817e-45: 1.3234889800848443e-23 vs 1.7086169347393392e-23`. `cargo clippy --offline --locked --workspace --all-targets -- -D warnings`: no warning. `cargo fmt --all --check`: no difference. Regeneration retried: `python3 -I -c 'import mpmath, scipy'` now succeeds (mpmath 1.3.0, scipy 1.16.3); fresh_points.tsv not regenerated because no generator input changed.
Fix R2-2 (base 70f237e): 3 new tests in tests/sverif.rs; `cargo test --offline --locked --test sverif` -> `30 passed; 0 failed; 2 ignored` in 0.21 s; clippy -D warnings and fmt clean; full gate GATE GREEN. F1 now open only for D1.15, D1.16, D2.12-D2.14, D5.16-D5.18, D7.3 (SKIPPED with reason) and D6.3 (no). Earlier F1 text:
F1 (grade B, partly closed): the edge, range-end, bit-pattern, property and gamma-limit statements are now tested by the fix-1 tests (see the table) and pass. Still open: the statements of D1.12 to D1.17, D2.12 to D2.14, D5, D6 and D7.1 to D7.4 and D7.6 stay SKIPPED: NACA 1135 and upstream gas-dynamics code not read; `cargo public-api` and `cargo llvm-cov` not run; deep binding replay audits (C, wasm, Go, cgo, Python) not done; documentation audit only `check_fn_docs: ok`. A binding row still open in the task service is not a finding.
F2 (grade C, open, code defect, not fixed in this row): `rayleigh_mach_from_total_temperature_ratio` in src/rayleigh_inverse.rs, subsonic regime, gamma 1.4, ratio in (0, MIN_POSITIVE]: f64 returns NoConvergence at the smallest subnormal, f32 returns a Mach number 23 % below the limit sqrt(r / (2 (gamma + 1))). Statements D3.2, D3.11 and D3.12 fail. Ignored tests: `rayleigh_tiny_total_temperature_f64`, `rayleigh_tiny_total_temperature_f32` in tests/sverif.rs.
| Id | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11 | yes | `call` in tests/sverif.rs runs each function at f32 and f64; fresh_points_f64 and fresh_points_f32 pass, including gamma 1 + 2^-12 and Mach 1 + 2^-10 |
| D1.14 | yes | stub grep empty |
| D3.1, D3.3 | yes | recheck 1: every_argument_rejects_bad_values_f32/_f64, invalid_inputs_name_the_argument, invalid_input_precedes_no_value_and_gamma_is_first pass |
| D3.2, D3.11, D3.12 | no | F2: rayleigh_tiny_total_temperature_f32/_f64 fail (ignored); all other parts pass in bit_pattern_edges_f32/_f64 and range_ends_f32/_f64 |
| D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.10, D3.13, D3.15, D3.16 | yes | recheck 1: range_ends_f32/_f64, density_limit_adjacent_f32/_f64, bit_pattern_edges_f32/_f64, no_value_and_special_values pass |
| D3.14 | yes | rows above the type maximum give NoValue |
| D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19 | yes | recheck 1: round_trips_and_gas_law, normal_shock_properties_*, oblique_properties_*, prandtl_meyer_properties_*, fanno_rayleigh_properties_*, gamma_to_one_limit_* pass at f32 and f64 |
| D7.5 | yes | 27 tests run in 0.14 s; no log file, no board read |
| D7.6 | yes | fix R2-2: `tools/gate.sh` (TMPDIR run-local, Wine prefix under target/xll/wine) exit 0, last line `GATE GREEN`. No step printed SKIPPED for a platform |
| D1.12 | yes | fix R2-2: `float_trait_items_f32_f64` in tests/sverif.rs passes (all 11 associated items equal the primitive values); sealed by private `sealed::Sealed` at src/float.rs:11-13 (no compile-fail test: no dev-dependency allowed) |
| D1.13 | yes | fix R2-2: `public_error_branch_types_and_version` passes (three variants with wildcard match, Display, `core::error::Error + Send + Sync`, Regime/ShockBranch, `VERSION == CARGO_PKG_VERSION`); `#[non_exhaustive]` at src/error.rs:13 |
| D1.17 | yes | fix R2-2: `manifest_has_only_libm` passes; `#![forbid(unsafe_code)]` src/lib.rs:64; gate steps `cargo test --no-default-features` and thumbv7em-none-eabihf build pass. Cross-target bit comparison: only Go cross builds, not measured for Rust |
| D1.15 | SKIPPED | upstream source access not authorized; PROVENANCE.md:11 records NACA 1135 `read: none` |
| D1.16 | SKIPPED | exclusion list not compared name by name in this row |
| D2.12, D2.13, D2.14 | SKIPPED | route S calculation and solver reading (C6-C8) not done in this row; gamma 1 + 2^-12 and Mach 1 + 2^-10 fresh rows pass (row D1.1 above) |
| D5.1, D5.2, D5.3, D5.4, D5.5 | yes | gate: `C library: C99 smoke test` -> `checks: 166`; `cargo test --workspace` runs capi/tests/replay.rs and capi/tests/threads.rs: ok; C++11 header and docs/c-api.md example steps pass. Statement-level audit of each detail field not done line by line |
| D5.6, D5.7, D5.8, D5.9 | yes | gate: `types check: 3 exports, 7 declarations, 56 members match`; `wasm replay: 13262 fixture rows with equal bits (f64 6653, f32 6609), 15 wrapper checks`; docs/wasm.md example output matches |
| D5.10, D5.11, D5.12 | yes | gate: `go test -race ./...` -> `ok .../go 3.614s`; go build/vet standard library only, staticcheck, golangci-lint, cross builds incl. s390x pass |
| D5.13, D5.14, D5.15 | yes | gate: `ok .../go/cgo 1.177s` (race detector) |
| D5.16, D5.17, D5.18 | SKIPPED | python/tests are pytest files; the project rules exclude pytest and the gate does not run them. Other surfaces: Octave `13262 rows (f64 6653, f32 6609), 0 differences`, Perl `All tests successful.`, XLL `6653 f64 rows, 0 unregistered, 0 differences`, Excel `6653 f64 lines; 0 unbound` |
| D5.19 | yes | this matrix names each present surface |
| D6.1 | yes | README.md:56-57 (dimensionless, radians), src/lib.rs:9, src/fanno.rs:273 and :284 (Fanning), src/oblique.rs:122-123 |
| D6.2, D6.4 | yes | gate: `check_fn_docs: ok` (Usage, Examples, See also, Errors on each of 50 functions); `cargo test` doctests and `cargo doc -D warnings` pass |
| D6.3 | no | the per-function f32 rule is not in each function doc: `f32` occurs once in src/oblique.rs and twice in src/normal_shock.rs (documentation finding, no code change in this row) |
| D6.5 | yes | README.md:145 (no NACA/package comparison made), README.md:170, PROVENANCE.md:11 |
| D7.1 | yes | gate: `check_fixtures: 5 files match tests/fixtures/MANIFEST` |
| D7.2 | yes | gate: `check_specs: 11 specs, 50 functions, 50 implemented, all consistent`; `replay_rejects_unknown_function` passes |
| D7.3 | SKIPPED | comparison helpers and per-function k not audited in this row |
| D7.4 | yes | only ignored tests: tests/sverif.rs:1272 and :1278 with reason `open finding F2` |
SVERIF: C 2026-12-07 70f237e

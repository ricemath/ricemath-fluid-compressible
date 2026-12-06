# SVERIF report: check of the code against docs/sverif/dod.md
Base: 9e21fd1222b69b268060e5c65c768128ef724c2e. Grade: B. No code under src/, capi/, wasm/, go/, python/ or spec/ was changed.
Retained oracle evidence (ad33940): `python3 -I tools/sverif/fresh_points.py` wrote 289 rows (50 functions, exact in f32, none equal to a fixture row; mpmath 1.3.0, numpy 2.3.5 for route X). `cargo test --offline --test sverif`: 9 passed, 0 ignored; fresh rows pass at f64 and f32 and oracle values above the type maximum give NoValue (D3.14). The stub grep of src/ is empty. `python3 -I tools/lint/check_fn_docs.py`: ok. 50 functions in src/ and in the Go pure module. No ignored test: no finding of grade C, D or F; `-- --ignored` runs 0 tests.
F1 (grade B): SKIPPED statements, not fully checked: final XLL harness (Wine runtime is read-only), error/property coverage, fresh regime/end coverage, regeneration (mpmath missing locally); scipy missing (route X of inverse functions is `-`, no download tried, no network); NACA 1135 and upstream gas-dynamics code; `cargo public-api` and `cargo llvm-cov`; deep binding replay audits (C, wasm, Go, cgo, Python); f32 operation review; property sweeps; subnormal and bit-pattern sweeps. A binding row still open in the task service is not a finding.
Continuation: 9 focused tests pass in 0.30 s; `-- --ignored`: 0 tests, exit 0. Regeneration SKIPPED: local Python lacks mpmath; no network used. Node and Go are available to the gate. Strict Ruff and Clippy now pass; stdlib tuple comparison confirms no overlap at either precision.
| Id | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11 | yes | `call` in tests/sverif.rs runs each function at f32 and f64; fresh_points_f64 and fresh_points_f32 pass, including gamma 1 + 2^-12 and Mach 1 + 2^-10 |
| D1.14 | yes | stub grep empty |
| D3.1, D3.3 | SKIPPED | F1: named tests check selected functions, not every floating argument at both types |
| D3.14 | yes | rows above the type maximum give NoValue |
| D4.1, D4.3, D4.7 | SKIPPED | F1: round_trips_and_gas_law covers gas law and pressure inverses, not every identity or inverse |
| D7.5 | yes | new tests run in 0.3 s; no log file, no board read |
| D7.6 | SKIPPED | Full gate exits 1 at the final XLL Wine harness: server-directory creation reports `Read-only file system`. Earlier stages pass, including MATLAB packaging with external TMPDIR. Isolated/unset XDG_RUNTIME_DIR and explicit WINESERVER give the same failure; no GATE GREEN observed. See F1 |
| D1.12, D1.13, D1.15, D1.16, D1.17, D2.12, D2.13, D2.14, D3.2, D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.10, D3.11, D3.12, D3.13, D3.15, D3.16, D4.2, D4.4, D4.5, D4.6, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19, D5.1, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.10, D5.11, D5.12, D5.13, D5.14, D5.15, D5.16, D5.17, D5.18, D5.19, D6.1, D6.2, D6.3, D6.4, D6.5, D7.1, D7.2, D7.3, D7.4 | SKIPPED | see F1; D6 has only `check_fn_docs: ok`, D5 only that the binding replay files exist |
SVERIF: B 2026-12-06 9e21fd1222b69b268060e5c65c768128ef724c2e

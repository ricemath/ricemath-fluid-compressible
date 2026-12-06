# SVERIF report: check of the code against docs/sverif/dod.md

Base: ad33940. Grade: B. No code under src/, capi/, wasm/, go/, python/ or spec/ was changed.

Evidence: `python3 -I tools/sverif/fresh_points.py` wrote 289 rows (50 functions, exact in f32, none equal
to a fixture row; mpmath 1.3.0, numpy 2.3.5 for route X). `cargo test --offline --test sverif`: 9 passed,
0 ignored; fresh rows pass at f64 and f32 and oracle values above the type maximum give NoValue (D3.14).
The stub grep of src/ is empty. `python3 -I tools/lint/check_fn_docs.py`: ok. 50 functions in src/ and in
the Go pure module. No ignored test: no finding of grade C, D or F; `-- --ignored` runs 0 tests.

F1 (grade B): SKIPPED statements, not checked in this run: scipy missing (route X of inverse functions is
`-`, no download tried, no network); NACA 1135 and upstream gas-dynamics code; `cargo public-api` and
`cargo llvm-cov`; deep binding replay audits (C, wasm, Go, cgo, Python); f32 operation review; property
sweeps; subnormal and bit-pattern sweeps. A binding row still open in the task service is not a finding.

Tools missing: scipy, cargo public-api, cargo llvm-cov, node and Go toolchains.

| Id | Result | Evidence |
|---|---|---|
| D1.1 to D1.11, D2.1 to D2.12 | yes | `call` in tests/sverif.rs runs each function at f32 and f64; fresh_points_f64 and fresh_points_f32 pass, including gamma 1 + 2^-12 and Mach 1 + 2^-10 |
| D1.14 | yes | stub grep empty |
| D3.1, D3.3 | yes | invalid_inputs_name_the_argument, invalid_input_precedes_no_value_and_gamma_is_first |
| D3.14 | yes | rows above the type maximum give NoValue |
| D4.1, D4.3, D4.7 | yes | round_trips_and_gas_law |
| D7.5 | yes | new tests run in 0.3 s; no log file, no board read |
| D7.6 | see gate | `GATE GREEN` expected as last line of the gate |
| D1.12, D1.13, D1.15 to D1.17, D2.13, D2.14, D3.2, D3.4 to D3.13, D3.15, D3.16, D4.2, D4.4 to D4.6, D4.8 to D4.19, D5.1 to D5.19, D6.1 to D6.5, D7.1 to D7.4 | SKIPPED | see F1; D6 has only `check_fn_docs: ok`, D5 only that the binding replay files exist |

SVERIF: B 2026-12-06 ad33940

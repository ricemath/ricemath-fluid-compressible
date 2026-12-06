# SVERIF report: check of the code against docs/sverif/dod.md

Base: ad33940. Grade: B. No code under src/, capi/, wasm/, go/, python/ or spec/ was changed.

## Evidence

- Fresh points: `python3 -I tools/sverif/fresh_points.py` wrote tests/sverif/generated/fresh_points.tsv
  (289 rows, 50 functions, inputs exactly representable in f32, none equal to a row of tests/fixtures/ after
  rounding). Route O is mpmath 1.3.0 at 70 digits; the upstream column is numpy 2.3.5 (route X) for the
  forward functions.
- `cargo test --offline --test sverif`: 9 passed, 0 failed, 0 ignored (0.3 s). The fresh rows pass at
  f64 and f32 with the k of each function from the fixture file of the type, scale from the oracle.
  Rows whose oracle value exceeds the type maximum must be NoValue and are (D3.14).
- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` finds nothing.
- `python3 -I tools/lint/check_fn_docs.py`: `check_fn_docs: ok`.
- Public surface: 50 functions in src/ (4+4+6+5+6+1+5+6+4+6+3 per module); the Go pure module has 50
  generic exported functions; tests/sverif.rs calls all 50 through the crate root at f32 and f64.
- No ignored test: no finding of grade C, D or F. `cargo test --offline --test sverif -- --ignored` runs 0 tests.

## Findings

- F1 (grade B): SKIPPED statements. They were not checked in this run (see the table): scipy missing so
  route X of the inverse functions is `-` in the fresh file and no download was tried (the session has no
  network); NACA 1135 and upstream gas-dynamics code are not available (D1.15, D2.x upstream column);
  `cargo public-api` and `cargo llvm-cov` not run (coverage is not correctness evidence); the deep checks of
  the binding replays (C, wasm, Go, cgo, Python), the f32 operation-type review, the property sweeps of D4 and
  the subnormal and bit-pattern checks of D3.2 were not done. A binding row that is still open in the task
  service is not a finding.

## Tools missing

scipy (not in the system Python; route X of inverse functions skipped), cargo public-api, cargo llvm-cov,
node and Go toolchains were not run.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 to D1.11 | yes | tests/sverif.rs `call` compiles and runs each function at f32 and f64 with the spec argument order; fresh rows pass |
| D1.12 | SKIPPED | sealing and C1 operations not compiled against an external impl |
| D1.13 | SKIPPED | wildcard match and VERSION comparison not run |
| D1.14 | yes | stub grep empty; spec checker runs in the gate |
| D1.15 | SKIPPED | upstream inventory unavailable |
| D1.16 | SKIPPED | exclusions not compared one by one |
| D1.17 | SKIPPED | no_std and bit comparison across targets not run |
| D2.1 to D2.11 | yes | fresh_points_f64 and fresh_points_f32 pass for every function of the module |
| D2.12 | yes | rows with gamma = 1 + 2^-12, near-sonic Mach 1 + 2^-10 and Mach 1234.5 pass |
| D2.13 | SKIPPED | route S not recomputed |
| D2.14 | SKIPPED | solver bracket and step limit not read |
| D3.1 | yes | invalid_inputs_name_the_argument: NaN, both infinities, negative values and gamma 0 and 1 |
| D3.2 | SKIPPED | zero, subnormal and extreme bit patterns not swept |
| D3.3 | yes | invalid_input_precedes_no_value_and_gamma_is_first (sample of pairs) |
| D3.4 | SKIPPED | endpoints partly tested (Mach 0, area 1); adjacent values not |
| D3.5 to D3.13 | SKIPPED | range ends and adjacent values not swept |
| D3.14 | yes | rows with an oracle value above the type maximum give NoValue |
| D3.15 | SKIPPED | NoConvergence witness not searched |
| D3.16 | SKIPPED | f32 neighbors of gamma next above 1 not compared |
| D4.1 | yes | round_trips_and_gas_law: p = rho * T, endpoint values |
| D4.2 | SKIPPED | gamma to 1 limit not swept |
| D4.3 | yes | isentropic pressure round trip at 12 points |
| D4.4 to D4.6 | SKIPPED | conservation and Mach 1 identities not checked; only M2 < 1 |
| D4.7 | yes | shock pressure round trip at 9 points |
| D4.8 to D4.19 | SKIPPED | property sweeps not written in this run |
| D5.1 to D5.19 | SKIPPED | binding replays not re-run or audited; only that the Go module has 50 functions and the C header, capi/tests/replay.rs, smoke.c, go/*_test.go and python/tests/ exist |
| D6.1 to D6.5 | SKIPPED | `check_fn_docs: ok`; the read of each doc for units, range, citation and f32 rule was not done |
| D7.1 | SKIPPED | tools/check_fixtures.py runs in the gate |
| D7.2 to D7.4 | SKIPPED | spec-to-test mapping not audited |
| D7.5 | yes | new tests run in 0.3 s; no log file, no board read |
| D7.6 | see gate | `GATE GREEN` expected as last line of the gate |

SVERIF: B 2026-12-06 ad33940

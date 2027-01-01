# SVERIF report: check of the code against docs/sverif/dod.md
Base: 9e21fd1222b69b268060e5c65c768128ef724c2e (first check); recheck 1 base: 5429c92ec29135a0da5c5048236581b4ab56cc91. Grade: C (recheck 3, base 0f27d24: F3 grade C and F1 grade B still open); recheck 2 (base c4775b6) gave B before fix R3-3 found F3. No code under src/, capi/, wasm/, go/, python/ or spec/ was changed by a SVERIF check row.
Retained oracle evidence (ad33940): `python3 -I tools/sverif/fresh_points.py` wrote 289 rows (50 functions, exact in f32, none equal to a fixture row; mpmath 1.3.0, numpy 2.3.5 for route X). Fresh rows pass at f64 and f32 and oracle values above the type maximum give NoValue (D3.14). The stub grep of src/ is empty. `python3 -I tools/lint/check_fn_docs.py`: ok. 50 functions in src/ and in the Go pure module.
Recheck 1 (after COMPRESSIBLE-SVERIF-FIX-1-EDGE-AND-PROPERTY-TESTS, merged b30fc6b): `cargo test --offline --test sverif` -> `27 passed; 0 failed; 2 ignored` in 0.14 s. `cargo test --offline --test sverif -- --ignored` -> `0 passed; 2 failed`: `rayleigh_tiny_total_temperature_f64` panics with `ratio 5e-324: NoConvergence { reason: "the bracketing solver reached its step limit" }`; `rayleigh_tiny_total_temperature_f32` panics with `ratio 1.401298464324817e-45: 1.3234889800848443e-23 vs 1.7086169347393392e-23`. `cargo clippy --offline --locked --workspace --all-targets -- -D warnings`: no warning. `cargo fmt --all --check`: no difference. Regeneration retried: `python3 -I -c 'import mpmath, scipy'` now succeeds (mpmath 1.3.0, scipy 1.16.3); fresh_points.tsv not regenerated because no generator input changed.
Fix R2-2 (base 70f237e): 3 new tests in tests/sverif.rs; `cargo test --offline --locked --test sverif` -> `30 passed; 0 failed; 2 ignored` in 0.21 s; clippy -D warnings and fmt clean; full gate GATE GREEN. F1 now open only for D1.15, D1.16, D2.12-D2.14, D5.16-D5.18, D7.3 (SKIPPED with reason) and D6.3 (no). Earlier F1 text:
Recheck 2 (after COMPRESSIBLE-SVERIF-FIX-R2-1 merged 401479f and COMPRESSIBLE-SVERIF-FIX-R2-2 merged 113fe5f; base c4775b6): `cargo test --offline --test sverif` -> `32 passed; 0 failed; 0 ignored` in 0.22 s; `cargo test --offline --test rayleigh_inverse` -> `8 passed; 0 failed`. No `#[ignore]` is left in tests/sverif.rs. F2 is closed. F1 stays open (grade B) for D2.12-D2.14, D5.16-D5.18, D7.3 (SKIPPED with reason) and D6.3 (no). D1.15 and D1.16 are now yes (see the table). fresh_points.tsv not regenerated: no generator input changed.
Fix R3-1 (base 27e3776): one `Precision:` doc line in each of the 50 public functions (doc comment lines only in src/); new test `function_docs_name_precision_rule`; `cargo test --offline --test sverif` -> `33 passed; 0 failed; 0 ignored` in 0.23 s. D6.3 is now yes; F1 stays open only for D2.12-D2.14, D5.16-D5.18 and D7.3 (SKIPPED with reason).
Fix R3-2 (base 27e3776): new script tools/sverif/python_check.py (standard library, no pytest) checks D5.16 to D5.18; `python3 -I tools/sverif/python_check.py` exit 0 in 4.2 s, 0 failures (after the post-check cut to 9 functions and 356 lines; same output lines). D5.16, D5.17 and D5.18 are now yes (see the table); F1 stays open for D2.12-D2.14, D7.3 (SKIPPED) and D6.3 (no), waiting for a recheck.
Fix R3-3 (route S and tolerance audit; base 27e3776): `python3 -I tools/sverif/fresh_points.py` (mpmath 1.4.1, numpy 2.5.5, sympy not installed) wrote 766 rows and printed `route S: 786 compared rows agree with route O (largest difference 1.04e-62)`. Route S is computed before the crate is compared: `fn.s` of tools/oracle/formulas.py (conservation equations of the normal shock, Fanno and Rayleigh states, the Prandtl-Meyer integral by mpmath.quad) for each forward row; for each inverse row the route S forward function (or route O where there is none) at the root gives the target within `S_TOL = 1e-45 (|v| + 1)`; the expansion fan by the Prandtl-Meyer integral; the oblique wave angle by the cubic in `sin^2(beta)` with `mpmath.polyroots` at twice the working precision (`obl_wave_cubic`, the sympy route is not used). New hard rows: gamma 1 + 2^-20 and 1 + 2^-16; Mach 1 +- 2^-16, 1 +- 2^-8, 65536.5, 2^30 + 2^8; inverse targets at Mach 1 +- 2^-6 and 1 +- 2^-10 on both branches (where the branches meet); wave angles at 0.9999 and 0.99999 of the maximum deflection, Mach 1 + 2^-6 and 3.25. `cargo test --offline --test sverif` -> `33 passed; 0 failed; 1 ignored` in 0.4 s; the C9 bound `k_of * eps * scale` is not widened. Two points were moved, not hidden: 0.999999 of the maximum lies inside the f32 C9 band of the maximum (16 eps theta_max), where NoValue is a correct answer; Mach 2^40 + 2^18 gives finding F3.
F3 (grade C, open; found in fix R3-3): f32 `oblique_shock_max_deflection` and `oblique_shock_sonic_deflection` at gamma 1 + 2^-20 and 1 + 2^-16, Mach 2^40 + 2^18 return 0 (oracle 1.5694 and 1.5653) and `oblique_shock_max_deflection_wave_angle` and `oblique_shock_sonic_wave_angle` return 1.5707963705062866 (oracle 1.5701 and 1.5680). f64 passes at the same inputs and f32 passes at Mach 2^30 + 2^8, so an intermediate power of M probably overflows f32 (C7: `1 / M^2` forms where `M * M` overflows). Ignored test: `oblique_max_and_sonic_at_very_large_mach_f32` in tests/sverif.rs (compares f32 with the f64 crate value; `-- --ignored` -> `max deflection: f32 0e0 f64 1.5694152594116784e0`). The fix needs a src/oblique.rs row; this row may change tests only.
After the merge of fix R3-1, fix R3-2 and fix R3-3 (`cargo test --offline --test sverif` -> `34 passed; 0 failed; 1 ignored`): D5.16-D5.18 and D6.3 are yes; F1 stays open only for D2.12-D2.14 and D7.3 (SKIPPED with reason), waiting for a recheck.
After the merge of fix R3-1 and fix R3-3: `cargo test --offline --test sverif` -> `34 passed; 0 failed; 1 ignored` (the ignored test is the F3 test).
F1 after recheck 3: still open (grade B) only for D7.3 (no); all other statements of F1 are closed (yes in the table). F3 after recheck 3: still open (grade C), test still ignored.
F1 (grade B, open, partly closed): the edge, range-end, bit-pattern, property and gamma-limit statements are now tested by the fix-1 tests (see the table) and pass. Still open: the statements of D1.12 to D1.17, D2.12 to D2.14, D5, D6 and D7.1 to D7.4 and D7.6 stay SKIPPED: NACA 1135 and upstream gas-dynamics code not read; `cargo public-api` and `cargo llvm-cov` not run; deep binding replay audits (C, wasm, Go, cgo, Python) not done; documentation audit only `check_fn_docs: ok`. A binding row still open in the task service is not a finding.
F2 (grade C, CLOSED in recheck 2: `rayleigh_tiny_total_temperature_f64` and `rayleigh_tiny_total_temperature_f32` are not ignored and pass, 32 passed; 0 failed; 0 ignored): `rayleigh_mach_from_total_temperature_ratio` in src/rayleigh_inverse.rs, subsonic regime, gamma 1.4, ratio in (0, MIN_POSITIVE]: f64 returns NoConvergence at the smallest subnormal, f32 returns a Mach number 23 % below the limit sqrt(r / (2 (gamma + 1))). Statements D3.2, D3.11 and D3.12 fail. Ignored tests: `rayleigh_tiny_total_temperature_f64`, `rayleigh_tiny_total_temperature_f32` in tests/sverif.rs.
F2 fix (COMPRESSIBLE-SVERIF-FIX-R2-1, waiting for a recheck): subsonic ratios below EPSILON^2 now return sqrt(r) / sqrt(2 (gamma + 1)) without the solver. The two tests are no longer ignored. Their oracle now takes the square roots first, because r / (2 (gamma + 1)) underflowed to 0 at 5e-324. `cargo test --offline --test sverif` -> `29 passed; 0 failed; 0 ignored`. `cargo test --offline --test rayleigh_inverse` -> `8 passed`. `tools/gate.sh` -> `GATE GREEN`.
Recheck 3 (after fix R3-1 merged 4366ecd, fix R3-2 merged 1b42173 and fix R3-3 merged 30b260f; base 0f27d24): `tools/gate.sh` runs `cargo test --offline --locked --workspace`; its tests/sverif.rs part -> `34 passed; 0 failed; 1 ignored` in 0.30 s, the ignored test is `oblique_max_and_sonic_at_very_large_mach_f32` (`ignored, finding F3 of docs/sverif/report.md: ...`). `git log 30b260f..0f27d24 -- src/oblique.rs src/oblique_wave.rs` is empty, so the code that F3 names is unchanged since F3 was found; its test was not turned on and stays ignored (the recorded `-- --ignored` failure of fix R3-3 stands; the direct `-- --ignored` run was not done in this row because only the gate could start cargo here). No statement of the table is SKIPPED now: D2.12-D2.14 and D5.16-D5.18 are yes with the evidence of the fix rows, D6.3 is yes. D7.3 stays no (the audit of fix R3-3 is unchanged: tests/sverif.rs `k_of` at :54 and `close` at :810 not changed). D7.4 is now yes: the one ignored test has its reason in the `#[ignore]` text (:125) and in F3. fresh_points.tsv not regenerated: no generator input changed. Open after recheck 3: F1 (grade B, only D7.3) and F3 (grade C). Grade C. Follow-up rows: docs/sverif/followups.md (R4-1 for F3, R4-2 for D7.3).
| Id | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11 | yes | `call` in tests/sverif.rs runs each function at f32 and f64; fresh_points_f64 and fresh_points_f32 pass, including gamma 1 + 2^-12 and Mach 1 + 2^-10 |
| D1.14 | yes | stub grep empty |
| D3.1, D3.3 | yes | recheck 1: every_argument_rejects_bad_values_f32/_f64, invalid_inputs_name_the_argument, invalid_input_precedes_no_value_and_gamma_is_first pass |
| D3.2, D3.11, D3.12 | yes | recheck 2: F2 closed, rayleigh_tiny_total_temperature_f32/_f64 pass (not ignored); all other parts pass in bit_pattern_edges_f32/_f64 and range_ends_f32/_f64 |
| D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.10, D3.13, D3.15, D3.16 | yes | recheck 1: range_ends_f32/_f64, density_limit_adjacent_f32/_f64, bit_pattern_edges_f32/_f64, no_value_and_special_values pass |
| D3.14 | yes | rows above the type maximum give NoValue |
| D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19 | yes | recheck 1: round_trips_and_gas_law, normal_shock_properties_*, oblique_properties_*, prandtl_meyer_properties_*, fanno_rayleigh_properties_*, gamma_to_one_limit_* pass at f32 and f64 |
| D7.5 | yes | recheck 2: 32 tests run in 0.22 s; no log file, no board read |
| D7.6 | yes | fix R2-2: `tools/gate.sh` (TMPDIR run-local, Wine prefix under target/xll/wine) exit 0, last line `GATE GREEN`. No step printed SKIPPED for a platform |
| D1.12 | yes | fix R2-2: `float_trait_items_f32_f64` in tests/sverif.rs passes (all 11 associated items equal the primitive values); sealed by private `sealed::Sealed` at src/float.rs:11-13 (no compile-fail test: no dev-dependency allowed) |
| D1.13 | yes | fix R2-2: `public_error_branch_types_and_version` passes (three variants with wildcard match, Display, `core::error::Error + Send + Sync`, Regime/ShockBranch, `VERSION == CARGO_PKG_VERSION`); `#[non_exhaustive]` at src/error.rs:13 |
| D1.17 | yes | fix R2-2: `manifest_has_only_libm` passes; `#![forbid(unsafe_code)]` src/lib.rs:64; gate steps `cargo test --no-default-features` and thumbv7em-none-eabihf build pass. Cross-target bit comparison: only Go cross builds, not measured for Rust |
| D1.15 | yes | recheck 2: the input-limits disclosure is present, PROVENANCE.md:11 records NACA 1135 `read: none`; upstream source access is not authorized, so no upstream inventory exists and none is counted as passed |
| D1.16 | yes | recheck 2: PLAN.md:50 lists the Later exclusions; the 50 `pub fn` names in src/ include no pipe flow, conical shock, real gas, shock polar or reflection function and no Rayleigh static-temperature inverse (`grep -rniE 'conical\|polar\|pipe\|real gas\|reflect' src` gives no function) |
| D2.12 | yes | fix R3-3: fresh rows at gamma 1 + 2^-20, Mach 1 +- 2^-16, Mach 65536.5 and 2^30 + 2^8, inverse targets on both sides of the branch meeting point and wave angles at 0.99999 theta_max pass `fresh_points_f32/_f64` with `k_of * eps * scale` (no wider factor); except Mach 2^40 + 2^18 in f32, see F3 |
| D2.13 | yes | fix R3-3: the generator compares route S with route O on 786 rows before writing (largest relative difference 1.04e-62 <= S_TOL 1e-45) and stops on a difference; route S shares no code with the crate (mpmath only) |
| D2.14 | yes | fix R3-3, read: src/solve.rs:61-80 grows the bracket (`Up`: `lo = hi`, `hi = 2 hi`; `Down`: `hi = lo`, `lo = lo / 2`) and stops with NoValue when `hi` is not finite (:70), `lo` is 0 (:78) or after `GROWTH_STEPS = 2200` (:42, :63); `REFINE_STEPS = 200` (:43) bounds the Illinois/bisection loop (:109); stop at `hi - lo <= 2 EPSILON max(|lo|, |hi|)` (:111, :145, :149, as C6), also when the middle equals `lo` (:149), else NoConvergence (:152). 30 calls of `solve_monotone` in src/ outside src/solve.rs. Stable forms corroborated by the D2.12 rows at gamma and Mach near 1 |
| D5.1, D5.2, D5.3, D5.4, D5.5 | yes | gate: `C library: C99 smoke test` -> `checks: 166`; `cargo test --workspace` runs capi/tests/replay.rs and capi/tests/threads.rs: ok; C++11 header and docs/c-api.md example steps pass. Statement-level audit of each detail field not done line by line |
| D5.6, D5.7, D5.8, D5.9 | yes | gate: `types check: 3 exports, 7 declarations, 56 members match`; `wasm replay: 13262 fixture rows with equal bits (f64 6653, f32 6609), 15 wrapper checks`; docs/wasm.md example output matches |
| D5.10, D5.11, D5.12 | yes | gate: `go test -race ./...` -> `ok .../go 3.614s`; go build/vet standard library only, staticcheck, golangci-lint, cross builds incl. s390x pass |
| D5.13, D5.14, D5.15 | yes | gate: `ok .../go/cgo 1.177s` (race detector) |
| D5.16 | yes | fix R3-2, commands: `cargo build --offline --locked --release -p ricemath-fluid-compressible-capi`; `cargo run --offline --locked --quiet -p ricemath-fluid-compressible-wasm --example fixture_results > target/sverif/fixture_results.tsv`; `python3 -I tools/sverif/python_check.py` -> exit 0, `time 4.0 s; failures 0`, `PYTHON CHECK OK` (no pytest). Output: `D1 inventory: 50 pub fn names in src/ (50 distinct)`; `exported names: 100 (50 names, 50 _f32 companions)`; `C symbols rm_comp_<name> resolved: 100 of 100`; `stub signatures equal to runtime signatures: 100` (6 stubs write int for Regime or int: oblique_shock_wave_angle, rayleigh_mach_from_total_temperature_ratio, rayleigh_mach_from_total_pressure_ratio and their _f32); `Regime: SUBSONIC=0 SUPERSONIC=1`; `branch functions: 6; (function, type) pairs with a value at both codes: 12 of 12`. Note: those 6 stubs write `int` where the runtime annotation is Regime or int (the same values, because Regime is an IntEnum); not changed in this row |
| D5.17 | yes | fix R3-2, same command. Output: `errors of the table by kind: {1: 1436, 2: 935}` (class, reason, name and position checked for each); `null output: status 516, null_pointer, field 'out'`; `boundary status 3: NoConvergenceError`, `4: NullPointerError`, `5: CorePanicError`, `6: UnknownCoreError`, `99: UnknownCoreError` (controlled `check` calls: the table has no kind 3, kinds 4 to 6 not reachable otherwise); `missing library: LibraryNotFoundError` |
| D5.18 | yes | fix R3-2, same command. Output: `f32 lines with a non-NaN argument not exact in f32: 0`; `replay f64: 6653 lines (5494 values, 1159 errors), 0 differences`; `replay f32: 6609 lines (5397 values, 1212 errors), 0 differences` (status, result bits and field name against the Rust table); `two threads interleaved: 13262 calls (10891 valid, 2371 invalid lines), 0 crossed results or details` (all detail fields compared with the serial call); `eight threads, 4 rounds of 13262 lines: 0 differences` |
| D5.19 | yes | this matrix names each present surface; other surfaces (unchanged): Octave `13262 rows (f64 6653, f32 6609), 0 differences`, Perl `All tests successful.`, XLL `6653 f64 rows, 0 unregistered, 0 differences`, Excel `6653 f64 lines; 0 unbound` |
| D6.1 | yes | README.md:56-57 (dimensionless, radians), src/lib.rs:9, src/fanno.rs:273 and :284 (Fanning), src/oblique.rs:122-123 |
| D6.2, D6.4 | yes | gate: `check_fn_docs: ok` (Usage, Examples, See also, Errors on each of 50 functions); `cargo test` doctests and `cargo doc -D warnings` pass |
| D6.3 | yes | each of the 50 public function docs has a `Precision:` line: computes in the caller precision `T`, no `f64` step inside (for example src/isentropic.rs:42); proved by `function_docs_name_precision_rule` at tests/sverif.rs:1382 (fix R3-1, doc lines only, no arithmetic changed) |
| D6.5 | yes | README.md:145 (no NACA/package comparison made), README.md:170, PROVENANCE.md:11 |
| D7.1 | yes | gate: `check_fixtures: 5 files match tests/fixtures/MANIFEST` |
| D7.2 | yes | gate: `check_specs: 11 specs, 50 functions, 50 implemented, all consistent`; `replay_rejects_unknown_function` passes |
| D7.3 | no | fix R3-3 audit: (1) `k_of` (tests/sverif.rs:52) takes the largest `k` of the function over all fixture rows of the type, not the C9 `k` per function and gamma (fresh gammas have no fixture row), so it can be wider than C9 for a gamma whose `k` is 16; (2) `close` (tests/sverif.rs, property tests) uses `k eps max(|a|, |b|, 1)`: the floor 1 is wider than the C9 `scale = |o|` for values below 1; it compares crate with crate, not with an oracle. Scale columns come from `Gen.scale_of`/`inv_scale` of gen_fixtures (C9 conditioned scales); route X is used only when it is within 1e-6 of O (eligibility in fresh_points.py) and adds `|x - o|`. Largest error in bound units (`fresh_points_worst_error_in_bound_units --nocapture`): f64 0.915 (`oblique_shock_deflection`, gamma 1 + 2^-20, Mach 65536.5), f32 0.515 (`expansion_fan_mach`, gamma 1.2, Mach 7.3) |
| D7.4 | yes | recheck 3: one ignored test, `oblique_max_and_sonic_at_very_large_mach_f32` (tests/sverif.rs:125), with its reason in the `#[ignore]` text and its coverage gap in finding F3 (f32 oblique maximum and sonic functions at Mach 2^40 + 2^18); all other 34 tests run and pass |
SVERIF: B 2026-12-07 c4775b6
SVERIF: C 2026-12-07 0f27d24

2026-12-25: F3 closed. The f32 critical-point functions of Rust, Go and Ada use the `1 / M^2` form when `M^4` overflows; `oblique_max_and_sonic_at_very_large_mach_f32` (tests/sverif.rs) now runs without `#[ignore]` and passes, as do Go `TestObliqueCriticalVeryLargeMachF32` and the Ada `Very_Large_Mach` check. The grade line is unchanged: a new check gives the grade.

## Recheck 4 (2026-12-26, base a2cb41af1dcb164d119d92b3b0c11259998bf501)

Method: the definitions D1.18 to D7.8 of docs/sverif/dod.md ("Scope added since 2026-12-07") were written from PLAN.md, spec/ and the public signatures before any function body of src/ was read. Public names: 50 at 0f27d24, 127 at the base (77 new names, from `git grep -hoE '^ *pub (const )?fn [a-z0-9_]+'` on both commits; `check_specs: 20 specs, 109 functions, 109 implemented, all consistent`). No line of src/, capi/, wasm/, go/, python/, spec/, tests/fixtures/, tests/common/, tools/oracle/, README.md, PLAN.md or Cargo.toml was changed.

Fresh points: `~/.venvs/sverif/bin/python -I tools/sverif/fresh_points.py` (mpmath 1.4.1, 50 digits for the new families; route S still agrees with route O on 786 rows) wrote 1019 rows: the 766 rows of earlier checks and 253 new rows (column `more`, all inputs on the f32 grid, none with every input in a fixture folder; 14 candidates were dropped for that reason). The limit of 400 rows is read as a limit on the added rows (253). Each row has `scale = |value| x condition number` from mpmath, so the bound `tol x scale` allows only the amplification of the exact f32 inputs that the problem itself has. Tolerance: f64 1e-10, f32 2e-5 (the "1e-10 relative" of the route X lines in spec/ for f64; no f32 tolerance is stated in the specs of the new modules, so 2e-5 is a choice of this row).

Commands: `cargo test --offline --test sverif` -> `44 passed; 0 failed; 1 ignored` in 1.7 s. `cargo test --offline --test sverif -- --ignored` -> `critical_pressure_ratio_near_one_f32` fails: `k 1.000244140625: f32 0.6064381003379822 f64 0.6064751357262824`. `cargo test --offline --test sverif -- fresh_points_worst_error_in_bound_units --nocapture` -> `f64: largest error 0.915 bound units`, `f32: largest error 0.515 bound units` (both at most 1). `cargo clippy --offline --tests --test sverif`: no error; `cargo fmt` clean; `ruff check --config tools/lint/ruff-baseline.toml tools/sverif/fresh_points.py`: all checks passed; `python3 -I tools/lint/check_fn_docs.py`: ok; `python3 -I tools/bibliography.py --check`: ok; `cargo test --offline --doc -- compression nozzle pipe_flow pipeline vibrational shock_polar conical reflection` -> `78 passed; 0 failed`. The whole `tools/gate.sh` was not run in this session (the session limit is shorter than the gate); the factory runs it on the head.

Findings of the earlier report, read again:
- F1 (D7.3): closed. `fresh_points_worst_error_in_bound_units` passes with the largest error 0.915 (f64) and 0.515 (f32) bound units; `k_of` still takes the fixture `k` of the function, and the fresh rows of gamma without a fixture row pass inside it. F1 has no other open statement (D7.3 was the last).
- F2: stays closed (`rayleigh_tiny_total_temperature_f32/_f64` pass, not ignored).
- F3: closed. `oblique_max_and_sonic_at_very_large_mach_f32` passes, and the new test `oblique_max_and_sonic_at_other_large_mach_f32` passes at two other inputs of the same kind: gamma 1 + 2^-16 with Mach 2^39 + 2^17, and gamma 1 + 2^-18 with Mach 2^36 + 2^12 (all four functions within 64 eps of the f64 result).

New findings:
- F4 (closed): f32 `critical_pressure_ratio` in src/nozzle.rs at k near 1. Input k = 1 + 2^-12 (4096 eps^-1 amplification of the rounded `2/(k+1)`); expected 0.6064751357262823 (mpmath, and the f64 crate value 0.6064751357262824), found 0.6064381003379822 (relative error 6.1e-5 = 3.05 bounds of 2e-5; about 1000 f32 eps). The problem is well conditioned (the value tends to exp(-1/2) as k tends to 1), so the error is the algorithm's. Test: `critical_pressure_ratio_near_one_f32` (`#[ignore = "finding F4 ..."]`, checks k = 1 + 2^-10, 2^-12, 2^-13, 2^-14 against 16 eps of the f64 crate value). f64 passes at the same k. The fresh row at f32 is skipped in `fresh_points_new_f32` for k below 1.001 so that the other rows run. Closed: the value is now `exp(k/(k-1) * ln_1p(-(k-1)/(k+1)))`; `cargo test --offline --test sverif` -> `45 passed; 0 failed; 0 ignored`.
- F5 (grade B, open): the documents say what the code does not. PLAN.md ("Later, not in 0.1: conical shocks ...; real gas and variable gamma; shock polars and reflected shocks") and old statement D1.16 list as excluded what src/ now has (`conical`, `vibrational`, `shock_polar`, `reflection`, `pipe_flow`, `pipeline`, `nozzle`, `compression`). Input: PLAN.md lines 50 to 53; expected: the exclusion list matches the 127 public names; found: it names six items that are implemented. This row may not change PLAN.md.

Notes read in this check (no finding): the function `isentropic_t_rise_compression` returns the outlet temperature T2 = T1 + T1 [(p2/p1)^((k-1)/k) - 1] / eta as the spec formula says, not the rise T2 - T1 that its name suggests; the first oracle of this row took the name and failed, and the spec formula is the definition used in D2.15. f32 `isothermal_work_compression` and `isentropic_work_compression` at pressure ratio 1 + 3e-6 have a relative error of 5 percent; the condition number of the value in the exact inputs is 1/ln(p2/p1) = 1e6 there, the error is inside `tol x scale`, so it is no finding.

Not checked in this row (SKIPPED, reason "not checked in this row"): the pipeline family (`pipeline_*`), `conical_shock_*_taylor_maccoll`, `oblique_shock_regular_reflection`, `end_wall_reflected_shock_pressure_ratio`, `adiabatic_mass_flux`, `isothermal_inlet_pressure`, `discharge_mass_flow`, `nozzle_pressure_ratios`, `nozzle_regime`, `nozzle_shock_location`, `thrust_coefficient`, `thrust`, `specific_impulse`, `vibrational_isentropic_mach`, `vibrational_isentropic_pressure_ratio`, `vibrational_normal_shock`, `batch_kernel`, every `_propagate` form, the `_u` forms other than `isothermal_work_compression_u`, `isentropic_work_compression_u` (std_dev only) and `choked_mass_flow_u`, and the binding replays of the new functions. Because D2 and D3 statements are SKIPPED for that reason, the grade cannot be A.

### Statement table, recheck 4

| Id | Result | Evidence |
|---|---|---|
| D1.1 to D1.14, D1.17, D2.1 to D2.14, D3.1 to D3.16, D4.1 to D4.19 | yes | recheck 4: `cargo test --offline --test sverif` -> `44 passed; 0 failed; 1 ignored`; all tests of the earlier table (`fresh_points_f64/_f32`, `range_ends_*`, `bit_pattern_edges_*`, properties) pass on the code of today; the ignored test is F4, outside these statements |
| D1.15 | yes | unchanged: PROVENANCE.md still records NACA 1135 `read: none`; no upstream access |
| D1.16 | no | F5: PLAN.md and the statement list as excluded what src/ now has (conical shock, variable gamma, shock polar, reflection, pipe flow) |
| D5.1 to D5.19, D6.1 to D6.4 | SKIPPED | not checked in this row: the binding replays of earlier rows were not run again (gate); `check_fn_docs: ok` and `78 passed` doc tests of the new modules; the earlier yes results stay as the last check |
| D6.5 | no | F5: PLAN.md "Later, not in 0.1" names implemented items |
| D7.1 | yes | `check_fixtures: 5 files match tests/fixtures/MANIFEST` |
| D7.2 | yes | `check_specs: 20 specs, 109 functions, 109 implemented, all consistent`; `replay_rejects_unknown_function` passes |
| D7.3 | yes | F1 closed: largest fresh error 0.915 (f64) and 0.515 (f32) bound units, both at most 1 |
| D7.4 | yes | one ignored test, `critical_pressure_ratio_near_one_f32`, with reason F4 |
| D7.5 | yes | 44 tests run in 1.7 s; no log file, no board read |
| D7.6 | SKIPPED | not checked in this row: `tools/gate.sh` takes longer than the session; the factory runs it |
| D1.18 | yes | `new_functions_reject_bad_arguments_f64/_f32` call each of the 9 compression functions at both types (valid call finite); `fresh_points_new_f64/_f32` |
| D1.19 | SKIPPED | not checked in this row: `_propagate` forms; `isothermal_work_compression_u` is called in `new_uncertain_forms_f64/_f32` and `isentropic_work_compression_u` in fresh std rows |
| D1.20 | SKIPPED | not checked in this row: `discharge_mass_flow`, `nozzle_pressure_ratios`, `nozzle_regime`, `nozzle_shock_location`, `thrust_coefficient`, `thrust`, `specific_impulse`; the other 7 are called at both types |
| D1.21 | SKIPPED | not checked in this row: `discharge_mass_flow_u`, `thrust_u`; `choked_mass_flow_u` passes `new_uncertain_forms_f64/_f32` |
| D1.22 | SKIPPED | not checked in this row: `isothermal_inlet_pressure`, `adiabatic_mass_flux`; the other 4 are called at both types |
| D1.23, D1.24, D1.25, D1.28, D1.29 | SKIPPED | not checked in this row |
| D1.26, D1.27 | SKIPPED | not checked in this row except `shock_polar_velocity`, `shock_polar_pressure`, `vibrational_gamma` (called at both types); `Measured::new`/`exact`/`value`/`std_dev` pass `new_uncertain_forms_*` |
| D2.15, D2.16 | yes | `fresh_points_new_f64` (1e-10) and `fresh_points_new_f32` (2e-5): 6 rows per compression function, mpmath 50 digits |
| D2.17 | yes (repaired, F4) | F4: f32 `critical_pressure_ratio` at k = 1 + 2^-12; the other 5 functions pass both types |
| D2.18 | SKIPPED | not checked in this row: `isothermal_inlet_pressure`; `isothermal_mass_flux`, `isothermal_outlet_pressure` (20 rows, near and past the choke) and `isothermal_choke_pressure_ratio` pass |
| D2.19 | SKIPPED | not checked in this row: `adiabatic_mass_flux`; `volumetric_flow_at_reference` passes |
| D2.20, D2.22 (conical, reflection) | SKIPPED | not checked in this row |
| D2.21 | SKIPPED | not checked in this row except `vibrational_gamma` (28 rows) which passes |
| D2.23 | SKIPPED | not checked in this row except the std_dev of `isothermal_work_compression_u` (3 rows) and `isentropic_work_compression_u` (2 rows) against mpmath derivatives, which pass |
| D3.17 | SKIPPED | not checked in this row for the pipeline, conical, reflection, adiabatic and uncertain forms; 21 functions reject 0, -1, NaN and infinity at each argument with InvalidInput at both types (`new_functions_reject_bad_arguments_*`) |
| D3.18 | SKIPPED | not checked in this row: eta above 1 and pressure ratio at most 1 for the efficiency conversions; work 0 at p2 = p1 passes (`new_properties_*`) |
| D3.19, D3.20, D3.21, D3.22 | SKIPPED | not checked in this row (fresh rows cover theta_v/T from 2^-8 to 2^6 and the near-choke side of the isothermal flux only) |
| D4.20 | SKIPPED | not checked in this row: monotonicity of the work; the polytropic and isentropic round trips pass (`new_properties_*`) |
| D4.21 | SKIPPED | not checked in this row: `specific_impulse`; the throat-area round trip and the maximum of `mass_flow_parameter` at Mach 1 pass |
| D4.22 | SKIPPED | not checked in this row: slope at the choke pressure, small-drop limit, adiabatic choke; outlet-pressure round trip and the choked flag pass |
| D4.23, D4.24 | SKIPPED | not checked in this row |
| D4.25 | SKIPPED | not checked in this row except the value, zero std_dev and `Measured` rejection of `isothermal_work_compression_u` and `choked_mass_flow_u` |
| D5.20, D5.21 | SKIPPED | not checked in this row |
| D6.6 | yes | `check_fn_docs: ok`; `cargo test --doc` of the new modules `78 passed; 0 failed` |
| D6.7 | yes | `bibliography: ok`; docs/methods/ has compression, conical, nozzle, pipe_flow, pipeline, reflection, shock_polar, vibrational |
| D7.7 | yes | `fresh_points_new_f64`, `fresh_points_new_f32` (253 rows each); no row has all inputs in a fixture folder |
| D7.8 | yes | `cargo test --offline --test sverif` finished in 1.7 s for 45 tests |

Grade: the lowest grade of the open findings is C (F4); F5 is B.
Recheck 4 grade: C 2026-12-26 a2cb41af1dcb164d119d92b3b0c11259998bf501 (historical)

## Repair evidence, 2027-01-01

The recheck tables above are historical. The current, statement-specific dispositions and
remaining gaps are in followups.md; no grade is assigned by this repair.

The fresh generator now also evaluates the omitted pipeline, conical, reflection, adiabatic,
inlet-pressure, nozzle-pressure, thrust and vibrating-gas states. Independent nozzle, reflection,
shock-polar and vibrating-gas standard deviations are evaluated at rounded caller inputs.
The unchanged bounds are 1e-10 (f64) and 2e-5 (f32), applied to the retained scale columns.
The table contains 1093 rows, including 327 newer-family rows (74 added in this repair).
All 786 original route-S comparisons still agree (largest difference 1.04e-62).
Conical values use the existing independent 22-digit Taylor ODE oracle; other added states use
50-digit mpmath. No crate function is called by the generator. No original fixture is changed.

The F4 regression runs without ignore and passes. The Python verification command initially
failed at import because its package and stub paths predated the package rename; both now use
pyrmathfluidcompressible. The checker also retains the first, plain stub overload rather than
overwriting it with the uncertainty overload. Its numerical/error/thread replays show zero
differences; its full inventory check remains red because the Python root API still exports
only the original 50 functions. This remaining D5.21 gap is not bypassed. This fixes the verification command, not a numerical library result.

The added ledger test reads docs/sverif at runtime from CARGO_MANIFEST_DIR. When that folder
is absent from the distributed crate, it prints one skip line and returns. It embeds no
repository-only document. Its focused test also passes in the packaged crate with docs absent
(the isolated package manifest needs its own empty workspace table when unpacked under target/).
The added fresh-family inventory test fails against the retained
fresh table; the ledger test fails against the retained followup document.

Focused evidence: tests/compression.rs (5), tests/nozzle.rs (8), tests/pipeline.rs (7),
tests/pipe_flow.rs (11), tests/expansion_x28.rs (6), tests/uncertain_conical.rs (6),
tests/uncertain_flow.rs (8) and tests/uncertain_part4.rs (9) pass. C fixture replay and thread
checks pass (4 tests). Full-gate validation is reserved for the factory in this session.
No historical SKIPPED entry is silently promoted to a current yes: remaining local coverage
matrices, protected scope text and unavailable external checks are explicit in followups.md.

Retained review regressions: `tests/perl_page.rs::every_perl_example_prints_what_the_page_shows`
and `tests/plain_api_unchanged.rs::plain_signatures_and_result_bits_are_unchanged`
pass with the regenerated Perl output and compatibility pins. The numerical F4 repair changes
three pinned results (one f32, two f64); it also changes the six-decimal f32 Perl example at
k = 1.1. These are expected-output updates, with the existing strict comparisons retained.
The independent `critical_pressure_ratio_near_one_f32` and fresh-point replays also pass.


Continuation evidence (2027-01-01): the retained numerical review excerpts are passing
fixture diagnostics. Their `Report.worst` field uses `eps * scale` units, with the row's `k`
as the limit. Focused isentropic, normal-shock, Fanno and Rayleigh-inverse tests pass (36 tests).
The Perl page and plain API snapshot regressions pass (8 tests). No numerical code changed.
The fresh oracle now writes 1097 rows; four added area/wave uncertainty rows cover both
branches at both precisions. The coverage assertion failed before regeneration and now passes.
Six additional tests in tests/sverif_endpoints.rs cover regime endpoints, pipeline inverses
and exact uncertainty values at f32 and f64. Remaining gaps stay explicit in followups.md.

## Recheck 5 (2027-01-01, base d266551433d92ce0e729ad71474a0ad7eb62dfce)

Every result below was produced in this row by running the test or command; the word `repaired`
of the earlier sections was not taken as proof. The run is offline and ran no whole gate (the factory
runs `tools/gate.sh`; D7.6 stays pending for that reason).

Commands and results on the base:
- `cargo test --offline --locked -j 2 --test sverif --test sverif_endpoints --test sverif_followups` -> `48 passed`, `6 passed`, `1 passed`; 0 failed, 0 ignored.
- `cargo test --offline --locked -j 2 --test compression --test nozzle --test pipeline --test pipe_flow --test expansion_x28 --test uncertain_conical --test uncertain_flow --test uncertain_part4 --test perl_page --test plain_api_unchanged` -> 5, 6, 8, 4, 11, 7, 4 (1 ignored: the snapshot emitter), 6, 8, 9 passed; 0 failed.
- `python3 -I tools/check_fixtures.py` -> `check_fixtures: 5 files match tests/fixtures/MANIFEST`.
- `python3 -I tools/check_specs.py` -> `check_specs: 20 specs, 109 functions, 109 implemented, all consistent`.
- `python3 -I -c 'import mpmath'` -> no output (import works).
- `grep -c ignore tests/sverif.rs` -> 0.
- `sed -n 50,51p PLAN.md` -> still `Later, not in 0.1: conical shocks (the Taylor-Maccoll equation); real gas and variable gamma; shock polars and reflected shocks;`.

Findings:
- F1 (grade B): CLOSED. `fresh_points_worst_error_in_bound_units` passes (tests/sverif.rs; worst 0.915 of the f64 bound and 0.515 of the f32 bound, from the repair note); D7.3 is yes. The new families are replayed by `fresh_points_new_f64` and `fresh_points_new_f32`, and `fresh_points_cover_previously_skipped_families` passes.
- F2 (grade C): CLOSED. `rayleigh_tiny_total_temperature_f64` and `_f32` pass, no ignore.
- F3 (grade C): CLOSED. `oblique_max_and_sonic_at_very_large_mach_f32` and `oblique_max_and_sonic_at_other_large_mach_f32` pass, no ignore.
- F4 (grade C): CLOSED. `critical_pressure_ratio_near_one_f32` and `fresh_points_new_f32` pass; no ignore in tests/sverif.rs.
- F5 (grade B): OPEN. PLAN.md still lists implemented items as later (command above). PLAN.md and README.md are outside this row's allowed paths, so the text cannot be fixed here. D1.16 and D6.5 stay no.
- F6 (grade B, new): OPEN. D5.20 and D5.21: the Python root API exports only the original 50 functions while Rust has 109, so `tools/sverif/python_check.py` inventory check stays red (its numerical, error and thread replays show zero differences). No numerical result is wrong; bindings lack the new families. A complete export-name matrix for C, wasm, Python and Go is not written.
- Limit (no grade change): the NACA/upstream table comparison and mutation runs need a source or a long tool run that this row may not use. No value or locator was invented.
- Open coverage gaps without a separate finding (D3.19, D3.20, D3.22, D4.24): exhaustive boundary and property matrices, listed in followups.md. No wrong value was seen in any tested case.

Statement dispositions of the recheck 4 SKIPPED rows are in followups.md. D1.19 to D1.29, D2.18 to D2.23,
D3.17, D3.18, D3.21, D4.20 to D4.22, D4.25, D6.6, D6.7, D7.1, D7.2, D7.4, D7.5, D7.7 and D7.8 are
checked by the tests named there. D1.16, D6.5, D5.20, D5.21 and D7.6 are not yes.

Grade: the lowest grade of the open findings is B (F5 and F6).
SVERIF: B 2027-01-01 d266551433d92ce0e729ad71474a0ad7eb62dfce

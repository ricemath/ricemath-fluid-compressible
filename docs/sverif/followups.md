KEY_TAIL: SVERIF-FIX-R5-1-NOZZLE-CRITICAL-RATIO-F32
TITLE: Compressible SVERIF fix R5-1: f32 critical_pressure_ratio near k = 1 (F4)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (grade C, open after recheck 4): f32 `critical_pressure_ratio` in src/nozzle.rs at k = 1 + 2^-12 returns 0.6064381003379822; mpmath and the f64 crate value are 0.6064751357262824 (relative error 6.1e-5, about 1000 f32 eps; the value is well conditioned as k tends to 1). Turn on the ignored test `critical_pressure_ratio_near_one_f32` in tests/sverif.rs by removing its `#[ignore]` after the fix, and drop the f32 skip for k below 1.001 in `fresh_points_new_f32`. Files it may change: src/nozzle.rs, tests/nozzle.rs, spec/nozzle.yaml, tests/sverif.rs, docs/sverif/report.md. Pass when: `cargo test --offline --test sverif` passes with 0 ignored and `tools/gate.sh` exits 0 with last line GATE GREEN.
CRITERIA:
1. Given k = 1 + 2^-10, 1 + 2^-12, 1 + 2^-13 and 1 + 2^-14 at f32, when `critical_pressure_ratio` runs, then each result is within 16 f32 eps of the f64 crate value, proved by `critical_pressure_ratio_near_one_f32` in tests/sverif.rs with no `#[ignore]`.
2. Given the fresh rows of tests/sverif/generated/fresh_points.tsv, when `fresh_points_new_f32` runs, then the row k = 1 + 2^-12 of `critical_pressure_ratio` is compared (no skip) and passes.
3. Given the head, when src/nozzle.rs is read, then `critical_pressure_ratio` computes in the caller precision `T` with no `f64` step, as its `Precision:` doc line states.
4. Given docs/sverif/report.md, when finding F4 is read, then it is marked closed with the command and its output.
KEY_TAIL: SVERIF-FIX-R5-2-PLAN-EXCLUSIONS-OUTDATED
TITLE: Compressible SVERIF fix R5-2: PLAN.md and README exclusion lists name implemented functions (F5)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F5 of docs/sverif/report.md (grade B, open after recheck 4): PLAN.md (the paragraph "Later, not in 0.1") lists conical shocks, real gas and variable gamma, and shock polars and reflected shocks as not implemented, and statement D1.16 and D6.5 of docs/sverif/dod.md repeat that list, but src/ has `conical`, `vibrational`, `shock_polar`, `reflection`, `pipe_flow`, `pipeline`, `nozzle` and `compression` (127 public names). Update the exclusion text to the real scope and say which items are still later (units, calculator pages, a comparison with the NACA 1135 tables). Files it may change: PLAN.md, README.md, docs/sverif/report.md. Pass when: `python3 -I tools/check_user_text.py` and `tools/gate.sh` exit 0, the gate last line is GATE GREEN.
CRITERIA:
1. Given PLAN.md, when the paragraph "Later, not in 0.1" is read, then it names none of the implemented items (conical shock, variable gamma, shock polar, reflection) as later.
2. Given README.md, when its scope and exclusion text is read, then it lists the public modules of src/lib.rs and no implemented module as excluded.
3. Given docs/sverif/report.md, when statements D1.16 and D6.5 are read, then each is yes with the line numbers of the changed text, or no with the remaining gap.
KEY_TAIL: SVERIF-FIX-R5-3-CHECK-SKIPPED-FAMILIES
TITLE: Compressible SVERIF fix R5-3: check the families that recheck 4 left SKIPPED (pipeline, conical, reflection, vibrational shock, nozzle regime, _propagate forms)
SIZE: m
DEPENDS_ON: none
TEXT: Statements D1.19 to D1.29, D2.18 to D2.23 (pipeline, conical, reflection, adiabatic, vibrational shock, uncertain forms), D3.17 to D3.22 and D4.20 to D4.25 of docs/sverif/dod.md are SKIPPED with the reason "not checked in this row" in docs/sverif/report.md. Extend tools/sverif/fresh_points.py with mpmath values for `pipeline_flow` and its four inverses, `conical_shock_*_taylor_maccoll` (mpmath odefun), `oblique_shock_regular_reflection`, `end_wall_reflected_shock_pressure_ratio`, `adiabatic_mass_flux`, `isothermal_inlet_pressure`, `thrust_coefficient`, `nozzle_regime`, `vibrational_isentropic_mach` and `vibrational_normal_shock`, and add tests for the edges and properties of D3.18 to D3.22 and D4.20 to D4.25 in tests/sverif.rs. Any wrong value stays as a test with `#[ignore = "<finding id>"]`. Files it may change: docs/sverif/dod.md (new statements only), docs/sverif/report.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv. Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` exits 0 with last line GATE GREEN.
CRITERIA:
1. Given the fresh rows of the pipeline, conical, reflection, adiabatic, thrust and vibrational shock functions, when `fresh_points_new_f64` and `fresh_points_new_f32` run, then each row is within the bound or its function has an ignored test that names an open finding.
2. Given each `_propagate` and `_u` form of the new modules, when the new test runs at f32 and f64, then the value equals the plain function, a zero std_dev gives 0 and a std_dev matches an mpmath derivative.
3. Given each new function, when it runs with 0, -1, NaN and infinity at each argument, then it returns InvalidInput naming the argument, and the range ends of the range notes of spec/ give the stated result.
4. Given docs/sverif/report.md, when its table is read, then no statement of D1.18 to D7.8 is SKIPPED for the reason "not checked in this row".

STATUS (this task):
- SVERIF-FIX-R5-1-NOZZLE-CRITICAL-RATIO-F32 (F4): repaired. `cargo test --offline --test sverif` -> 45 passed, 0 ignored; `critical_pressure_ratio_near_one_f32` has no `#[ignore]`, and the f32 skip in `fresh_points_new_f32` is gone. It would fail with the old `pw` form (error 6.1e-5).
- SVERIF-FIX-R5-2-PLAN-EXCLUSIONS-OUTDATED (F5): open. It needs edits of PLAN.md and README.md, which this task may not change.
- SVERIF-FIX-R5-3-CHECK-SKIPPED-FAMILIES: open. It needs new mpmath rows from tools/sverif/fresh_points.py for many families; not done in this run.

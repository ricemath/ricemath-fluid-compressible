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

STATUS (current repair, 2027-01-01):

The task definitions above are retained. The table below is the current disposition, not a new
independent review or a grade. A repaired coverage gap does not imply that untested parameter
ranges have been verified. The report's recheck-4 table is historical.

| Finding or statement | Disposition and evidence or precise remaining requirement |
|---|---|
| F1 / D7.3 | repaired on the retained base. `fresh_points_worst_error_in_bound_units` passes: f64 0.915 and f32 0.515 bound units. The earlier function-wide k audit remains recorded in report.md; this task changes no existing bound. |
| F2 | repaired on the retained base. `rayleigh_tiny_total_temperature_f64` and `_f32` pass without ignore. |
| F3 | repaired on the retained base. Both `oblique_max_and_sonic_at_very_large_mach_f32` and `oblique_max_and_sonic_at_other_large_mach_f32` pass without ignore. |
| Retained review: Perl page and plain API snapshot | repaired: `tests/perl_page.rs::every_perl_example_prints_what_the_page_shows` and `tests/plain_api_unchanged.rs::plain_signatures_and_result_bits_are_unchanged` pass. The F4 algorithm repair changes the displayed f32 result at k = 1.1 from 0.584680 to 0.584679, and three critical-ratio snapshot pins (one f32, two f64). The page replay update and `tools/oracle/gen_plain_api.py` regenerate these outputs; no numerical tolerance or compatibility check is relaxed. Restoring the corresponding pre-repair page or snapshot makes its named test fail. |
| F4 / SVERIF-FIX-R5-1 | repaired on the retained base. `critical_pressure_ratio_near_one_f32`, `fresh_points_new_f32` pass; no f32 critical-ratio row is skipped. |
| F5 / D1.16 / D6.5 / SVERIF-FIX-R5-2 | open: PLAN.md and README.md are outside the authorized edit paths. Their historical exclusion lists require a separate authorized edit. The implementations include pipe flow, conical shocks, vibrational gas, shock polar and reflection; do not rely on the old exclusion list as a current inventory. |
| SVERIF-FIX-R5-3 / D7.7 | repaired in part: `fresh_points_cover_previously_skipped_families` fails on the retained table and passes after regeneration. `fresh_points_new_f64` and `_f32` now replay pipeline, conical, reflection, adiabatic flow, inlet pressure, nozzle pressure, discharge, thrust and vibrational shock rows. Detailed remaining gaps are identified below. |
| D1.19 | repaired: `tests/sverif_endpoints.rs::compression_area_wave_exact_uncertainty_f32` and `_f64` call both compression `_propagate` and `_u` forms, retain the plain value and give zero deviation for exact inputs. `fresh_points_new_f32` and `_f64` replay independent mpmath standard deviations for both compression forms. |
| D1.20 / D2.17 | repaired in part: fresh pressure, thrust-coefficient, discharge, thrust and specific-impulse rows pass at both types; `tests/nozzle.rs::regimes` and `shock_location` pass. Exhaustive f32 regime/shock-location boundary checks remain open. |
| D1.21 / D4.21 | repaired: `previously_omitted_properties_f64` and `_f32` check exact discharge values and zero standard deviations on both discharge branches, and thrust value bits/zero deviation. Fresh mpmath derivative rows check discharge and thrust standard deviations at both precisions; `tests/nozzle.rs::uncertainty_rules` checks choked propagation. |
| D1.22 / D2.18 / D2.19 | repaired: fresh inlet-pressure and adiabatic-flux rows pass at both types. All 11 tests in tests/pipe_flow.rs pass, including independent integration, choke, small-drop and inverse checks. |
| D1.23 / D2.20 / D4.23 | repaired in part: all eight pipeline formulas have fresh rows at both precisions. All seven tests in tests/pipeline.rs pass (60 independent cases with all inverses, order, budget and uncertainty). `tests/sverif_endpoints.rs::pipeline_inverse_and_exact_uncertainty_f32` and `_f64` now cover every formula, all four inverses, exact `_u`/`_propagate` values, enum order, single-source uncertainty budgets and monotonicity in length/diameter. A complete independent derivative matrix remains open under D2.23 / D4.25. |
| D1.24 / D2.22 (conical) | repaired in part: all three conical flow-state outputs have fresh Taylor-series ODE values at both precisions. `tests/expansion_x28.rs::cone_inverse_returns_the_wave_angle_on_both_branches`, `tests/uncertain_conical.rs::reference_tsv_replay_conical`, `gradients_match_central_differences` and `value_bits_and_exact_inputs` pass. Independent fresh conical maximum/inverse and all f32 uncertainty-form checks remain open. The existing cone oracle works at 22 digits; no 50-digit ODE claim is made. |
| D1.25 / D2.22 (reflection) | repaired: all six regular-reflection state fields and the end-wall pressure have fresh values at both precisions. All six regular-reflection standard deviations have independent high-precision derivative rows at both precisions. `tests/expansion_x28.rs::reflections_match_reference` checks absence of a regular solution for a strong turn. |
| D1.26 | repaired: fresh shock-polar velocity and pressure fields and all four standard deviations pass at both types. `tests/uncertain_part4.rs::reference_tsv_replay_part4` also passes against independent mpmath derivatives. |
| D1.27 / D2.21 | repaired: fresh vibrating-gas isentropic Mach/pressure and all three normal-shock ratios and standard deviations pass at both types. `previously_omitted_properties_f64` and `_f32` check the large/small vibrational-temperature limits and the exact Mach-1 shock. |
| D1.28 | repaired: `compression_area_wave_exact_uncertainty_f32` and `_f64` in tests/sverif_endpoints.rs check both area branches and both wave branches, for `_propagate` and `_u`, with exact plain values and zero deviations. `fresh_points_new_f32` and `_f64` replay four added mpmath derivative rows; `fresh_points_cover_previously_skipped_families` requires all four rows. |
| D1.29 | repaired: `previously_omitted_properties_f64` and `_f32` check that batch_kernel returns a nonempty name. |
| D2.23 / D4.25 | repaired in part: 17 additional independent standard-deviation rows cover nozzle discharge/thrust, reflection, shock polar and vibrating gas at both types. Existing conical, flow and part-4 uncertainty suites pass. Remaining all-form f32 gaps are D1.19, D1.23, D1.24 and D1.28 above. |
| D3.17 | repaired in part: `new_functions_reject_bad_arguments_f64` and `_f32` now exercise the previously omitted inlet, adiabatic, conical, reflection, vibrational and nozzle families at zero, negative, NaN and infinity. The tests assert error kinds; exhaustive per-argument error-name/order checks for all new public functions remain open. |
| D3.18 / D4.20 | repaired: `previously_omitted_properties_f64` and `_f32` test invalid efficiencies/pressure ratios and monotonic isentropic work in pressure and efficiency. `new_properties_f64` and `_f32` retain the work-zero and efficiency round trips. |
| D3.19 | repaired in part: `tests/sverif_endpoints.rs::nozzle_regime_endpoints_f32` and `_f64` cover equality at each regime pressure, an interior point in each regime, rejection of shock-location calls outside ShockInside, the sonic-area limit and invalid back pressures. One-step-adjacent and largest-finite/subnormal cases remain open. |
| D3.20 | open: pipe choke, zero-loss and small-drop behavior is tested in tests/pipe_flow.rs; a complete both-precision largest-finite/subnormal matrix for every pipe and pipeline argument is not yet written. |
| D3.21 | repaired: the large/small vibration-temperature limits and exact Mach-1 state are checked by `previously_omitted_properties_f64` and `_f32`; fresh shock/isentropic rows pass. |
| D3.22 | repaired in part: `tests/expansion_x28.rs::edge_cases_and_bad_inputs`, `reflections_match_reference` and `cone_inverse_returns_the_wave_angle_on_both_branches` pass. The complete f32 wave-angle/attachment endpoint matrix remains open. |
| D4.22 | repaired: all tests in tests/pipe_flow.rs pass, including zero slope at choke, small-drop limit, inverse pressures and adiabatic Mach-1 choke. |
| D4.24 | repaired in part: `tests/expansion_x28.rs` checks shock-polar deflection, conical branch round trips and reflected wall geometry; both-precision fresh state values pass. Complete f32 property identities remain open. |
| D5.1 to D5.19 | repaired in part: C replay and thread tests pass (four tests). The Python checker had stale pre-rename paths and overwrote plain stubs with later uncertainty overloads; both checker defects are repaired. Numerical/error/thread replays show zero differences, but the full checker still correctly fails because Python exports the original 50 functions while Rust has more; see D5.21. Other binding replays retain their earlier evidence and require factory gate confirmation; no fresh cross-platform result is claimed. |
| D5.20 | open: a complete Rust-to-C/wasm export-name comparison for the added families is still required; `tools/check_nozzle_coverage.py --self-test` passes for its existing narrower surface. |
| D5.21 | open: a complete new-family Python/Go/Go-cgo name/absence matrix is still required. This is distinct from replay of the original numerical fixture inventory. |
| D6.1 to D6.4 / D6.6 / D6.7 | repaired in part: the retained precision-documentation test passes. This task changes no public API documentation or citations. Doc-test, bibliography and complete binding-page checks require their existing gate steps; no fetched page or uninspected source is counted as evidence. |
| D7.1 / D7.2 | repaired: `python3 -I tools/check_fixtures.py` reports five matching files; `tools/check_specs.py` reports 20 specs and 109 implemented functions, all consistent. No original oracle fixture was edited. |
| D7.4 | repaired: tests/sverif.rs contains no ignored tests, and all its checks pass. |
| D7.5 / D7.8 | repaired: 48 sverif tests pass in under two seconds; the new tests are below one minute. No board/log reads, Petri changes, page fetches or mutation runs were added. |
| D7.6 | open: this session is explicitly forbidden to run the whole gate. The factory must run tools/gate.sh and confirm exit 0 with last line GATE GREEN. This pending run alone is not unfinished implementation. |
| Input limits: NACA/upstream inventory and mutation evidence | open: source text, published-table comparisons and mutation outputs are not available as local evidence. This task prohibits fetching pages and running mutation checks. An authorized later check must supply them; no source locator, source-derived value or mutation result was invented. |

Reproduction:

- `python3 -I tools/oracle/gen_plain_api.py` regenerates all 966 compatibility pins; a byte comparison before and after regeneration reports no changes.
- `RICEMATH_PAGE_UPDATE=1 nice -n 10 cargo test --offline --locked -j 2 --test perl_page every_perl_example_prints_what_the_page_shows` regenerates the Perl example outputs; a byte comparison reports no changes. The same test without the update variable passes its strict output comparisons.
- `nice -n 10 cargo test --offline --locked -j 2 --test perl_page --test plain_api_unchanged` passes both retained review regressions (eight tests pass; the explicit snapshot emitter stays ignored for normal runs because it writes generator output).
- `nice -n 10 python3 -I tools/sverif/fresh_points.py` regenerates the fresh table from existing independent oracle helpers. Inputs are rounded before evaluation; new rows use the existing freshness filter. The original 786 O/S comparisons still agree to 1.04e-62.
- `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test sverif_followups` runs the repaired inventory and ledger checks. Both fail without their corresponding table/document repairs.
- `nice -n 10 cargo test --offline --locked -j 2 --test compression --test nozzle --test pipeline --test pipe_flow --test expansion_x28 --test uncertain_conical --test uncertain_flow --test uncertain_part4 -- --test-threads=2` runs the supporting numerical/property suites.
- `tools/gen_number_forms.py --check --complete`, `tools/gen_keep.py --check` and `tools/matlab/gen_mex.py --check` pass without changing generated pages or lists.

The remaining open local test matrices above are implementation work, not unavailable external inputs.
They must not be reported as passed or treated as closed solely because this ledger names them.

Post-check lint findings: repaired. `pyright tools/sverif/extended_points.py` reports zero errors; `refurb tools/sverif/extended_points.py` and `ruff check tools/sverif/extended_points.py` pass. Numeric annotations follow the existing `tools/oracle/gen_uncertainty_scope.py` pattern for the dynamically created mpmath class. Reference standard-state constants use module dictionary entries. Fixed iteration inputs use tuples. No lint exception, formula change or tolerance change was added.

Post-check runtime evidence: `nice -n 10 python3 -I tools/sverif/fresh_points.py --out target/sverif/fresh_points-lint-check.tsv` reproduces all 1093 retained data rows exactly (excluding the environment/date header); 786 O/S comparisons agree, largest difference 1.04e-62. `cargo test --offline --locked -j 2 --test sverif --test sverif_followups` passes 49 tests with zero ignored, both with default features and with `--no-default-features`. Fixture manifest and spec checks also pass. The full gate remains reserved for the factory.


Retained-review continuation evidence (2027-01-01): repaired. The numerical lines quoted in
that review are diagnostics from passing fixture replays, not failed tolerance assertions.
`Report.worst` in tests/common/mod.rs is measured in `eps * scale` units; its limit is the
row's `k`, rather than one. The strict per-row O/X/P checks remain unchanged. The command
`nice -n 10 cargo test --offline --locked -j 2 --test isentropic --test normal_shock --test fanno --test rayleigh_inverse`
passes 36 tests, including both precision replays for every function named by the review.
The retained Perl page and plain API checks also pass (8 tests; one explicit snapshot emitter ignored).

Additional independent uncertainty coverage: `tools/sverif/fresh_points.py` now writes 1097
rows, with 331 newer-family rows. Four added rows differentiate independent area and wave-angle
roots on both branches, using the existing oracle helpers. The inventory assertion first failed
with `no fresh rows for uncertain_area_sub`; after generator repair all 48 sverif tests pass.
No oracle tolerance or original fixture changes. `tests/sverif_endpoints.rs` adds six checks
of both precisions, each finishing below one second. These checks expose no numerical defect;
equivalent sonic formulas differ by one f32 ULP, so their comparison uses the stated rounding
bound while equality of the three pressure tuple components remains exact.

Acceptance evidence: criterion 1 is checked by
`tests/sverif_followups.rs::every_finding_has_proof_or_a_specific_remaining_requirement`.
Criterion 2 is checked by `tests/sverif.rs::fresh_points_cover_previously_skipped_families`
and both `fresh_points_new_*` tests, together with the new endpoint/value checks.
Criterion 3 requires the factory's full gate; this session does not claim GATE GREEN.
The remaining local matrices above remain unfinished work, distinct from that pending gate run.

KEY_TAIL: SVERIF-FIX-R3-1-F32-RULE-IN-FUNCTION-DOCS
TITLE: Compressible SVERIF fix R3-1: each function doc states its f32 precision rule (F1, D6.3)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B), statement D6.3 (no): the doc of each public function does not say if it computes in caller precision or in f64 with one rounding; `f32` occurs once in src/oblique.rs and twice in src/normal_shock.rs. No ignored test turns on. Add the rule to the doc of each of the 50 functions, change no arithmetic, and record the result for D6.3 in the report. Files it may change: src/isentropic.rs, src/isentropic_inverse.rs, src/normal_shock.rs, src/normal_shock_inverse.rs, src/oblique.rs, src/oblique_wave.rs, src/prandtl_meyer.rs, src/fanno.rs, src/fanno_inverse.rs, src/rayleigh.rs, src/rayleigh_inverse.rs, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of the 50 public functions in src/, when its doc comment is read, then it names the precision rule it uses (caller precision, or f64 with one rounding), proved by a test `function_docs_name_precision_rule` in tests/sverif.rs.
2. Given the head, when src/ is compared with the base, then only doc comment lines are changed.
3. Given the head, when `cargo test --offline --test sverif` runs, then every test passes and none is ignored.
4. Given docs/sverif/report.md, when row D6.3 is read, then it is yes with path:line evidence.
KEY_TAIL: SVERIF-FIX-R3-2-PYTHON-CTYPES-REPLAY
TITLE: Compressible SVERIF fix R3-2: Python ctypes export, replay and thread checks without pytest (F1, D5.16-D5.18)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B), statements D5.16, D5.17 and D5.18 (SKIPPED: python/tests are pytest files and the project runs no pytest). No ignored test turns on. Write a plain Python check script, run with `python3 -I`, that enumerates the ctypes exports against the D1 inventory with `_f32` companions, checks Regime SUBSONIC=0 and SUPERSONIC=1, replays the fixtures at f64 and f32 bit for bit, and runs interleaved calls on threads; record the command and its output in the report. Files it may change: tools/sverif/python_check.py, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the built C library, when `python3 -I tools/sverif/python_check.py` runs, then it prints the count of exported names equal to 100 (50 names and 50 `_f32` companions) and exits 0.
2. Given the fixture rows, when the script replays them through ctypes at f64 and f32, then every result has the same bits as the Rust result and the script prints 0 differences.
3. Given two threads with interleaved valid and invalid calls, when the script reads the per-call details, then no error state crosses a call or a thread.
4. Given docs/sverif/report.md, when rows D5.16 to D5.18 are read, then each is yes or no with the command and its output.
KEY_TAIL: SVERIF-FIX-R3-3-ROUTE-S-AND-TOLERANCE-AUDIT
TITLE: Compressible SVERIF fix R3-3: route S agreement, solver method reading and tolerance audit (F1, D2.12-D2.14, D7.3)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B), statements D2.12, D2.13, D2.14 and D7.3 (SKIPPED: route S not computed, solver not read against C6-C8, comparison helpers and per-function k not audited against C9). No ignored test turns on. Add route S values (conservation equations, the Prandtl-Meyer integral, the oblique cubic) to the fresh-point generator, at points near gamma 1, near Mach 1, at large finite Mach and near coalescing inverse roots, and check them against route O before the crate is compared. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh-point generator, when it runs with mpmath, then every route S value agrees with route O at oracle precision and the generator prints the count of compared rows.
2. Given the new fresh rows near gamma 1, near Mach 1 and near coalescing roots, when `cargo test --offline --test sverif` runs, then each row passes within the C9 bound with no wider factor.
3. Given the comparison helper `close` in tests/sverif.rs and the per-function k, when they are compared with PLAN.md C9 and the specs, then docs/sverif/report.md records yes or no for D7.3 with the largest error in bound units.
4. Given the solver in src/, when its bracket growth, step limit and stopping rule are read, then the report records yes or no for D2.14 with path:line facts.

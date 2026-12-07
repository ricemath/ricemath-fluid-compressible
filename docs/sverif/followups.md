KEY_TAIL: SVERIF-FIX-R2-1-RAYLEIGH-TINY-TOTAL-TEMPERATURE
TITLE: Compressible SVERIF fix R2-1: subsonic Rayleigh total-temperature inverse at subnormal ratios (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (grade C): `rayleigh_mach_from_total_temperature_ratio`, subsonic regime, ratio in (0, MIN_POSITIVE], gives NoConvergence at f64 and a Mach number 23 % low at f32. Turn on the ignored tests `rayleigh_tiny_total_temperature_f64` and `rayleigh_tiny_total_temperature_f32` in tests/sverif.rs. Files it may change: src/rayleigh_inverse.rs, tests/sverif.rs, tests/rayleigh_inverse.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given gamma 1.4 and a subsonic total-temperature ratio equal to the smallest subnormal or MIN_POSITIVE, when `rayleigh_mach_from_total_temperature_ratio` is called at f64, then it returns a finite Mach number within 64 ulp of sqrt(r / (2 (gamma + 1))), proved by `rayleigh_tiny_total_temperature_f64` in tests/sverif.rs.
2. Given the same ratios at f32, when the inverse is called, then it returns a Mach number within the same bound, proved by `rayleigh_tiny_total_temperature_f32` in tests/sverif.rs.
3. Given the fixture replays in tests/rayleigh_inverse.rs, when `cargo test --offline --test rayleigh_inverse` runs, then every test passes.
4. Given the head, when `cargo test --offline --test sverif` runs, then no test is ignored and all pass.
KEY_TAIL: SVERIF-FIX-R2-2-BINDINGS-DOCS-AND-COVERAGE
TITLE: Compressible SVERIF fix R2-2: checks for the binding, documentation and tooling statements still SKIPPED (F1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B, partly closed): D1.12, D1.13, D1.15 to D1.17, D2.12 to D2.14, D5.1 to D5.19, D6.1 to D6.5, D7.1 to D7.4 and D7.6 are SKIPPED. No ignored test turns on. Check each statement with a command and its output or a test in tests/sverif.rs, and record the results in docs/sverif/report.md. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each statement of D5, when the binding replay of its language runs, then docs/sverif/report.md records yes or no with the command and its output.
2. Given each statement of D6, when the documentation of each public function is read, then the report records yes or no with a path:line fact.
3. Given D1.12 to D1.17, D2.12 to D2.14 and D7.1 to D7.4, when they are checked, then each has yes, no or SKIPPED with a reason in the report.
4. Given the head, when `tools/gate.sh` runs with run-local temporary and cache folders, then it exits 0 and its last line is `GATE GREEN`, which closes D7.6.

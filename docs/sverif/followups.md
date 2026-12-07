KEY_TAIL: SVERIF-FIX-R4-1-OBLIQUE-F32-LARGE-MACH
TITLE: Compressible SVERIF fix R4-1: f32 oblique maximum and sonic functions at very large Mach (F3)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (grade C, open after recheck 3): at gamma 1 + 2^-20 and 1 + 2^-16 and Mach 2^40 + 2^18, f32 `oblique_shock_max_deflection` and `oblique_shock_sonic_deflection` return 0 and `oblique_shock_max_deflection_wave_angle` and `oblique_shock_sonic_wave_angle` return 1.5707963705062866, while f64 gives about 1.5694, 1.5653, 1.5701 and 1.5680. An intermediate power of M probably overflows f32; rewrite those steps in `1 / M^2` form (C7) so that no intermediate overflows, without an f64 step. Ignored test it turns on: `oblique_max_and_sonic_at_very_large_mach_f32` in tests/sverif.rs. Files it may change: src/oblique.rs, tests/sverif.rs, tests/oblique.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given gamma 1 + 2^-20 and 1 + 2^-16 and Mach 2^40 + 2^18, when the four f32 oblique maximum and sonic functions run, then each result is within the C9 bound of the f64 crate value, proved by `oblique_max_and_sonic_at_very_large_mach_f32` in tests/sverif.rs with no `#[ignore]`.
2. Given the fixture rows and the fresh rows, when `cargo test --offline --test sverif` runs, then every test passes and none is ignored.
3. Given the head, when src/oblique.rs is read, then the changed functions compute in the caller precision `T` with no `f64` step, as their `Precision:` doc line states.
4. Given docs/sverif/report.md, when finding F3 is read, then it is marked closed with the command and its output.
KEY_TAIL: SVERIF-FIX-R4-2-C9-TOLERANCE-HELPERS
TITLE: Compressible SVERIF fix R4-2: per-function, per-gamma C9 k and oracle scale in the sverif comparisons (F1, D7.3)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B, open after recheck 3), statement D7.3 (no): `k_of` in tests/sverif.rs takes the largest `k` of a function over all fixture rows of the type, not the C9 `k` for the function and gamma of the row (fresh gammas have no fixture row), and `close` uses the bound `k eps max(|a|, |b|, 1)`, whose floor 1 is wider than the C9 scale for values below 1. No ignored test turns on. Take `k` from the C9 rule of the spec for each function and gamma (or the smallest `k` of the fixture rows of that function when the rule gives one value), use a scale without the floor 1 where both values come from the crate and an oracle scale exists, and record the largest error in bound units again. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a fresh row with a gamma that has no fixture row, when `fresh_points_f32` and `fresh_points_f64` compare it, then the bound uses the C9 `k` of that function and gamma, and no wider factor, proved in tests/sverif.rs.
2. Given the helper `close` in tests/sverif.rs, when it compares two values below 1, then its bound is not wider than `k eps max(|a|, |b|)` unless the report names the reason for the floor.
3. Given the head, when `cargo test --offline --test sverif -- fresh_points_worst_error_in_bound_units --nocapture` runs, then it prints the largest error in bound units at f32 and f64 and each is at most 1.
4. Given docs/sverif/report.md, when row D7.3 is read, then it is yes with the command and its output, or no with the remaining gap.

Mutants not caught before this row: 15; killed by this row: 0; listed as equivalent: 14; unresolved: 1.

| Location | Mutation | Reason |
| --- | --- | --- |
| src/fanno_inverse.rs:215 `fanno_mach_from_temperature_ratio` | `>` to `>=` (col 35, `ratio > 1`) | Equivalent: at `ratio == 1` the second operand `(ratio - 1) * 2 > gamma - 1` is `0 > gamma - 1`, false because `check_gamma` admits only `gamma > 1`. |
| src/normal_shock.rs:237 `normal_shock_total_pressure_ratio` | `<` to `<=` (col 12, `gm1 < 0.01`) | Equivalent: `gm1 = gamma - 1` is exact and so a multiple of `EPSILON` for `gamma < 2` (and at least 1 above), while `T::from_f64(0.01)` is not a multiple of `EPSILON`, so `gm1 == 0.01` never holds. |
| src/normal_shock.rs:237 `normal_shock_total_pressure_ratio` | `<` to `<=` (col 40, `mach < 1e6`) | Equivalent: at `mach == 1e6` with `gamma - 1 < 0.01` the exponent of both forms is below -2000, so both give exactly 0. |
| src/normal_shock_inverse.rs:198 `normal_shock_mach_from_temperature_ratio` | `*` to `+` (col 23, `four = 2 * 2`) | Equivalent: `2 + 2` and `2 * 2` are both exactly 4 in every float type. |
| src/rayleigh_inverse.rs:98 `rayleigh_mach_from_total_temperature_ratio` | `>` to `>=` (col 14, `ratio > 1`) | Equivalent: `ratio == 1` has returned Mach 1 on line 94, so `>=` and `>` agree on every ratio that reaches line 98. |
| src/rayleigh_inverse.rs:173 `rayleigh_mach_from_total_pressure_ratio` | `<` to `<=` (col 14, `ratio < 1`) | Equivalent: `ratio == 1` has returned Mach 1 on line 170. |
| src/rayleigh_inverse.rs:193 `rayleigh_mach_from_total_pressure_ratio` | guard `regime == Regime::Subsonic` to `true` (col 39) | Equivalent: on the supersonic branch `solve_monotone` never returns `NoValue`, because `total_pressure_at` maps an overflow of the forward ratio to `T::MAX`, so the growing bracket reaches every finite target (`rayleigh_total_pressure_supersonic_branch_solves_huge_ratios`). |
| src/rayleigh_inverse.rs:262 `two_prod` | `>` to `>=` (col 52, `MANTISSA_DIGITS > 30`) | Equivalent: `MANTISSA_DIGITS` is 24 (`f32`) or 53 (`f64`), never 30. |
| src/rayleigh_inverse.rs:312 `dd_ln1p` | `+=` to `*=` (col 15, `steps`) | Equivalent: the guard `steps > 4096` is never reached: each step maps `x` to `(x - 1) / 2`, so a finite `x` drops to 1/2 in at most about 1030 steps, and an infinite or NaN `x` becomes NaN (`inf - inf` in `two_sum`) and ends the loop. |
| src/rayleigh_inverse.rs:312 `dd_ln1p` | `+=` to `-=` (col 15, `steps`) | Equivalent: same fact; the guard is never reached by the real count. |
| src/rayleigh_inverse.rs:313 `dd_ln1p` | `>` to `==` (col 18, `steps > 4096`) | Equivalent: same fact; `steps` never reaches 4096. |
| src/rayleigh_inverse.rs:313 `dd_ln1p` | `>` to `>=` (col 18, `steps > 4096`) | Equivalent: same fact; `steps` never reaches 4096. |
| src/rayleigh_inverse.rs:368 `ratio_above_mach0_total_pressure` | `<` to `<=` (`p0.1 < 0`) | Unresolved: the comparison differs when `ratio == p0.0` and the computed `p0.1 == 0`, and absence of a sampled counterexample does not prove that a rounded double-double computation cannot reach zero. |
| src/solve.rs:106 `solve_monotone` | `<` to `<=` (col 33, `g_lo < 0`) | Equivalent: `g_lo = f_lo - target` is 0 only when `f_lo == target` (float subtraction with gradual underflow is 0 only for equal operands), and that case has returned `lo` on line 97. |
| src/solve.rs:128 `solve_monotone` | `<` to `<=` (col 16, `gx < 0`) | Equivalent: `gx = fx - target` is 0 only when `fx == target`, and that case has returned `x` on line 124. |

Boundary contracts are exercised in `tests/mutants_9_rayleigh_inverse_normal_shock.rs`;
`src/solve.rs` also tests exact root termination and evaluation counts with subnormal residuals.
These tests support the code facts above; they do not distinguish equivalent mutants.

The former row's claim that a transcendental exact value implies a nonzero computed
low part is not a proof about finite arithmetic. This audit leaves that case open
unless a distinguishing input or a finite-arithmetic proof is obtained.

The focused command `cargo test --offline --locked -j 2 --test
mutants_9_rayleigh_inverse_normal_shock --lib` passed: 36 unit tests in
0.36 seconds and five integration tests in 0.02 seconds. Production code is
unchanged. Temporary release probes were removed: all f32 gamma values strictly
between 1 and 8, plus two million samples over a wider exponent range, produced
no low component comparing equal to zero (nonfinite intermediate results were
not excluded by the broad probe); this search does not settle all valid inputs.

The installed cargo-mutants version is 27.1.0. The first baseline failed because
it captured an intermediate exploratory test with unnecessary qualifications;
the corrected baseline passed (83 seconds build, 37 seconds tests), with 742
mutations enumerated. The interrupted sweep completed 28 of the 742 mutations: 26 caught, two
unviable, zero missed, and zero timed out; a complete sweep is requested in
`NEEDS_INPUT.json` because it needs a longer run. No complete MISSED/TIMEOUT inventory
is claimed, and no listed mutant has been shown killed by this row.

The unresolved comparison needs either a distinguishing valid input or a proof
about the computed low component, not just about the exact mathematical endpoint.
A separate range defect was noticed while reviewing the extreme-target tests:
`src/rayleigh_inverse.rs:377`, `total_pressure_at`, maps every forward `NoValue`
to `MAX`, so with gamma 3 and target `MAX` the inverse accepts an artificial
ceiling as an exact root even though the physical ratio at the largest finite
Mach is below `MAX` (for gamma 3 the ratio is strictly below Mach for every
Mach greater than 1, and their quotient tends to sqrt(2)/3).
The production code is unchanged; the new test restricts its largest-target
cases to gamma near 1 and gamma 1.4, whose true roots are representable.

`nice -n 10 tools/gate.sh` exited 2 in the standalone Go-module copy step:
`git archive --format=tar HEAD go | tar -xf - ...` produced an invalid tar stream
(`tar: This does not look like a tar archive`). The Git command resolves to a
launcher shim in this environment. The gate passed Rust tests, no_std tests,
validation-report comparison, documentation, C, WebAssembly, Python, and Go checks
through cross builds before stopping; later binding checks were not reached.
There is no `GATE GREEN` result. No gate or launcher file was changed.

After narrowing the extreme-target cases, the five integration tests were rerun
and passed in 0.01 seconds; the new solver test also passed with default features
disabled in 0.01 seconds.

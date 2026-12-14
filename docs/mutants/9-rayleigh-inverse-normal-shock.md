Mutants not caught before this row: 15; killed by this row: 0; listed as equivalent: 14; unresolved: 1.

Locations refer to the production source; tests are appended after it.

| Location | Mutation | Code fact establishing equivalence |
| --- | --- | --- |
| `src/fanno_inverse.rs:215:35` | `ratio > 1` to `ratio >= 1` | At equality the other conjunct is `0 > gamma - 1`, which is false after gamma validation. |
| `src/normal_shock.rs:237:12` | `gm1 < 0.01` to `gm1 <= 0.01` | For gamma below 2, `gamma - 1` is an exact multiple of the spacing at 1, whereas the float conversion of 0.01 is not such a multiple in either supported type; larger gamma cannot give equality either. |
| `src/normal_shock.rs:237:40` | `mach < 1e6` to `mach <= 1e6` | The differing branch requires Mach exactly one million and `gamma - 1 < 0.01`, where both exponentials underflow to zero in both supported types. |
| `src/normal_shock_inverse.rs:198:23` | `four = 2 * 2` to `four = 2 + 2` | Both expressions evaluate to exactly 4 for f32 and f64. |
| `src/rayleigh_inverse.rs:98:14` | `ratio > 1` to `ratio >= 1` | Ratio exactly 1 returns Mach 1 before this comparison. |
| `src/rayleigh_inverse.rs:173:14` | `ratio < 1` to `ratio <= 1` | Ratio exactly 1 returns Mach 1 before this comparison. |
| `src/rayleigh_inverse.rs:193:39` | Match guard `regime == Regime::Subsonic` to `true` | On the supersonic branch forward overflow becomes `T::MAX`, so every accepted finite target is bracketed before growth can return `NoValue`. |
| `src/rayleigh_inverse.rs:262:52` | `MANTISSA_DIGITS > 30` to `MANTISSA_DIGITS >= 30` | The sealed Float implementations have 24 or 53 mantissa bits, never 30. |
| `src/rayleigh_inverse.rs:312:15` | `steps += 1` to `steps *= 1` | The counter affects only the unreachable 4096-step guard because each finite reduction halves `(x - 1)` and overflow produces NaN, ending the loop. |
| `src/rayleigh_inverse.rs:312:15` | `steps += 1` to `steps -= 1` | The reduction finishes within the floating exponent range, so the negative counter neither overflows nor reaches the guard. |
| `src/rayleigh_inverse.rs:313:18` | `steps > 4096` to `steps == 4096` | At most about 1030 reductions suffice for f64, and fewer for f32, so neither guard fires. |
| `src/rayleigh_inverse.rs:313:18` | `steps > 4096` to `steps >= 4096` | The reduction count cannot reach 4096 in either supported type. |
| `src/solve.rs:106:33` | `g_lo < 0` to `g_lo <= 0` | With gradual underflow, subtraction of distinct finite floats cannot yield zero, and the equal-endpoint return precedes this comparison. |
| `src/solve.rs:128:16` | `gx < 0` to `gx <= 0` | The exact-root return precedes subtraction, so a zero residual never reaches this comparison. |

| Unresolved location | Mutation | Remaining question |
| --- | --- | --- |
| `src/rayleigh_inverse.rs:368:44` | `p0.1 < 0` to `p0.1 <= 0` | These differ when `ratio == p0.0` and the computed residual `p0.1` is zero; a mathematical endpoint that is not dyadic does not prove that this computed residual cannot round to zero. |

An exhaustive optimized probe checked every f32 gamma strictly above 1 and below
32 without finding a zero residual. A second probe checked f32 inputs below
2^28, using an f64 evaluation to select endpoint distances below 1e-12 for
full double-double evaluation, and also found no zero residual. A standalone
probe extended that filter through gamma 2^32, checked 176 candidates, and found
no zero residual.
Neither a finite sample nor the absence of a failing test establishes equivalence
for the unresolved mutation. The probes are temporary investigation code and are
not retained as regression tests.

`tests/mutants_9_rayleigh_inverse_normal_shock.rs` checks exact sonic endpoints,
the Mach-one-million underflow boundary, and supersonic overflow bracketing.
`solve::mutants_9_tests::exact_root_stops_before_testing_its_residual_sign` checks
the result and evaluation count for both endpoint roots and a refinement root,
with increasing and decreasing functions. These tests protect the stated code
facts; they do not distinguish equivalent mutations.

Verification with cargo-mutants 27.1.0, offline and two workers:

- Full five-file run: 742 tested, 621 caught, 106 unviable, 15 missed, no timeouts.
- Repeat with `--iterate`: 15 tested, all 15 missed, no timeouts; the baseline
  includes the new tests.
- The focused integration tests and the solver unit test pass; the solver test
  also passes with `--no-default-features`. Each new test finishes below 0.01 s.

No production fix is included. Completion still requires either a valid-input
counterexample for the zero-residual comparison or a proof that its computed
residual cannot be zero; the searches above supply neither.

The final `tools/gate.sh` run after the survivor repeat passed all checks through
XLL compilation and lint, then exited 1 at the Wine harness:
`wineserver: mkdir /run/user/1000/wine/server-802-15411cd: Read-only file system`.
Private temporary runtime settings did not redirect that socket path; no
`GATE GREEN` was observed. For the gate runs, exported shell functions routed
`git archive` and `find -print0` to their system binaries to preserve binary
stdout through the command-output wrapper. No gate file was edited.

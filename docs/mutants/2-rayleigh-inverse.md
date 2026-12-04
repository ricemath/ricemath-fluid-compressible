Previously uncaught: 29; killed by this row: 19; equivalent: 9; unresolved: 1.

The locations below use the packet's original line numbers; functions and
expressions identify the locations after documentation moved the lines.
Production code is unchanged. The sweep uses cargo-mutants 27.1.0, two workers
(the repository CPU limit), and the library, Rayleigh replay, and regression tests.

The new integration tests check public error values, the open temperature
asymptote, and adjacent pressure endpoints. The module tests check exact binary
product residuals, both multiplication cross terms, exp/log identities to
relative double-double precision, and endpoint sides with exact integer powers.
For gamma = a/b, an endpoint r obeys r^(a-b) (a+b)^b = 2^a b^b;
the endpoint test uses integer inequalities rather than the logarithm algorithm.

## Equivalent mutations with direct control-flow evidence

| Original location | Mutation | Code fact |
|---|---|---|
| temperature inverse, 82 | `>` to `>=` | Ratio 1 returns Mach 1 before this comparison, so equality cannot reach it. |
| temperature inverse, 87 | regime `==` to `!=` | Subsonic ratio zero still returns the solver's exact zero endpoint, while supersonic ratio zero is rejected before this check. |
| total-pressure inverse, 133 | `<` to `<=` | Ratio 1 returns Mach 1 before this comparison, so equality cannot reach it. |
| total-pressure inverse, 153 | match guard to `true` | On the supersonic branch a finite target above 1 is bracketed between the sonic value 1 and the overflow ceiling MAX before Mach can overflow, so the guarded NoValue arm is unreachable. |
| `two_prod`, 206 | `>` to `>=` | The sealed Float implementations have 24 or 53 mantissa digits, never the threshold 30. |
| `dd_ln1p`, 256 | `+=` to `-=` | The signed counter decreases at most 1024 times, cannot overflow, and never triggers the positive emergency bound before range reduction ends. |
| `dd_ln1p`, 256 | `+=` to `*=` | The counter affects only the emergency bound and finite f32/f64 range reduction terminates in at most 1024 halvings without it. |
| `dd_ln1p`, 257 | `>` to `==` | Range reduction finishes in at most 1024 halvings, before the counter can reach 4096. |
| `dd_ln1p`, 257 | `>` to `>=` | Range reduction finishes in at most 1024 halvings, before the counter can reach 4096. |

## Unresolved survivor (not claimed equivalent)

| Original location (current location) | Mutation | Remaining proof obligation |
|---|---|---|
| `ratio_above_mach0_total_pressure`, 312 (354) | `<` to `<=` | The predicates differ when ratio equals p0.0 and p0.1 is zero; no valid input reaching that computed equality or proof excluding it has been established. |

The original 29 comprise 19 caught mutations, the nine control-flow equivalences
above, and this unresolved comparison. The row is incomplete while this
proof obligation remains. No production defect has been established.
A diagnostic sampled 50 million distinct f32 gamma inputs between 2^23 and
2^53 without finding a zero residual; this bounded search is not a proof.

The logarithm boundary test inverts an independent Q124 integer exponential
series. Forty downward-rounded terms and a 256-unit error bound enclose the
exact logarithm; the returned pair must be within one ulp of its residual.
This catches the extra range reduction at x = 1/2 without a typed reference
constant or a copy of the logarithm's artanh series.

## Validation

The requested full mutation command stops before testing mutants because the
unmutated `tests/oracle_density.rs` test builds a fake mpmath module without
`mpf`, then evaluates the `mp.mpf` annotation of the oracle's `text` helper.
`tools/gate.sh` reaches workspace tests and fails at the same test; fixture/spec
checks, formatting, clippy, and the preceding lint steps pass. No protected path
was changed to work around this failure.

A focused sweep uses the same package and source filter, with two workers and
`-- --lib --test rayleigh_inverse --test mutants_2_rayleigh_inverse`.
The first complete focused sweep found 128 caught, 50 unviable, 12 missed,
and no timeouts among 190 mutations. Expanding the exact integer comparisons
to 512-bit products then caught the original low-part sign deletion at line 311,
column 54 (current 353:54). The next full sweep found 129 caught, 50 unviable,
and 11 missed. After adding the independent logarithm bound, an incremental
rerun excluded the 179 caught/unviable mutations and checked all 11 survivors:
one caught, ten missed, no timeouts. Combined final results are 130 caught,
50 unviable, ten missed (nine equivalent and one unresolved). Standard and no_std
checks pass; each new test completes in less than one second.
Workspace Rust tests and doctests also pass with only
`density_grids_and_cli_preserve_defaults_and_protect_fixtures` skipped.

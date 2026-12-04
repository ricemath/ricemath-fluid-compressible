Previously uncaught: 29; killed by this row: pending sweep; equivalent: pending sweep.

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
| `dd_ln1p`, 256 | `+=` to `*=` | The counter affects only the emergency bound and finite f32/f64 range reduction terminates in at most 1024 halvings without it. |
| `dd_ln1p`, 257 | `>` to `==` | Range reduction finishes in at most 1024 halvings, before the counter can reach 4096. |
| `dd_ln1p`, 257 | `>` to `>=` | Range reduction finishes in at most 1024 halvings, before the counter can reach 4096. |

## Validation

The requested full mutation command stops before testing mutants because the
unmutated `tests/oracle_density.rs` test builds a fake mpmath module without
`mpf`, then evaluates the `mp.mpf` annotation of the oracle's `text` helper.
`tools/gate.sh` reaches workspace tests and fails at the same test; fixture/spec
checks, formatting, clippy, and the preceding lint steps pass. No protected path
was changed to work around this failure.

A focused sweep uses the same package and source filter, with two workers and
`-- --lib --test rayleigh_inverse --test mutants_2_rayleigh_inverse`.
Its results are recorded below when complete. Focused standard and no_std
checks pass; each new test completes in less than one second.

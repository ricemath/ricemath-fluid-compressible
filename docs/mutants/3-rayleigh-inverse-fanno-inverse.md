Previously uncaught: 31; killed by this row: 15; equivalent: 15; unresolved: 1.

The locations use the packet's line numbers, except that the two solver comparisons
have moved from 98/120 to 106/128. Production code is unchanged. The focused
command uses cargo-mutants 27.1.0, two workers, and the library and new integration
tests. The initial unrestricted sweep was interrupted; its baseline passed, but all 852 candidates could not be assessed during this session.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `fanno_inverse.rs:209:35` | `>` to `>=` | At ratio 1 the following comparison is `0 > gamma - 1`, which is false for every accepted gamma. |
| `normal_shock.rs:227:40` | `<` to `<=` | Equality only changes the branch at Mach 1e6 with gamma below 1.01, where both finite exponents are below -2000 and both supported exponentials round to zero. |
| `normal_shock_inverse.rs:181:23` | `*` to `+` | The expression is `2 * 2`, and both operations produce exactly 4. |
| `normal_shock.rs:227:12` | `<` to `<=` | Subtracting 1 from an accepted gamma cannot equal the float 0.01 because that constant has nonzero bits below the spacing of gamma near 1 in both supported types. |
| `rayleigh_inverse.rs:96:14` | `>` to `>=` | Ratio 1 returns before this comparison. |
| `rayleigh_inverse.rs:101:15` | regime `==` to `!=` | Subsonic ratio zero still returns the solver's exact zero endpoint, while supersonic ratio zero is rejected earlier. |
| `rayleigh_inverse.rs:161:14` | `<` to `<=` | Ratio 1 returns before this comparison. |
| `rayleigh_inverse.rs:181:39` | match guard to `true` | The supersonic branch brackets every accepted target between 1 and the forward overflow ceiling MAX before bracket growth can fail. |
| `rayleigh_inverse.rs:248:52` | `>` to `>=` | The sealed Float implementations have 24 or 53 mantissa digits, never 30. |
| `rayleigh_inverse.rs:298:15` | `+=` to `*=` | The counter only guards 4096 iterations and finite supported inputs need at most 1024 range reductions. |
| `rayleigh_inverse.rs:298:15` | `+=` to `-=` | The decreasing counter cannot trigger the positive emergency bound before finite range reduction ends. |
| `rayleigh_inverse.rs:299:18` | `>` to `==` | Finite range reduction finishes before iteration 4096. |
| `rayleigh_inverse.rs:299:18` | `>` to `>=` | Finite range reduction finishes before iteration 4096. |
| `solve.rs:106:33` | `<` to `<=` | An exactly zero endpoint residual already returned through the endpoint equality checks. |
| `solve.rs:128:16` | `<` to `<=` | An exactly zero interior residual already returned through the function-value equality check. |

## Remaining work

| Location | Mutation | Unresolved observation |
|---|---|---|
| `rayleigh_inverse.rs:354:44` | `<` to `<=` | The predicates differ if the computed low part is zero and ratio equals the high part; neither a reachable input nor a proof excluding it has been established. |

A bounded random f32 endpoint probe was interrupted without finding a zero low
part; that search is not a proof. This entry remains unresolved and this row is partial.

An existing production limitation was observed, without changing production code:
`normal_shock_mach_from_temperature_ratio(1e100_f64, next_float_above_one)`
returns `NoValue` because squaring the quadratic coefficient overflows, although
the physical root is finite and near Mach one. The regression uses gamma=1e60,
where that intermediate remains finite.

A second production limitation was observed in `normal_shock_total_pressure_ratio`:
`normal_shock_total_pressure_ratio(3.0_f64, 1e154)` returns zero after the
intermediate `2 * gamma * w` overflows, while the exact gamma=3 identity gives
a positive representable result near `4 / (sqrt(3) * 1e154)`.

## Regression coverage

All added tests are in `tests/mutants_3_rayleigh_inverse_fanno_inverse.rs`.

| Mutations killed | Regression |
|---|---|
| Fanno forward 318:18 `-` to `+`, 318:41 `-` to `+` or `/` (3) | The gamma=3 and gamma=15 friction values approach their exact infinite-Mach limits from below with a bounded gap. |
| Fanno inverse 98:42 `/` to `*`, 98:52 `*` to `/`, 99:17 `*` to `+`, 100:17 `-` to `+` or `/` (5) | `fanno_supersonic_limit_rejects_large_friction` checks full error values, including 9/64 between the real and division-mutated limits. |
| Shock forward 225:16 `*` to `/`, 225:26 `-` to `+` (2) | `shock_pressure_satisfies_exact_gamma_three_identity` checks an independently simplified algebraic identity near the switch. |
| Shock forward 227:32 `&&` to `||` (1) | `shock_pressure_at_exact_state_preserves_bits` uses the exact squared ratio 1024/1375. |
| Shock forward 222:22 `<` to `<=` (1) | `shock_pressure_decreases_across_large_mach_switch` checks adjacent inputs at exact gamma=17/16. |
| Shock inverse 219:32 `*` to `+` or `/`, 219:57 `*` to `+` (3) | `downstream_domain_errors_keep_their_reason` checks excluded endpoints and the exact gamma=7 upstream squared Mach 43/15. |

## Validation

The initial full-suite mutation command found 852 candidates and passed its
unmutated baseline; it was interrupted because each test phase took tens of
seconds. The exact 31-candidate sweep with `-- --lib --test
mutants_3_rayleigh_inverse_fanno_inverse` completed with 12 caught and 19 missed.
Three enhanced regressions then caught the division limit and logical-OR branch
in a two-candidate rerun, and the switch comparison in a one-candidate rerun.
Combined results: 15 caught, 16 missed (15 equivalent and one unresolved), with
no timeouts.
The unrestricted 852-candidate sweep remains unfinished, so this report does not
claim to classify additional survivors outside the supplied list.

The final 11 new tests pass with both default features and no_std, each in less
than one second; focused clippy and formatting checks also pass.

`cargo test --offline --locked -j 2` also passes for the final tree.

The full gate passed every stage preceding its final XLL Wine harness, including
all final Rust tests, both feature modes, binding replays and lint checks. At the
harness it exited 1 because wineserver cannot create its server directory under
read-only `/run/user/1000`. A second full run with `XDG_RUNTIME_DIR` set to a
private directory under `target/` reached the same failure. No gate configuration
was changed, and neither run printed `GATE GREEN`. This environment blocker is
additional to the unresolved mutation and unfinished unrestricted sweep.

Previously uncaught: 31; killed by this row: pending verification; equivalent: pending verification.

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
| `normal_shock.rs:222:22` | `<` to `<=` | At gamma=2 and Mach=1e6 the branches differ by 30 output ulps; the original is farther from the exact rational reference, so this is not an equivalence and needs a regression that respects the reference-value rule. |
| `rayleigh_inverse.rs:354:44` | `<` to `<=` | The predicates differ if the computed low part is zero and ratio equals the high part; neither a reachable input nor a proof excluding it has been established. |

A bounded random f32 endpoint probe was interrupted without finding a zero low
part; that search is not a proof. These two entries remain unresolved and this
row is partial.

An existing production limitation was observed, without changing production code:
`normal_shock_mach_from_temperature_ratio(1e100_f64, next_float_above_one)`
returns `NoValue` because squaring the quadratic coefficient overflows, although
the physical root is finite and near Mach one. The regression uses gamma=1e60,
where that intermediate remains finite.

A second production limitation was observed at `normal_shock.rs:236`:
`normal_shock_total_pressure_ratio(3.0_f64, 1e154)` returns zero after the
intermediate `2 * gamma * w` overflows, while the exact gamma=3 identity gives
a positive representable result near `4 / (sqrt(3) * 1e154)`.

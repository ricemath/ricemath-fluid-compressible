Mutants not caught before this row: 10; killed by this row: 4; listed as equivalent: 6.

| Location | Mutation | Reason |
| --- | --- | --- |
| src/normal_shock_inverse.rs:133 `normal_shock_mach_from_density_ratio` | `+` to `-` | Killed: every ratio then takes the near-limit path `2 r / (2 - (g - 1)(r - 1))`, which gives the float below 3 at the gamma 1.3, Mach 3 fixture row (`density_inverse_gives_exact_mach_three_at_gamma_1_3`). |
| src/normal_shock_inverse.rs:138 `normal_shock_mach_from_density_ratio` | `*` to `+` | Killed by the same test: the threshold `gp1 + EPSILON` is above every `denom`, so every ratio takes the near-limit path. |
| src/normal_shock_inverse.rs:138 `normal_shock_mach_from_density_ratio` | `*` to `/` | Killed by the same test: the threshold `gp1 / EPSILON` is above every `denom`, so every ratio takes the near-limit path. |
| src/normal_shock_inverse.rs:145 `normal_shock_mach_from_density_ratio` | `>` to `>=` (`delta`) | Killed: at inputs where `2 - (g - 1)(r - 1)` rounds to 0 and the rounded gamma limit is above gamma, the mutant returns the "not a finite value" error instead of the limit error (`density_inverse_at_rounded_limit_reports_the_limit`). |
| src/normal_shock_inverse.rs:198 `normal_shock_mach_from_temperature_ratio` | `*` to `+` | Equivalent: `four = T::TWO * T::TWO`, and `2 + 2` is exactly `2 * 2` in every float type. |
| src/fanno_inverse.rs:215 `fanno_mach_from_temperature_ratio` | `>` to `>=` | Equivalent: at `ratio == 1` the second operand `(ratio - 1) * 2 > gamma - 1` is `0 > gamma - 1`, which is false because `check_gamma` admits only `gamma > 1`. |
| src/normal_shock.rs:237 `normal_shock_total_pressure_ratio` | `<` to `<=` (col 12, `gm1 < 0.01`) | Equivalent: for `1 < gamma < 2` the value `gamma - 1` is exact and a multiple of the unit in the last place of 1, and `T::from_f64(0.01)` is not such a multiple (nor is it `gamma - 1` for any larger gamma), so `gm1 == 0.01` never holds. |
| src/normal_shock.rs:237 `normal_shock_total_pressure_ratio` | `<` to `<=` (col 40, `mach < 1e6`) | Equivalent: at `mach == 1e6` with `gamma - 1 < 0.01` the exponent of both forms is below -2000, so both forms give `exp` = 0 exactly, the same value. |
| src/solve.rs:106 `solve_monotone` | `<` to `<=` (`g_lo < 0`) | Equivalent: `g_lo = f_lo - target` is 0 only when `f_lo == target` (exact subtraction with gradual underflow), and that case has returned `lo` before this line. |
| src/solve.rs:128 `solve_monotone` | `<` to `<=` (`gx < 0`) | Equivalent: `gx = fx - target` is 0 only when `fx == target`, and that case has returned `x` on the line before. |

The four killed mutants were applied by hand and each one fails `tests/mutants_5_normal_shock_inverse_normal_shock.rs`.
No defect found in the real code. Note: on the f64 fixture rows the near-limit form gives the correctly rounded
oracle bits on 42 of 54 rows and the real form on 40; both are inside the fixture tolerance.

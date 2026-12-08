Mutants not caught before this row: 17; killed by this row: 2; listed as equivalent: 15.

| Location | Mutation | Reason |
| --- | --- | --- |
| src/rayleigh_inverse.rs:110 `rayleigh_mach_from_total_temperature_ratio` | `<` to `<=` (col 44, `ratio < EPSILON^2`) | Killed: at ratio exactly `EPSILON^2` with gamma 1e6 the solver gives the best float and the leading-term shortcut gives the float above it (`ratio_exactly_epsilon_squared_goes_to_the_solver`). |
| src/rayleigh_inverse.rs:110 `rayleigh_mach_from_total_temperature_ratio` | `*` to `+` (col 57, `EPSILON * EPSILON`) | Killed: just below `2 EPSILON` with gamma 1.4 the leading-term shortcut is not the best float (`ratios_just_below_two_epsilon_go_to_the_solver`). |
| src/fanno_inverse.rs:215 `fanno_mach_from_temperature_ratio` | `>` to `>=` | Equivalent: at `ratio == 1` the second operand `(ratio - 1) * 2 > gamma - 1` is `0 > gamma - 1`, false because `check_gamma` admits only `gamma > 1`. |
| src/normal_shock.rs:237 `normal_shock_total_pressure_ratio` | `<` to `<=` (col 12, `gm1 < 0.01`) | Equivalent: for `1 < gamma < 2` the value `gamma - 1` is exact and a multiple of the ulp of 1, and `T::from_f64(0.01)` is not such a multiple (nor `gamma - 1` for a larger gamma), so `gm1 == 0.01` never holds. |
| src/normal_shock.rs:237 `normal_shock_total_pressure_ratio` | `<` to `<=` (col 40, `mach < 1e6`) | Equivalent: at `mach == 1e6` with `gamma - 1 < 0.01` the exponent of both forms is below -2000, so both forms give `exp` = 0 exactly. |
| src/normal_shock_inverse.rs:198 `normal_shock_mach_from_temperature_ratio` | `*` to `+` | Equivalent: `four = T::TWO * T::TWO`, and `2 + 2` is exactly `2 * 2` in every float type. |
| src/rayleigh_inverse.rs:98 `rayleigh_mach_from_total_temperature_ratio` | `>` to `>=` (`ratio > 1`) | Equivalent: `ratio == 1` has returned Mach 1 on line 94, so `ratio >= 1` and `ratio > 1` agree on every ratio that reaches line 98. |
| src/rayleigh_inverse.rs:173 `rayleigh_mach_from_total_pressure_ratio` | `<` to `<=` (`ratio < 1`) | Equivalent: `ratio == 1` has returned Mach 1 on line 170. |
| src/rayleigh_inverse.rs:193 `rayleigh_mach_from_total_pressure_ratio` | guard `regime == Regime::Subsonic` to `true` | Equivalent: on the supersonic branch `solve_monotone` never returns `NoValue`, because `total_pressure_at` maps an overflow of the forward ratio to `T::MAX`, so the growing bracket reaches a value at or above every finite target before `hi` doubles past the largest float. |
| src/rayleigh_inverse.rs:262 `two_prod` | `>` to `>=` (`MANTISSA_DIGITS > 30`) | Equivalent: `MANTISSA_DIGITS` is 24 (`f32`) or 53 (`f64`), never 30. |
| src/rayleigh_inverse.rs:312 `dd_ln1p` | `+=` to `*=` (`steps`) | Equivalent: the guard `steps > 4096` is never reached, because each step halves `x - 1`, so a finite `x` drops to 1/2 in at most about 1030 steps and a NaN `x` ends the loop at once. |
| src/rayleigh_inverse.rs:312 `dd_ln1p` | `+=` to `-=` (`steps`) | Equivalent: same fact; the guard is never reached by the real count. |
| src/rayleigh_inverse.rs:313 `dd_ln1p` | `>` to `==` (`steps > 4096`) | Equivalent: same fact; `steps` never reaches 4096. |
| src/rayleigh_inverse.rs:313 `dd_ln1p` | `>` to `>=` (`steps > 4096`) | Equivalent: same fact; `steps` never reaches 4096. |
| src/rayleigh_inverse.rs:368 `ratio_above_mach0_total_pressure` | `<` to `<=` (`p0.1 < 0`) | Equivalent: the low part `p0.1` of `2 exp(-ln(1 + u) / (2 u))` is never exactly 0 in practice (the value is transcendental); an exhaustive search of every `f32` gamma in (1, 8) found none. |
| src/solve.rs:106 `solve_monotone` | `<` to `<=` (`g_lo < 0`) | Equivalent: `g_lo = f_lo - target` is 0 only when `f_lo == target` (exact subtraction with gradual underflow), and that case has returned `lo` on line 97. |
| src/solve.rs:128 `solve_monotone` | `<` to `<=` (`gx < 0`) | Equivalent: `gx = fx - target` is 0 only when `fx == target`, and that case has returned `x` on line 124. |

The two killed mutants were applied by hand and each one fails `tests/mutants_6_rayleigh_inverse_normal_shock.rs`.
No defect found in the real code. The `f64` search for line 368 was not exhaustive; the `f32` search above 8 was not completed.

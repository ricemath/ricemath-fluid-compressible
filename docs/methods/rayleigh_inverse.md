# Methods: rayleigh_inverse

Start equations: the forward relations of `docs/methods/rayleigh.md` (derived there from continuity, momentum, the perfect gas and the isentropic relations). Each function here inverts one of them. `gamma` (`g`) is above 1; `ratio` is finite and at least 0; the Mach number is at least 0. `regime` is `Subsonic` (`M <= 1`) or `Supersonic` (`M >= 1`).

## rayleigh_mach_from_total_temperature_ratio

Calculates `M` from `T0/T0*`. `T0/T0*` rises from 0 at Mach 0 to 1 at Mach 1 and then falls toward `(g^2 - 1)/g^2` as `M` grows without bound (the limit of the formula `2 (g+1)(r + h)/(r + g)^2` for `r -> 0`). So the subsonic branch needs `0 <= ratio <= 1`; the supersonic branch needs `limit < ratio <= 1`; others are `NoValue`. Steps in the code: `ratio = 1` gives 1; check the limits; subsonic `ratio = 0` gives 0; for a subsonic ratio under `EPSILON^2` the leading term `M = sqrt(ratio/(2 (g+1)))` is returned (from `T0/T0* = 2 (g+1) M^2 (1 + O(M^2))`, so the solver is not given subnormal input); else `solve_monotone` on `rayleigh_total_temperature_ratio` with the bracket (0, 1) subsonic, or (1, 2) with growth upward supersonic. The root is unique on each branch because the forward function is monotone there.

## rayleigh_mach_from_total_pressure_ratio

Calculates `M` from `p0/p0*`, which is at least 1 (it is 1 at Mach 1 and rises on both sides). `ratio < 1` is `NoValue`; `ratio = 1` gives 1. A subsonic ratio above the value at Mach 0 is `NoValue`; the code compares with the exact limit computed with double-float pairs (`two_sum`, `two_prod` and the `dd_` helpers), because the float value at Mach 0 can sit one ulp from the exact limit. Then `solve_monotone` on the forward function with the bracket (0, 1) subsonic or (1, 2) with growth upward supersonic. A `NoValue` from the solver on the subsonic branch in the one-ulp gap returns 0.

## rayleigh_mach_from_pressure_ratio

Calculates `M` from `p/p*`. Derivation: solve `p/p* = (g+1)/(1 + g M^2)` for `M`: `M = sqrt(((g+1)/ratio - 1)/g)`. The code evaluates that expression. The ratio must be above 0 and at most `g + 1` (the value at Mach 0); the limit `g + 1` is compared with its rounding error (`two_sum`), so that a ratio equal to the float that rounded up is `NoValue`. There is one Mach number for each ratio, so no regime is needed.

# Methods: fanno_inverse

The functions invert the relations of `docs/methods/fanno.md` on the subsonic branch of the closed forms. `ratio` is finite and at least 0 (`InvalidInput`).

## fanno_mach_from_temperature_ratio

Solve `T/T* = c/Y` for `M`: `M = sqrt( (c/r - 1) 2/(k-1) )`. `NoValue` when `r = 0` or `r` is above `c` (the value at Mach 0); the code compares `(r - 1) 2 > k - 1` so that `k + 1` is not rounded up.

## fanno_mach_from_pressure_ratio

Solve `r = sqrt(c/Y)/M` for `u = M^2`: `r^2 u (1 + b u) = c` with `b = (k-1)/2`, a quadratic. The positive root is `u = (-1 + sqrt(1 + 4 b c/r^2))/(2 b)`. The code uses the equal form `2c / (r^2 (1 + sqrt(1 + 2 (k-1) c/r^2)))`, which does not lose digits when `r` is large. `NoValue` when `r = 0`.

## fanno_mach_from_friction_parameter

Steps in the code: the private bracketing solver on `fanno_friction_parameter`. No closed form. In the gap list: the forward function has no source read.

## fanno_mach_from_total_pressure_ratio

Steps in the code: the private bracketing solver on `fanno_total_pressure_ratio` (the isentropic area ratio). No closed form. In the gap list: no source was read for the method.

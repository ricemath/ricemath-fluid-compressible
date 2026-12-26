# Methods: normal_shock_inverse

The functions invert the relations of `docs/methods/normal_shock.md`. `ratio` or `mach2` is finite and at least 0 (`InvalidInput`). A ratio below 1 is `NoValue`; a ratio of 1 gives Mach 1.

## normal_shock_mach_from_pressure_ratio

Solve `p2/p1 = 1 + 2k (M^2 - 1)/(k+1)` for `M`: `M = sqrt(1 + (k+1)/(2k) (r - 1))`.

## normal_shock_mach_from_density_ratio

Solve `r = (k+1) M^2/(2 + (k-1) M^2)`: `M^2 = 2 r / ((k+1) - (k-1) r)`. The ratio at or above `(k+1)/(k-1)` is `NoValue`. Steps in the code: when the denominator is within one epsilon of 0, the code uses `2 - (k-1)(r-1)` to decide whether the input is the excluded limit or a finite result.

## normal_shock_mach_from_temperature_ratio

`T2/T1 = (p2/p1)/(rho2/rho1) = (2 k u - (k-1))(2 + (k-1) u) / ((k+1)^2 u)` with `u = M^2`. This is the quadratic `2k(k-1) u^2 - nb u - 2(k-1) = 0` with `nb = 2 (k-1)^2 + (r - 1)(k+1)^2`. The product of the roots is negative, so the positive root is `u = (nb + sqrt(nb^2 + 16 k (k-1)^2)) / (4 k (k-1))`, and `M = sqrt(u)`.

## normal_shock_mach_from_downstream_mach

Solve `M2^2 = (2 + (k-1) u)/(2 k u - (k-1))` for `u = M^2`: `u = (2 + (k-1) M2^2)/(2 k M2^2 - (k-1))`. `NoValue` when `mach2` is above 1 or `M2^2 <= (k-1)/(2k)`, the limit at infinite Mach number.

## normal_shock_mach_from_total_pressure_ratio

Calculates the Mach number from `p02/p01`. Steps in the code: the private bracketing solver on `normal_shock_total_pressure_ratio`, which falls from 1 as the Mach number rises. No closed form. In the gap list: no source was read for the method.

# Methods: oblique

Start equations: the normal-shock relations of `docs/methods/normal_shock.md` applied to the velocity component normal to the wave, and the rule that the velocity component along the wave does not change across it. `gamma` is the ratio of specific heats (above 1), `M` the upstream Mach number (at least 1), `beta` the wave angle in radians from the upstream flow (above 0, at most pi/2), `theta` the flow deflection in radians. `s = sin(beta)`, `c = cos(beta)`, `Mn = M s`. A wave angle with `Mn < 1` is below the Mach angle and gives `NoValue`.

## oblique_shock_deflection

Calculates `theta` for a given `M` and `beta`. Derivation: the density ratio of the normal component is `r = (g+1) Mn^2/((g-1) Mn^2 + 2)` and the along-wave component is the same on both sides, so `tan(beta - theta) = tan(beta)/r`. With `k = 1/r`, `tan(theta) = tan(beta)(1-k)/(1 + k tan^2(beta))`. Use `1 - k = 2(Mn^2 - 1)/((g+1) Mn^2)`, multiply the top and the bottom by `cos^2(beta)` and use `(g+1)c^2 + (g-1)s^2 = g + cos(2 beta)`. The result is `tan(theta) = 2 cot(beta)(M^2 s^2 - 1)/(M^2 (g + cos(2 beta)) + 2)`. Steps in the code: after the input checks (`check_gamma`, `check_at_least_one`, `check_wave_angle`, the Mach-angle rule), `deflection_of` returns `atan2(2 c (Mn - 1)(Mn + 1), s (M^2 (g + (c - s)(c + s)) + 2))`; the product `(Mn-1)(Mn+1)` and `(c-s)(c+s)` avoid cancellation. The result passes `value` (nonfinite is `NoValue`). Range: `beta` from the Mach angle to pi/2; theta is 0 at both ends.

## oblique_shock_downstream_mach

Calculates `M2`. Derivation: the normal component after the wave has `Mn2^2 = ((g-1) Mn^2 + 2)/(2 g Mn^2 - (g-1))` (the normal-shock Mach relation). The flow direction is `beta - theta = delta` with `tan(delta) = tan(beta)((g-1) Mn^2 + 2)/((g+1) Mn^2)` (from the section above). Then `M2 = Mn2/sin(delta)`. Steps in the code: `rn = 1/Mn^2`; `delta = atan2(s ((g-1) + 2 rn), c (g+1))`; `M2 = sqrt((2 rn + g - 1)/(2 g - (g-1) rn))/sin(delta)`. This form needs no subtraction `beta - theta`. Errors as for the deflection.

## oblique_shock_max_deflection

Calculates the largest `theta` of an attached shock at the given `M`. The code uses a closed form in `x = M^2`, `w = (M-1)(M+1)`: `root = sqrt((g+1)(((g+1)x + 8(g-1))x + 16))`, `a = (3g-1)x + 4`, `frac = 2((g-1)x + 2)/(a + root)`, `cos^2(beta) = w frac/x`, then the deflection of the section above at that `beta` with `Mn^2 - 1 = w (1 - frac)`. The code is the `critical_point` helper with `sonic = false`; it returns the pair (wave angle, deflection) and this function gives the deflection. The derivation of the closed form (the zero of `d theta/d beta`) is not written here. In the gap list. At `M = 1` the result is 0.

## oblique_shock_max_deflection_wave_angle

The wave angle of the same point: `beta = atan2(sqrt(1 - cos^2), sqrt(cos^2))` from the helper `critical_point` with `sonic = false`. At `M = 1` the result is pi/2. In the gap list for the same reason.

## oblique_shock_sonic_wave_angle

The wave angle at which `M2 = 1`. The code uses the same helper with `sonic = true`: `root = sqrt((g+1)(((g+1)x - 2(3-g))x + g + 9))`, `a = (3g-1)x + (3-g)`, the same `frac`, `cos^2(beta)` and `beta`. The derivation (set `M2 = 1` in the downstream relation and solve for `sin^2(beta)`) is not written here. In the gap list. At `M = 1` the result is pi/2.

## oblique_shock_sonic_deflection

The deflection at the sonic point: the second value of the helper with `sonic = true`, `theta = atan2(2 sqrt(om) ms1, sqrt(s2)(x((g-1) + 2 om) + 2))` with `om = cos^2(beta)`, `s2 = 1 - om`, `ms1 = w (1 - frac)`. It is the deflection formula with `cos^2` as the input, so there is no cancellation near Mach 1. In the gap list for the same reason. At `M = 1` the result is 0.

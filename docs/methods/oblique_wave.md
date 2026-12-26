# Methods: oblique_wave

## oblique_shock_wave_angle

Calculates the wave angle `beta` of an attached shock from `gamma`, the upstream Mach number `M` (at least 1), the deflection `theta` (radians, 0 or more) and the branch (`Weak` or `Strong`). It inverts the theta-beta-M relation of `docs/methods/oblique.md#oblique_shock_deflection`; there is no closed form in the code.

Steps in the code: check `gamma`, `M` and `theta`. If `theta = 0`: weak is the Mach angle (`atan2(1, sqrt((M-1)(M+1)))` for `M <= 2`, `asin(1/M)` above) and strong is pi/2. Else take `beta_max` from `oblique_shock_max_deflection_wave_angle` and `theta_max = deflection_of(gamma, M, beta_max)`. If `theta > theta_max` the result is `NoValue` (detached shock). Else call `solve_monotone` on `deflection_of` with the bracket (Mach angle, `beta_max`) for weak or (`beta_max`, pi/2) for strong, with no bracket growth and the target `theta`. The result passes `value`. Near `theta_max` the two branches meet and the angle is ill-conditioned. In the gap list: the method is a numeric root of a formula whose source was not read.

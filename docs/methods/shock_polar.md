# Methods: shock_polar

Start equations: the normal-shock relations of `docs/methods/normal_shock.md` for the component normal to the wave, and the rule that the velocity along the wave does not change. `beta` is the wave angle (radians); `s = sin(beta)`, `c = cos(beta)`. The inputs are checked by `oblique_shock_deflection` (below the Mach angle is `NoValue`).

## shock_polar_velocity

Calculates the velocity behind the shock in units of the upstream speed, as the pair (component along the upstream flow, component across it). Derivation: the upstream velocity has the component `c` along the wave and `s` normal to it. After the shock the normal component is `s/r` with `r` the density ratio, and the along-wave component is still `c`. The component along the upstream direction is `c*c + (s/r) s = 1 - (1 - 1/r) s^2`; the component across it is `c s - (s/r) c = (1 - 1/r) s c`. Steps in the code: `loss = 1 - 1/normal_shock_density_ratio(gamma, max(M s, 1))`; return `(1 - loss s s, loss s c)`, each through `value`.

## shock_polar_pressure

Calculates the pair (deflection `theta`, `p2/p1`). The deflection is `oblique_shock_deflection`; the pressure ratio is `normal_shock_pressure_ratio(gamma, max(M s, 1))`, because the pressure jump depends only on the normal Mach number (see `docs/methods/normal_shock.md`).

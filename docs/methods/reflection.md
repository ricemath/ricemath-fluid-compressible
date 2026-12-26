# Methods: reflection

Start equations: the oblique-shock relations of `docs/methods/oblique.md` and the normal-shock pressure ratio of `docs/methods/normal_shock.md`. Inputs: `gamma` above 1, Mach numbers at least 1.

## oblique_shock_regular_reflection

Calculates the reflection of an oblique shock from a plane wall. Derivation: the incident shock turns the flow by `theta` away from the wall direction; the wall needs the flow parallel to it, so the reflected shock must turn the flow back by the same `theta` in the opposite sense. In the frame of the flow behind the incident shock (Mach `M2`), the reflected shock is an oblique shock with deflection `theta`. The wall angle is `beta2 - theta`, and the total pressure ratio is the product of the two normal-component ratios.

Steps in the code: `theta = oblique_shock_deflection(gamma, M, beta)`; `M2 = oblique_shock_downstream_mach(...)`; if `M2 < 1` the result is `NoValue`; `beta2 = oblique_shock_wave_angle(gamma, M2, max(theta, 0), branch)`; `p = ratio(Mn1) * ratio(Mn2)` with `Mn1 = max(M sin(beta), 1)` and `Mn2 = max(M2 sin(beta2), 1)` through `normal_shock_pressure_ratio`; the final Mach number is `oblique_shock_downstream_mach(gamma, M2, beta2)`. The result type holds the deflection, `M2`, `beta2`, `beta2 - theta`, the final Mach number and the pressure ratio. Errors are those of the called functions; a deflection above the maximum of the second shock is `NoValue`.

## end_wall_reflected_shock_pressure_ratio

Calculates `p5/p2`, the pressure behind the reflected shock over the pressure behind the incident shock, for a normal shock of Mach `Ms` that reflects from a closed end wall. Steps in the code: check `gamma` and `Ms`; `r = normal_shock_pressure_ratio(gamma, Ms)` (the incident ratio `p2/p1`); the result is `((3 g - 1) r - (g - 1))/((g - 1) r + g + 1)` through `value`. At `Ms = 1` the result is 1. The derivation (a moving shock with gas at rest behind it) is not written here. In the gap list.

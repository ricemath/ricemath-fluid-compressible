# Methods: isentropic_inverse

The functions invert the relations of `docs/methods/isentropic.md`. `ratio` is finite and at least 0 (`InvalidInput` otherwise). A ratio below 1 has no Mach number (`NoValue`).

## isentropic_mach_from_temperature_ratio

Calculates the Mach number from `T0/T`. Derivation: solve `T0/T = 1 + (k-1) M^2/2` for `M`: `M = sqrt(2 (r - 1) / (k - 1))`. Steps in the code: `q = (r - 1) * 2 / (k - 1)`, then `sqrt(q)`.

## isentropic_mach_from_pressure_ratio

Calculates the Mach number from `p0/p`. Derivation: solve `p0/p = (1 + q)^(k/(k-1))` for `q`: `M = sqrt( 2/(k-1) ((p0/p)^((k-1)/k) - 1) )`. Steps in the code: `exp_m1((k-1)/k * ln r)` keeps the digits for a ratio near 1; then the square root.

## isentropic_mach_from_density_ratio

Calculates the Mach number from `rho0/rho`. Derivation: solve `rho0/rho = (1 + q)^(1/(k-1))`: `M = sqrt( 2/(k-1) ((rho0/rho)^(k-1) - 1) )`. Steps in the code: `exp_m1((k-1) ln r)`, then the square root.

## isentropic_mach_from_area_ratio

Calculates the Mach number from `A/A*` on the subsonic or supersonic branch. `A/A*` below 1 is `NoValue`; `A/A* = 1` gives 1 on both branches. Steps in the code: the private bracketing solver of `src/solve.rs` on `isentropic_area_ratio`, which is monotone on each branch. It has no closed form. The stop rule is the one of that solver. The function is in the gap list: no source was read for the method.

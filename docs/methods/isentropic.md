# Methods: isentropic

Start equations for the four functions: perfect gas `p = rho R T`, `h = cp T`, `cp = k R / (k - 1)`, speed of sound `a^2 = k R T`, energy `h + V^2/2 = h0`, isentropic change `p / rho^k = constant`, and mass flow `rho V A = constant`. `k` is `gamma` in the code. `q = (k - 1) M^2 / 2`.

## isentropic_temperature_ratio

Calculates `T0/T`, the stagnation temperature over the static temperature (no unit).

Derivation: `cp T + V^2/2 = cp T0`. Divide by `cp T` and use `V^2 = M^2 k R T`, `cp = k R/(k-1)`: `T0/T = 1 + (k-1) M^2 / 2`.

Steps in the code: check `gamma` finite and above 1, `mach` finite and at least 0; compute `q`; return `1 + q`; `NoValue` when the result is not finite. Range: `gamma > 1`, `mach >= 0`.

## isentropic_pressure_ratio

Calculates `p0/p` (no unit).

Derivation: along the isentrope `p/p0 = (T/T0)^(k/(k-1))` (from `p rho^-k` constant and `p = rho R T`). So `p0/p = (1 + q)^(k/(k-1))`.

Steps in the code: same input checks; `p0/p = exp(k/(k-1) * ln_1p(q))`; the `ln_1p` form keeps the digits for small `q`. `NoValue` above the largest value of the type.

## isentropic_density_ratio

Calculates `rho0/rho` (no unit).

Derivation: `rho = p/(R T)` and the two relations above give `rho0/rho = (1 + q)^(1/(k-1))`.

Steps in the code: `exp(ln_1p(q) / (k-1))`, with the same input checks and `NoValue` rule.

## isentropic_area_ratio

Calculates `A/A*`, the area over the area of the sonic section (no unit). `mach` must be above 0.

Derivation: the mass flow is the same at the section and at the sonic section, so `A/A* = (rho* V*) / (rho V)`. With the three relations above and `rho V = rho M a`: `A/A* = (1/M) [ (2/(k+1)) (1 + q) ]^((k+1)/(2(k-1)))`. Because `1 + (k-1)(M^2-1)/(k+1) = (2/(k+1))(1+q)`, the code uses `d = (k-1)(M-1)(M+1)/(k+1)` and `e = (k+1)/(2(k-1))`.

Steps in the code: `A/A* = exp(e ln_1p(d) - ln M)`; the product `(M-1)(M+1)` avoids the loss of digits near Mach 1. `NoValue` when the result is not finite.

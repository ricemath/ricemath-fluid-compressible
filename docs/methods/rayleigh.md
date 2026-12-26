# Methods: rayleigh

Start equations: flow in a duct of constant area with heat addition and no friction. Continuity `rho V = rho* V*`; momentum `p + rho V^2 = p* + rho* V*^2`; the perfect gas `p = rho R T`, `a^2 = g R T`, `V = M a`; the isentropic relations `T0/T = Y`, `p0/p = Y^(g/(g-1))` with `Y = 1 + (g-1) M^2/2` (see `docs/methods/isentropic.md`). A star marks the sonic state (`M = 1`) of the same flow. `gamma` (`g`) is above 1; `M` is at least 0 (above 0 for the density ratio, which is infinite at Mach 0). `r = 1/M^2`.

## rayleigh_pressure_ratio

`p/p* = (g+1)/(1 + g M^2)`. Derivation: `rho V^2 = g p M^2`, so the momentum equation is `p(1 + g M^2) = p*(1 + g)`. The code computes `(g+1)/(1 + g M M)`.

## rayleigh_temperature_ratio

`T/T* = ((g+1) M/(1 + g M^2))^2`. Derivation: `V = M sqrt(g R T)` and continuity give `rho/rho* = V*/V`, so `p/p* = (T/T*)(V*/V)`; with `V/V* = M sqrt(T/T*)` (the speed of sound goes as `sqrt(T)`, and `M* = 1`) this is `sqrt(T/T*)/M`; so `sqrt(T/T*) = M p/p*`. The code computes `t = (g+1)/(1/M + g M)` and returns `t*t`; it is 0 at Mach 0.

## rayleigh_density_ratio

`rho/rho* = V*/V`, and `V/V* = M^2 p/p*` (from `V/V* = M sqrt(T/T*)` and the line above), so `rho/rho* = (1 + g M^2)/((g+1) M^2) = (r + g)/(g+1)`. The code computes `(r + g)/(g + 1)` with `r = 1/(M M)`.

## rayleigh_velocity_ratio

`V/V* = (g+1) M^2/(1 + g M^2) = (g+1)/(r + g)`. The code computes it in the second form; it is 0 at Mach 0.

## rayleigh_total_temperature_ratio

`T0/T0* = (T/T*)(Y/Y*)` with `Y* = (g+1)/2`, so `T0/T0* = 2 (g+1) M^2 (1 + q)/(1 + g M^2)^2` with `q = (g-1) M^2/2`. Multiplying the top and the bottom by `r^2` gives `2 (g+1)(r + h)/(r + g)^2` with `h = (g-1)/2`. Steps in the code: for `M <= 1` the first form with `q` from `half_gamma_minus_one_mach_squared`; for `M > 1` the second form (no overflow for large `M`).

## rayleigh_total_pressure_ratio

`p0/p0* = (p/p*)(Y/Y*)^(g/(g-1))` with `Y/Y* = 1 + (g-1)(M^2-1)/(g+1)`. Steps in the code: `w = (M-1)(M+1)`, `p = (g+1)/(1 + g M M)`, `x = g/(g-1) ln_1p((g-1) w/(g+1))`, result `exp(x + ln p)`; adding the logarithms keeps a finite value where `exp(x)` alone overflows. All results pass `value`.

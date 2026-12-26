# Methods: pipe_flow

Start equations: steady flow of a perfect gas (`p = rho R T`) in a pipe of constant diameter `D` and length `L`; the mass flux `G = rho u` is constant along the pipe; the momentum balance with wall friction `dp + rho u du + f rho u^2 dx/(2 D) = 0` where `f` is the Darcy friction factor. `N = f L/D` is the loss number (no unit). SI units: Pa, K, J/(kg K), m, kg/(m^2 s). Inputs that must be above 0 are checked by `check_positive`, others by `check_non_negative`; the error kinds are `InvalidInput` and `NoValue`. The private `bisect` halves a bracket at most 400 times, stops when the midpoint equals an end, and does not evaluate the ends.

Isothermal derivation: with `u = G R T/p` and `du = -G R T dp/p^2`, the momentum balance becomes `(p - G^2 R T/p) dp = -f G^2 R T dx/(2 D)`. Integrate from `p1` at `x = 0` to `p2` at `x = L`: `p1^2 - p2^2 = G^2 R T (N + 2 ln(p1/p2))`. For a given `p1` the pressure gradient is unbounded where `p = G sqrt(R T)` (the factor of `dp` is zero), so the largest flux has `p2* = G sqrt(R T)` (the outlet Mach number is `1/sqrt(k)`); substituting `G^2 R T = p2*^2` gives, with `r = p1/p2*`, `r^2 - 1 = N + 2 ln r`.

## isothermal_choke_pressure_ratio

Calculates `r = p1/p2*` from `loss = N`, the root of `r^2 - 1 = N + 2 ln r` (above). Steps in the code: `loss >= 0` is checked; `N = 0` gives `r = 1`; else `s = r - 1` solves `s (s + 2) - 2 ln_1p(s) - N = 0` by `bisect` on `[0, sqrt(N)]` (negative at 0, and `sqrt(N)` is above the root); the result is `1 + s` through `value`.

## isothermal_mass_flux

Calculates `G` from `p1`, `p2`, `T`, `R`, `f`, `L`, `D`. `p2 > p1` is `InvalidInput`. Steps in the code: `N = f L/D`; `p2* = p1/(1 + s)` with `s` from the choke solve above; if `p2 < p2*` the flow is choked: `G = p2*/sqrt(R T)`, the outlet pressure is `p2*` and `choked = true`. Else `G = sqrt((p1 - p2)(p1 + p2)/(R T (N + 2 ln_1p((p1 - p2)/p2))))`, which is the integrated equation solved for `G` (`ln(p1/p2) = ln_1p((p1-p2)/p2)`); `p2 = p1` gives 0.

## isothermal_outlet_pressure

Calculates `p2` from `p1` and `G`. With `x = p2/p1` and `b = G^2 R T/p1^2` the integrated equation is `1 - x^2 = b (N - 2 ln x)`. Steps in the code: `G = 0` gives `p1`; `b > x*^2` with `x* = 1/(1 + s)` (the choke ratio) is `NoValue` (the flux is above the choked maximum); else `bisect` on `psi(x) = (1 - x)(1 + x) - b (N - 2 ln x)` over `[x*, 1]` (`psi >= 0` at `x*`, `< 0` at 1); the result is `p1 x`.

## isothermal_inlet_pressure

Calculates `p1` from `p2` and `G`. With `s = p1/p2 - 1` and `a = G^2 R T/p2^2` the integrated equation is `s (s + 2) = a (N + 2 ln_1p(s))`. Steps in the code: `G = 0` gives `p2`; `a > 1` (the outlet speed would be above `sqrt(R T)`) is `NoValue`; else `bisect` on `phi(s) = s (s + 2) - a (N + 2 ln_1p(s))` over `[0, sqrt(a N)]`; the result is `p2 (1 + s)`.

## adiabatic_mass_flux

Calculates the flux of adiabatic flow (Fanno flow) from `gamma`, `p1`, `T1`, `p2`, `R` and `loss = N`. The relations used are those of `docs/methods/fanno.md`: `N = F(M1) - F(M2)` and `p2/p1 = P(M2)/P(M1)` with `F` the friction parameter and `P` the pressure ratio `p/p*`. The mass flux of a perfect gas at Mach `M` is `G = rho M sqrt(g R T) = p M sqrt(g/(R T))`. Steps in the code: checks (`p2 > p1` is `InvalidInput`; `loss` must be above 0); `p2 = p1` gives zero flux; `Mc = fanno_mach_from_friction_parameter(gamma, N, Subsonic)`; the choked outlet ratio is `rc = 1/P(Mc)`; if `p2/p1 <= rc` the flow is choked: `M1 = Mc`, `M2 = 1`, `T2 = T1/Tr(Mc)`, outlet pressure `p1 rc`. Else `bisect` on `P(M2(M1))/P(M1) - p2/p1` over `(0, Mc]`, with `M2(M1)` the subsonic Mach number of `F(M1) - N` (not below 0), then `G = p1 M1 sqrt(g/(R T1))`, `T2 = T1 Tr(M2)/Tr(M1)` (`Tr` is `fanno_temperature_ratio`). Only the subsonic branch is solved. In the gap list: it relies on the Fanno relations, for which no source was read.

## volumetric_flow_at_reference

Calculates `Q = m R T_ref/p_ref` in m^3/s: the ideal gas law `rho_ref = p_ref/(R T_ref)` and `Q = m/rho_ref`. Steps in the code: `m >= 0`, the other three above 0, then the product through `value`.

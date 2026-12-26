# Methods: vibrational

Model (the starting equation, stated by the module doc and not derived here): a thermally perfect gas with one harmonic-oscillator vibration mode. With `x = theta_v/T`, `cp/R = g/(g-1) + x^2 e^x/(e^x - 1)^2`, where `g` (`gamma`) is the ratio of specific heats without vibration (above 1; 1.4 for a diatomic gas) and `theta_v > 0` the vibration temperature in K. The caller gives both; no gas table is held. Dissociation, ionisation and dense-gas effects are not in the model. Other start equations: `R = cp - cv`, `gamma(T) = cp/cv`, the energy equation `h + V^2/2 = h0`, the speed of sound `a^2 = gamma(T) R T`, the entropy `ds = cp dT/T - R dp/p`, and the conservation of mass, momentum and energy across a normal shock. All temperatures are in K and above 0.

Integrals of the model, per `R` (the code functions `cp`, `enthalpy`, `entropy`): `h/R = g/(g-1) T + theta_v/(e^x - 1)` (its derivative in `T` is the `cp/R` above), and the temperature part of `s/R = g/(g-1) ln T + x/(e^x - 1) - ln(1 - e^-x)` (its derivative in `T` is `cp/(R T)`). The code writes `e^x - 1` as `-expm1(-x)` scaled by `e^-x` so that large `x` cannot overflow.

## vibrational_gamma

`gamma(T) = cp/(cp - R) = c/(c - 1)` with `c = cp/R` of the model. Steps in the code: check `gamma > 1`, `theta_v > 0`, `T > 0`; `c = g/(g-1) + (x/(1 - e^-x))^2 e^-x`; return `c/(c - 1)` through `value`. It is `g` as `T -> 0` (the extra term of `cp` goes to 0) and falls as the vibration mode fills; for `theta_v = 3055` K, `T = 1500` K and `g = 1.4` the doc test checks that it lies between 1.28 and 1.4.

## vibrational_isentropic_mach

`M = V/a` for an isentropic expansion from total temperature `T0` to static temperature `T`. The energy equation gives `V^2/2 = h(T0) - h(T)`, and `a^2 = gamma(T) R T`, so `M = sqrt(2 (h0 - h)/R/(gamma(T) T))`. Steps in the code: check (`0 < T <= T0`, else `InvalidInput`), `c = cp/R` at `T`, `drop = enthalpy(T0) - enthalpy(T)`, result `sqrt(2 drop/(c/(c-1) T))`.

## vibrational_isentropic_pressure_ratio

`p0/p` for the same expansion. With the entropy the same at both states, `s_T(T0) - R ln p0 = s_T(T) - R ln p`, so `p0/p = exp((s_T(T0) - s_T(T))/R)`. The code returns `exp(entropy(T0) - entropy(T))` through `value`, with the same input checks.

## vibrational_normal_shock

Calculates the ratios `p2/p1`, `rho2/rho1`, `T2/T1` across a normal shock of Mach `M` in gas at `T1`. Derivation: with `e = u2/u1`, continuity gives `rho2/rho1 = 1/e`; momentum gives `p2/p1 = 1 + (u1^2/(R T1))(1 - e)`, where `u1^2/(R T1) = gamma(T1) M^2 = c/(c-1) M^2`; the gas law gives `T2/T1 = (p2/p1) e`; energy gives `(h2 - h1)/R = (u1^2/R)(1 - e^2)/2`. Because `h` is not linear in `T` there is no closed form. Steps in the code: `M <= 1` returns all three ratios as 1 (no shock); else bisect `e` on `(0, 1)` for `MANTISSA_DIGITS` steps on `residual(e) = (h(T1 t)-h1)/R - (1/2) speed T1 (1 - e)(1 + e)` with `t = (1 + speed (1 - e)) e` (negative below the shock root and positive from there up to the trivial root `e = 1`), then take the midpoint `e`, `p2/p1 = 1 + speed (1 - e)`, `rho2/rho1 = 1/e`, `T2/T1 = p2/p1 e`. A `t <= 0` uses `-h1` for the rise. Results pass `value`.

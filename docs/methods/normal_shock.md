# Methods: normal_shock

Start equations: perfect gas (`p = rho R T`, `h = cp T`, `cp = k R/(k-1)`, `a^2 = k R T`) and the three conservation laws across a stationary normal shock: mass `rho1 u1 = rho2 u2`, momentum `p1 + rho1 u1^2 = p2 + rho2 u2^2`, energy `h1 + u1^2/2 = h2 + u2^2/2`. `M` is the upstream Mach number, `x = u2/u1`. `mach` must be at least 1 (`InvalidInput` otherwise); every ratio is 1 and `M2 = 1` at Mach 1. `NoValue` above the largest value of the type.

Common derivation. Momentum gives `p2/p1 = 1 + k M^2 (1 - x)`. Energy gives `T2/T1 = 1 + (k-1)/2 M^2 (1 - x^2)`. The gas law gives `p2/p1 = (T2/T1)/x`. Put these together and multiply by `x`: `(1-x) [1 + (k-1)/2 M^2 (1+x) - k M^2 x] = 0`. For `x != 1`: `x = (2 + (k-1) M^2) / ((k+1) M^2)`, so `rho2/rho1 = 1/x`.

## normal_shock_density_ratio

`rho2/rho1 = (k+1) M^2 / (2 + (k-1) M^2)` from the common derivation. Steps in the code: the stable form of the module doc.

## normal_shock_pressure_ratio

`p2/p1 = 1 + k M^2 (1 - x) = 1 + 2k (M^2 - 1)/(k+1)`, from the common derivation (`1 - x = ((k+1)M^2 - 2 - (k-1)M^2)/((k+1)M^2)`).

## normal_shock_temperature_ratio

`T2/T1 = (p2/p1) / (rho2/rho1)` from the gas law.

## normal_shock_mach

`M2^2 = u2^2/(k R T2) = M^2 x^2 / (T2/T1) = M^2 x / (p2/p1)`, which gives `M2^2 = (2 + (k-1) M^2) / (2 k M^2 - (k-1))`. The code takes the square root of this stable form.

## normal_shock_total_pressure_ratio

Calculates `p02/p01`. The stagnation temperature is the same on both sides, so `p0` changes with the entropy: `s2 - s1 = cp ln(T2/T1) - R ln(p2/p1)` and `p02/p01 = exp(-(s2-s1)/R)`. With `T2/T1 = (p2/p1)/(rho2/rho1)` this is `p02/p01 = (rho2/rho1)^(k/(k-1)) (p2/p1)^(-1/(k-1))`. Since `p2/p1 = (2 k M^2 - (k-1))/(k+1)`, the code form is `(rho2/rho1)^(k/(k-1)) ((k+1)/(2 k M^2 - (k-1)))^(1/(k-1))`.

## normal_shock_pitot_ratio

Calculates `p02/p1`, the Pitot pressure behind the shock over the static pressure before it. `p02/p1 = (p02/p2)(p2/p1)`. The flow behind the shock is brought to rest without loss, so `p02/p2 = (1 + (k-1)/2 M2^2)^(k/(k-1))` (the isentropic relation of `docs/methods/isentropic.md`). Steps in the code: `qq = M2^2/2` from the stable form, `exp(k/(k-1) ln_1p((k-1) qq))`, times `p2/p1`.

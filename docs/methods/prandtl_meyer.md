# Methods: prandtl_meyer

Start equations: the Mach angle `sin(mu) = 1/M` (the definition of a weak pressure wave in a flow of Mach `M`), the energy equation of a perfect gas with `V = M a` and `a^2 = g R T`, and the isentropic relation `T0/T = 1 + (g-1) M^2/2`. `gamma` (`g`) is above 1, `M` is at least 1, angles are in radians. Write `k = (g+1)/(g-1)`.

Derivation of the Prandtl-Meyer function: across a Mach wave the velocity component along the wave does not change. A turn `d(theta)` with a speed change `dV` gives `V cos(mu) = (V + dV) cos(mu - d(theta))`, so to first order `dV cos(mu) = -V d(theta) sin(mu)`, and the magnitude of the turn is `d(theta) = (dV/V) cot(mu) = sqrt(M^2 - 1) dV/V`. From `V = M a` and the isentropic relation, `dV/V = dM/(M (1 + (g-1) M^2/2))`. Put `t = sqrt(M^2 - 1)`; then `dM/M = t dt/(1 + t^2)` and `1 + (g-1) M^2/2 = (g-1)(k + t^2)/2`, so `d(nu) = t^2 dt/((1 + t^2)(k + t^2)) * 2/(g-1)`. Partial fractions (`k - 1 = 2/(g-1)`) give `d(nu) = (k/(k + t^2) - 1/(1 + t^2)) dt`. With `nu(1) = 0` the integral is `nu = sqrt(k) atan(x/sqrt(k)) - atan(x)`, `x = sqrt(M^2 - 1)`.

## prandtl_meyer_angle

Calculates `nu(M)` in radians. Steps in the code: check `gamma` and `M`; `k = (g+1)/(g-1)`, `x = sqrt((M-1)(M+1))`. For `x > 1/2` the closed form above. For `x <= 1/2` the two `atan` terms cancel, so the code sums the series of the integrand, `k/(k+t^2) - 1/(1+t^2) = sum (-1)^m (1 - k^-(m+1)) t^(2m+2)`, integrated term by term: `nu = sum (-1)^m (1 - k^-(m+1)) x^(2m+3)/(2m+3)`. The powers come by repeated multiplication with `1/k` and `x*x`; the loop ends when `|term| <= EPSILON |sum|` or after 80 terms. The result passes `value`. Range: `M >= 1`; `nu(1) = 0`.

## prandtl_meyer_max_angle

Calculates the limit of `nu` for `M -> infinity`: `x -> infinity`, both `atan` go to pi/2, so `nu_max = (pi/2)(sqrt(k) - 1)`. The code returns `FRAC_PI_2 (sqrt(k) - 1)` through `value`. For `gamma = 1.4` it is 130.45 degrees.

## prandtl_meyer_mach

Calculates `M` from `nu`, the inverse of `prandtl_meyer_angle`. Steps in the code: check `gamma` and `nu >= 0`; `nu >= nu_max` is `NoValue`; `nu = 0` gives 1; else `solve_monotone` on `prandtl_meyer_angle(gamma, .)` with the start bracket (1, 2), growth upward and the target `nu`. `nu` is strictly increasing in `M`, so the root is unique. No closed form.

## expansion_fan_mach

Calculates the Mach number after an isentropic turn of `turn` radians. Derivation: `d(nu) = d(theta)` along the turn (the derivation above), so `nu2 = nu1 + turn`. Steps in the code: check inputs (`turn >= 0`), `nu1 = prandtl_meyer_angle(gamma, M)`, then `prandtl_meyer_mach(gamma, nu1 + turn)`; a sum at or above `nu_max` is `NoValue`.

## mach_angle

Calculates `mu = asin(1/M)`, the definition of the Mach angle. Steps in the code: `M <= 2` gives `atan2(1, sqrt((M-1)(M+1)))`, which is exact near `M = 1`; above 2 it gives `asin(1/M)`. `M < 1` is `InvalidInput`.

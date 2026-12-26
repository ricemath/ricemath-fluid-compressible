# Methods: compression

Start equations: ideal gas with a constant compressibility factor `Z`, `p v = Z R T` per mole with `R = 8.31446261815324 J/(mol K)`, `k = cp/cv` constant, reversible work `w = integral of v dp`, isentropic change `T/T1 = (p/p1)^((k-1)/k)`. `PR = p2/p1`. All pressures, temperatures, `Z` and flows are finite and above 0 (`InvalidInput`); `k > 1`; `eta` and `eta_p` in (0, 1].

## isothermal_work_compression

`w = integral of (Z R T / p) dp = Z R T ln(p2/p1)` in J/mol. The code computes `z * R * t * ln(p2/p1)`.

## isentropic_work_compression

With `p v^k` constant and `T` from the isentropic relation, `w_s = (k/(k-1)) Z R T1 (PR^((k-1)/k) - 1)`; the work with isentropic efficiency `eta` is `w_s/eta`. Steps in the code: `a = (k-1)/k`, `m = exp_m1(a ln PR)`, result `z R t1 m / (a eta)`.

## isentropic_t_rise_compression

The isentropic temperature rise is `T1 (PR^((k-1)/k) - 1)`; the actual rise is that value over `eta`. The code returns `t1 + t1 m/eta`, the outlet temperature, with `m` as above.

## polytropic_exponent

Polytropic efficiency `eta_p` is the isentropic enthalpy change over the actual one for a small step, so `dT/T = (k-1)/(k eta_p) dp/p` and `T2/T1 = PR^((k-1)/(k eta_p))`. A polytropic path `p v^n` constant has `T2/T1 = PR^((n-1)/n)`. Equal exponents: `(n-1)/n = (k-1)/(k eta_p)`, so `n = k eta_p / (1 - k (1 - eta_p))`. `NoValue` when the denominator is not above 0.

## polytropic_efficiency_from_exponent

The same equality solved for `eta_p`: `eta_p = n (k-1) / (k (n-1))`. `n` is above 1; `NoValue` when the result is not in (0, 1].

## isentropic_efficiency_from_polytropic

`eta_s` is the isentropic temperature rise over the actual one: `eta_s = (PR^((k-1)/k) - 1) / (PR^((k-1)/(k eta_p)) - 1)`, with `PR` above 1. The code uses `exp_m1` for both terms.

## polytropic_efficiency_from_isentropic

The inverse of the relation above for `eta_p`. Steps in the code: bisection on `eta_p` in (0, 1], at most 200 steps, comparing the isentropic efficiency with the input; it stops when the midpoint equals an end. In the gap list: the method is a numeric solution that no source describes.

## compression_power

`P = w n_dot`, work per mole times molar flow (W). Definition.

## compression_power_mass

`P = w m_dot / M`, with the molar mass `M` and the mass flow. Definition.

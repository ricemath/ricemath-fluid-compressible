# Methods: pipeline

The eight named formulas of gas-pipeline flow. Each is empirical, made for natural gas in the turbulent range, and the constants are rounded unit conversions of formulas in US units (see the module doc). The register has no source that was read for the formulas: the request text names the documentation page of the Python library `fluids` (no code of it was read), and that page cites Coelho and Pinho 2007 (publication data checked in Crossref on 2026-12-25; the paper was not read). The formulas are not derived here.

Units (SI): `Q` in m^3/s at the standard state, `D` and `L` in m, `p1`, `p2`, `p_std` in Pa, `t_avg` and `t_std` in K, `viscosity` in Pa s, `sg` and `z_avg` and `efficiency` have no unit. `dP2 = (p1 - p2)(p1 + p2)`. Every input that is used must be above 0 (`check_positive`); `p2 >= p1` is `InvalidInput`.

Common form in the code (`core`): `Q = C E (Ts/Ps)^a (dP2/(L T [Z]))^n / SG^s / mu^m * G(D)`, with the constants `C`, `a`, `n`, `s`, `m` and the `D` factor of the table in the module doc: `G(D) = D^d` for Weymouth, Panhandle A and B, Fritzsche, Muller and IGT; `D^2.5/sqrt(1 + 0.09144/D + (150/127) D)` for Spitzglass; `D^2.5 + 0.20915 D^3` for Oliphant. `Z` is in the denominator for every formula but Oliphant; `mu` is used by Muller (exponent 0.15) and IGT (exponent 1/9). Powers are `exp(y ln x)`.

## PipelineInput::new

Builds the input record from `sg`, `t_avg`, `length`, `diameter`, `p1`, `p2` with the defaults chosen by this crate: `z_avg = 1`, `efficiency = 1`, `viscosity = 1e-5` Pa s, `t_std = 288.7` K, `p_std = 101325` Pa. It checks nothing; the formulas check. These defaults are definitions of the crate, not values taken from a source.

## PipelineStdDev::exact

Builds a record of eleven standard deviations that are all 0 (every input exact), in the order `sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std`.

## pipeline_flow

Calculates `Q` for one formula: `check` (all used inputs above 0, `p2 < p1`), then `core` with `dP2` from the inputs. The result passes `value`. In the gap list: no source was read for the formulas.

## pipeline_flow_all

Calculates `Q` for the eight formulas in the order of `PIPELINE_FORMULAS`. It checks once (with the Muller rule, which also needs the viscosity), calls `pipeline_flow` for each and writes the array only when all eight succeed. Each element is the value of `pipeline_flow`.

## pipeline_inlet_pressure

Calculates `p1` for a given `Q`. Derivation: for fixed other inputs `Q = K dP2^n`, so `dP2 = (Q/K)^(1/n)` with `K` the value of `core` at `dP2 = 1`; and `p1 = sqrt(p2^2 + dP2)`. Steps in the code: check without `p1`, `q > 0`, `dP2`, then the square root. Starting equation: the formula of `pipeline_flow`, whose source was not read (the algebra here is exact).

## pipeline_outlet_pressure

Calculates `p2` for a given `Q`: `dP2` as above and `p2 = sqrt(p1^2 - dP2)`. If `p1^2 - dP2 <= 0` the flow is above the flow at zero outlet pressure and the result is `NoValue`.

## pipeline_length

Calculates `L` for a given `Q`. `Q` is proportional to `L^(-n)`, so `L = (K1/Q)^(1/n)` with `K1` the value of `core` at `L = 1`. Steps in the code: check without `L`, `q > 0`, then the power.

## pipeline_diameter

Calculates `D` for a given `Q`. For the six formulas with a pure power `D^d`: `D = (Q/K)^(1/d)` with `K` the value at `D = 1`. For Spitzglass and Oliphant there is no closed form: the code bisects `ln D` between `ln 1e-4` and `ln 1e3` (at most 200 steps) on `core(D) - Q`, which rises with `D`; if the sign is wrong at an end the result is `NoValue` ("no diameter between 1e-4 m and 1e3 m gives this flow").

## pipeline_flow_budget

Calculates the share of the output variance that each of the eleven inputs gives. Derivation: first-order propagation `var = sum (g_i u_i)^2` for independent inputs (`g_i` the partial derivative of `Q`, `u_i` the standard deviation); the share of input `i` is `(g_i u_i)^2/sum_j (g_j u_j)^2`. The gradient is that of `pipeline_flow_propagate` below. When the total is 0 (all inputs exact) every share is 0. The sums are in `f64`.

## Gradient used by the propagate functions

The partial derivatives of `Q` in the code: `-s Q/sg`, `-n Q/t_avg`, `-n Q/L`, `Q e_D(D)/D`, `2 n Q p1/dP2`, `-2 n Q p2/dP2`, `-n Q/z` (0 when the formula has no `Z`), `Q/E`, `-m Q/mu`, `a Q/Ts`, `-a Q/Ps`. `e_D` is the exponent `d` for a pure power, `5/2 - (1/2) (dh/h)` for Spitzglass with `h = 1 + 0.09144/D + (150/127) D` and `dh = (150/127) D - 0.09144/D`, and `(2.5 D^2.5 + 3 (0.20915) D^3)/(D^2.5 + 0.20915 D^3)` for Oliphant (the logarithmic derivative of the `D` factor). The variance is computed by `finish` of `docs/methods/uncertain.md`.

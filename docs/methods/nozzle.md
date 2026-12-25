# Methods: nozzle

Start equations: perfect gas `p = rho R T`, `a^2 = k R T`, the isentropic relations of `docs/methods/isentropic.md` (`T0/T = Y`, `p0/p = Y^(k/(k-1))`, `Y = 1 + (k-1) M^2/2`), and mass flow `m = rho V A`. `k` is the ratio of specific heats and must be above 1; `r` is the gas constant in J/(kg K). Areas, pressures, temperatures and `r` are above 0 (`InvalidInput`).

## mass_flow_parameter

Calculates `F(M) = m sqrt(R T0)/(A p0)`. Derivation: `rho V A = (p/(R T)) M sqrt(k R T) A` with `p = p0 Y^(-k/(k-1))` and `T = T0/Y` gives `m = A p0 sqrt(k) M Y^(-1/2 + 1 - k/(k-1)) / sqrt(R T0)`, and the exponent is `-(k+1)/(2(k-1))`. So `F = sqrt(k) M Y^(-(k+1)/(2(k-1)))`. Steps in the code: `q = (k-1)/2 M^2`, `exp(e ln_1p(q))` with `e = -(k+1)/(2(k-1))`, times `sqrt(k) M`.

## choked_flow_parameter

`F(1) = sqrt(k) ((k+1)/2)^(-(k+1)/(2(k-1)))`, the value of the function above at Mach 1. The code calls the same helper with `M = 1`.

## mass_flow

`m = A p0 F(M)/sqrt(R T0)` in kg/s, the definition of `F` solved for `m`.

## choked_mass_flow

`m = A* p0 F(1)/sqrt(R T0)`: `mass_flow` at Mach 1 for the throat area.

## throat_area_for_mass_flow

`A* = m sqrt(R T0)/(p0 F(1))`, `choked_mass_flow` solved for the area.

## critical_pressure_ratio

The sonic state has `Y = (k+1)/2`, so `p*/p0 = (2/(k+1))^(k/(k-1))`. For `k = 1.4` the value is 0.5283.

## characteristic_velocity

`c* = p0 A*/m` with the choked mass flow: `c* = sqrt(R T0)/F(1)` in m/s. The code returns `sqrt(r t0) / F(1)`.

## thrust

`F = C_F p0 A*` in N. Definition of the thrust coefficient `C_F`.

## specific_impulse

`Isp = C_F c*/g0` in s, with `g0 = 9.80665 m/s^2` (exact by definition). Definition.

## discharge_mass_flow

Calculates the mass flow for a back pressure, with the choking limit `critical_pressure_ratio`. The steps are in `src/nozzle.rs`; they are not written here yet.

## nozzle_pressure_ratios

Calculates the three back-pressure limits of a nozzle from the area ratio, with the inverse area relation and the normal-shock relations. The steps are not written here yet.

## nozzle_regime

Classifies a back pressure with the limits of `nozzle_pressure_ratios`. The steps are not written here yet.

## nozzle_shock_location

Finds the shock position in the divergent part. The steps are not written here yet.

## thrust_coefficient

Calculates `C_F` for the supersonic exit state. The steps are not written here yet.

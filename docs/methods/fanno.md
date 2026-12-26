# Methods: fanno

Fanno flow: steady, adiabatic flow of a perfect gas in a duct of constant area with wall friction. Start equations: mass `rho V = constant`, energy `T0 = constant` (`T0/T = Y`), the gas law, `V = M sqrt(k R T)`, and the isentropic relation `p0 = p Y^(k/(k-1))` for the local stagnation pressure. `Y = 1 + (k-1) M^2/2`, `c = (k+1)/2`. The star state is the state at `M = 1`, where `T0/T* = c`. `mach` is finite and at least 0 (`T/T*`, `V/V*`) or above 0 (the others).

## fanno_temperature_ratio

`T/T* = (T0/T*)/(T0/T) = c/Y`.

## fanno_pressure_ratio

From `rho V` constant, `p = rho R T` and `V proportional to M sqrt(T)`: `p proportional to sqrt(T)/M`. So `p/p* = sqrt(c/Y)/M`.

## fanno_density_ratio

`rho proportional to 1/(M sqrt(T))`, so `rho/rho* = sqrt(Y/c)/M`.

## fanno_velocity_ratio

`V/V* = M sqrt(T/T*) = M sqrt(c/Y)`.

## fanno_total_pressure_ratio

`p0/p0* = (p/p*)(Y/c)^(k/(k-1)) = (1/M)(Y/c)^((k+1)/(2(k-1)))`, which is also `A/A*` of `docs/methods/isentropic.md`. Steps in the code: the stable forms of the module doc (logarithms and `exp`).

## fanno_friction_parameter

Calculates `4 f L*/D`, the friction length that takes the flow from `M` to Mach 1. The equation is `4f L*/D = (1 - M^2)/(k M^2) + (k+1)/(2k) ln((k+1) M^2 / (2 Y))`. The code evaluates this form. It comes from the integral of the Fanno differential equation of the textbooks, which this repository does not derive here. In the gap list: no source was read for the method.

# ricemath-fluid-compressible for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#vb)

## What the library does

The library does the arithmetic of gas flow at high speed: isentropic flow, normal and oblique shocks, Prandtl-Meyer expansions, and duct flow with friction (Fanno) or heating (Rayleigh). It assumes a perfect gas. This R package calls the C library of the same project.

## Install

You need R, a C compiler and Rust. Get the source, build the C library, then install the package. Run these commands in the folder of the source:

```sh
git clone https://github.com/ricemath/ricemath-fluid-compressible
cd ricemath-fluid-compressible
cargo build --release -p ricemath-fluid-compressible-capi
R CMD INSTALL --preclean --clean r
```

The package is not on CRAN.

## Example

Air (gamma 1.4) flows at Mach 2 and meets a normal shock.

<!-- example -->
```r
library(ricemathfluidcompressible)
isentropic_pressure_ratio(1.4, 2)
normal_shock_mach(1.4, 2)
isentropic_mach_from_area_ratio(1.4, 2, "supersonic")
```

The output is:

<!-- output -->
```
[1] 7.824449
[1] 0.5773503
[1] 2.197198
```

## How to read an error

A function that has no answer raises an R error. R does not stop your session, and you can catch the error:

```r
answer <- tryCatch(
  isentropic_pressure_ratio(0.5, 2),
  ricemath_error = function(e) e
)
answer$kind_name  # what went wrong
answer$argument   # which input, here "gamma"
```

The error has these parts:

- `kind`: 1 an input is out of range, 2 no answer exists, 3 the solver did not finish, 4 an output pointer is missing, 5 the library failed inside, 6 an unknown error.
- `kind_name`: the name of the kind.
- `argument`: the name of the input that is wrong. It is `NA` when no single input is to blame.
- `reason`: more words about the problem. It can be empty.

Each input is one value, not a vector. To compute many values, use `vapply`:

```r
vapply(c(1.5, 2, 3), function(m) isentropic_pressure_ratio(1.4, m), numeric(1))
```

## Single precision

Each function below also has a form that ends in `_f32`, for example `isentropic_pressure_ratio_f32`. It computes in single precision and takes the same inputs.

## Functions

### isentropic_temperature_ratio

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

`isentropic_temperature_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T0/T, the stagnation temperature over the local temperature (no unit).

### isentropic_pressure_ratio

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

`isentropic_pressure_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p0/p, the stagnation pressure over the local pressure (no unit).

### isentropic_density_ratio

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

`isentropic_density_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio rho0/rho, the stagnation density over the local density (no unit).

### isentropic_area_ratio

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

`isentropic_area_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio A/A*, the flow area over the throat area (no unit).

### isentropic_mach_from_temperature_ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

`isentropic_mach_from_temperature_ratio(gamma, ratio)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T0/T, the stagnation temperature over the local temperature. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

### isentropic_mach_from_pressure_ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

`isentropic_mach_from_pressure_ratio(gamma, ratio)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p, the stagnation pressure over the local pressure. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

### isentropic_mach_from_density_ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

`isentropic_mach_from_density_ratio(gamma, ratio)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): rho0/rho, the stagnation density over the local density. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

### isentropic_mach_from_area_ratio

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

`isentropic_mach_from_area_ratio(gamma, ratio, regime)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): A/A*, the flow area over the throat area. It is finite and at least 1.
- `regime` (`"subsonic"` or `"supersonic"`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

### normal_shock_mach

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

`normal_shock_mach(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio the Mach number after the shock (no unit).

### normal_shock_pressure_ratio

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

`normal_shock_pressure_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p2/p1, the pressure after the shock over the pressure before it (no unit).

### normal_shock_density_ratio

**In plain words:** Tells you how much denser the gas gets across a straight shock.

`normal_shock_density_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio rho2/rho1, the density after the shock over the density before it (no unit).

### normal_shock_temperature_ratio

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

`normal_shock_temperature_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio T2/T1, the temperature after the shock over the temperature before it (no unit).

### normal_shock_total_pressure_ratio

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

`normal_shock_total_pressure_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit).

### normal_shock_pitot_ratio

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

`normal_shock_pitot_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit).

### oblique_shock_deflection

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

`oblique_shock_deflection(gamma, mach, beta)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** The flow turning angle (radian).

### oblique_shock_downstream_mach

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

`oblique_shock_downstream_mach(gamma, mach, beta)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** The Mach number after the shock (no unit).

### oblique_shock_max_deflection

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

`oblique_shock_max_deflection(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The largest turning angle (radian).

### oblique_shock_max_deflection_wave_angle

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

`oblique_shock_max_deflection_wave_angle(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The shock angle (radian) at the largest turn.

### oblique_shock_sonic_wave_angle

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

`oblique_shock_sonic_wave_angle(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The shock angle (radian) at which the Mach number after the shock is 1.

### oblique_shock_sonic_deflection

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

`oblique_shock_sonic_deflection(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The turning angle (radian) at which the Mach number after the shock is 1.

### prandtl_meyer_angle

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

`prandtl_meyer_angle(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The Prandtl-Meyer angle (radian). It is 0 at Mach 1.

### prandtl_meyer_max_angle

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

`prandtl_meyer_max_angle(gamma)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.

**Result:** The limit angle (radian).

### prandtl_meyer_mach

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

`prandtl_meyer_mach(gamma, nu)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `nu` (radian): the Prandtl-Meyer angle. It is finite, at least 0 and below the limit angle.

**Result:** The Mach number (no unit), at least 1.

### expansion_fan_mach

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

`expansion_fan_mach(gamma, mach, turn)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the Mach number before the corner. It is finite and at least 1.
- `turn` (radian): the angle of the corner. It is finite and at least 0.

**Result:** The Mach number after the corner (no unit).

### mach_angle

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

`mach_angle(mach)`

**Inputs:**
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The Mach angle (radian). It is pi / 2 at Mach 1.

### fanno_temperature_ratio

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

`fanno_temperature_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

### fanno_pressure_ratio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

`fanno_pressure_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

### fanno_density_ratio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

`fanno_density_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit).

### fanno_velocity_ratio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

`fanno_velocity_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit).

### fanno_total_pressure_ratio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

`fanno_total_pressure_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

### fanno_friction_parameter

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

`fanno_friction_parameter(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit).

### rayleigh_pressure_ratio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

`rayleigh_pressure_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

### rayleigh_temperature_ratio

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

`rayleigh_temperature_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

### rayleigh_density_ratio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

`rayleigh_density_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit).

### rayleigh_velocity_ratio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

`rayleigh_velocity_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit).

### rayleigh_total_temperature_ratio

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

`rayleigh_total_temperature_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit).

### rayleigh_total_pressure_ratio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

`rayleigh_total_pressure_ratio(gamma, mach)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

### normal_shock_mach_from_pressure_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

`normal_shock_mach_from_pressure_ratio(gamma, ratio)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p2/p1, the pressure after the shock over that before it. It is finite and at least 1.

**Result:** The Mach number before the shock (no unit), at least 1.

### normal_shock_mach_from_density_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

`normal_shock_mach_from_density_ratio(gamma, ratio)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): rho2/rho1, the density after the shock over that before it. It is finite, at least 1 and below (gamma + 1) / (gamma - 1).

**Result:** The Mach number before the shock (no unit), at least 1.

### normal_shock_mach_from_temperature_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

`normal_shock_mach_from_temperature_ratio(gamma, ratio)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T2/T1, the temperature after the shock over that before it (absolute temperatures). It is finite and at least 1.

**Result:** The Mach number before the shock (no unit), at least 1.

### normal_shock_mach_from_total_pressure_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

`normal_shock_mach_from_total_pressure_ratio(gamma, ratio)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p02/p01, the stagnation pressure after the shock over that before it. It is finite, above 0 and at most 1.

**Result:** The Mach number before the shock (no unit), at least 1.

### normal_shock_mach_from_downstream_mach

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

`normal_shock_mach_from_downstream_mach(gamma, mach2)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach2` (no unit): the Mach number after the shock. It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1.

**Result:** The Mach number before the shock (no unit), at least 1.

### fanno_mach_from_temperature_ratio

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

`fanno_mach_from_temperature_ratio(gamma, ratio)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T/T*, the temperature over that at Mach 1. It is finite, above 0 and below (gamma + 1) / 2.

**Result:** The Mach number (no unit).

### fanno_mach_from_pressure_ratio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

`fanno_mach_from_pressure_ratio(gamma, ratio)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite and above 0.

**Result:** The Mach number (no unit).

### rayleigh_mach_from_pressure_ratio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

`rayleigh_mach_from_pressure_ratio(gamma, ratio)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite, above 0 and below gamma + 1.

**Result:** The Mach number (no unit).

### fanno_mach_from_friction_parameter

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

`fanno_mach_from_friction_parameter(gamma, value, regime)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `value` (no unit): the friction parameter. It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma.
- `regime` (`"subsonic"` or `"supersonic"`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

### fanno_mach_from_total_pressure_ratio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

`fanno_mach_from_total_pressure_ratio(gamma, ratio, regime)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 1.
- `regime` (`"subsonic"` or `"supersonic"`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

### rayleigh_mach_from_total_temperature_ratio

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

`rayleigh_mach_from_total_temperature_ratio(gamma, ratio, regime)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T0/T0*, the stagnation temperature over that at Mach 1. It is finite and at least 0. The branch gives the upper limit.
- `regime` (`"subsonic"` or `"supersonic"`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

### rayleigh_mach_from_total_pressure_ratio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

`rayleigh_mach_from_total_pressure_ratio(gamma, ratio, regime)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 0. The branch gives the range.
- `regime` (`"subsonic"` or `"supersonic"`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

### oblique_shock_wave_angle

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

`oblique_shock_wave_angle(gamma, mach, theta, branch)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `theta` (radian): the angle by which the flow turns. It is finite and at least 0.
- `branch` (`"weak"` or `"strong"`): which of the two possible shocks you want. The weak shock is the usual one.

**Result:** The shock angle (radian) of the branch that you chose.

### conical_shock_flow_taylor_maccoll

**In plain words:** Tells you the cone shape and surface flow that fit a known shock angle around a sharp cone pointed into the flow.

`conical_shock_flow_taylor_maccoll(gamma, mach, beta)`

**Inputs:**
- `gamma` : the ratio of specific heats, finite and above 1
- `mach` : the Mach number
- `beta` : the wave angle in radians

**Result:** A named vector of numbers: cone_angle, surface_mach, surface_pressure_ratio.

### conical_shock_max_cone_angle_taylor_maccoll

**In plain words:** Tells you the widest sharp cone whose shock can remain attached at the given speed.

`conical_shock_max_cone_angle_taylor_maccoll(gamma, mach)`

**Inputs:**
- `gamma` : the ratio of specific heats, finite and above 1
- `mach` : the Mach number

**Result:** A number.

### conical_shock_wave_angle_taylor_maccoll

**In plain words:** Tells you the shock angle around a sharp cone when you know the cone half angle.

`conical_shock_wave_angle_taylor_maccoll(gamma, mach, theta, branch)`

**Inputs:**
- `gamma` : the ratio of specific heats, finite and above 1
- `mach` : the Mach number
- `theta` : the cone angle in radians
- `branch` : the shock branch: "weak" or "strong"

**Result:** A number.

### shock_polar_velocity

**In plain words:** Tells you the two parts of the speed behind a slanted shock so you can draw how the flow changes direction.

`shock_polar_velocity(gamma, mach, beta)`

**Inputs:**
- `gamma` : the ratio of specific heats, finite and above 1
- `mach` : the Mach number
- `beta` : the wave angle in radians

**Result:** A named vector of numbers: u, v.

### shock_polar_pressure

**In plain words:** Tells you the turn and pressure rise behind a slanted shock so you can draw the possible downstream states.

`shock_polar_pressure(gamma, mach, beta)`

**Inputs:**
- `gamma` : the ratio of specific heats, finite and above 1
- `mach` : the Mach number
- `beta` : the wave angle in radians

**Result:** A named vector of numbers: deflection, pressure_ratio.

### oblique_shock_regular_reflection

**In plain words:** Tells you the flow state after a slanted shock hits a flat wall and a second shock turns the flow back along the wall.

`oblique_shock_regular_reflection(gamma, mach, beta, branch)`

**Inputs:**
- `gamma` : the ratio of specific heats, finite and above 1
- `mach` : the Mach number
- `beta` : the wave angle in radians
- `branch` : the shock branch: "weak" or "strong"

**Result:** A named vector of numbers: deflection, intermediate_mach, reflected_wave_angle, wall_angle, downstream_mach, pressure_ratio.

### end_wall_reflected_shock_pressure_ratio

**In plain words:** Tells you how much a moving shock raises the pressure again when it reflects from the closed end of a tube.

`end_wall_reflected_shock_pressure_ratio(gamma, mach)`

**Inputs:**
- `gamma` : the ratio of specific heats, finite and above 1
- `mach` : the Mach number

**Result:** A number.

### vibrational_gamma

**In plain words:** Tells you how molecular vibration changes the way a hot gas stores heat.

`vibrational_gamma(gamma, theta_v, temperature)`

**Inputs:**
- `gamma` : the ratio of specific heats, finite and above 1
- `theta_v` : the vibrational temperature in kelvin
- `temperature` : the static temperature in kelvin

**Result:** A number.

### vibrational_isentropic_mach

**In plain words:** Tells you the speed of a hot gas from its temperature drop while allowing the molecules to store energy in vibration.

`vibrational_isentropic_mach(gamma, theta_v, total_temperature, temperature)`

**Inputs:**
- `gamma` : the ratio of specific heats, finite and above 1
- `theta_v` : the vibrational temperature in kelvin
- `total_temperature` : the total temperature in kelvin
- `temperature` : the static temperature in kelvin

**Result:** A number.

### vibrational_isentropic_pressure_ratio

**In plain words:** Tells you how pressure changes between a hot gas at rest and the moving gas while allowing molecular vibration.

`vibrational_isentropic_pressure_ratio(gamma, theta_v, total_temperature, temperature)`

**Inputs:**
- `gamma` : the ratio of specific heats, finite and above 1
- `theta_v` : the vibrational temperature in kelvin
- `total_temperature` : the total temperature in kelvin
- `temperature` : the static temperature in kelvin

**Result:** A number.

### vibrational_normal_shock

**In plain words:** Tells you the pressure, density and temperature rise across a normal shock when hot molecules can vibrate.

`vibrational_normal_shock(gamma, theta_v, mach, temperature)`

**Inputs:**
- `gamma` : the ratio of specific heats, finite and above 1
- `theta_v` : the vibrational temperature in kelvin
- `mach` : the Mach number
- `temperature` : the static temperature in kelvin

**Result:** A named vector of numbers: pressure_ratio, density_ratio, temperature_ratio.

### isothermal_choke_pressure_ratio

**In plain words:** Tells you how far the pressure can fall along a long pipe at constant temperature before the flow reaches its maximum.

`isothermal_choke_pressure_ratio(loss)`

**Inputs:**
- `loss` : the friction loss f L / D (no unit), finite and above 0

**Result:** A number.

### isothermal_mass_flux

**In plain words:** Tells you how much gas per area flows through a long pipe at constant temperature when you know the pressure at both ends.

`isothermal_mass_flux(p1, p2, temperature, gas_constant, friction_factor, length, diameter)`

**Inputs:**
- `p1` : the inlet pressure in pascal
- `p2` : the outlet pressure in pascal
- `temperature` : the static temperature in kelvin
- `gas_constant` : the gas constant in J/(kg K)
- `friction_factor` : the Darcy friction factor (no unit)
- `length` : the pipe length in metres
- `diameter` : the pipe inner diameter in metres

**Result:** A named vector of numbers: mass_flux, outlet_pressure, choked.

### isothermal_outlet_pressure

**In plain words:** Tells you the pressure at the end of a long pipe at constant temperature when you know the inlet pressure and the mass flux.

`isothermal_outlet_pressure(p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter)`

**Inputs:**
- `p1` : the inlet pressure in pascal
- `mass_flux` : the mass flux in kg/(m^2 s)
- `temperature` : the static temperature in kelvin
- `gas_constant` : the gas constant in J/(kg K)
- `friction_factor` : the Darcy friction factor (no unit)
- `length` : the pipe length in metres
- `diameter` : the pipe inner diameter in metres

**Result:** A number.

### isothermal_inlet_pressure

**In plain words:** Tells you the pressure at the start of a long pipe at constant temperature when you know the outlet pressure and the mass flux.

`isothermal_inlet_pressure(p2, mass_flux, temperature, gas_constant, friction_factor, length, diameter)`

**Inputs:**
- `p2` : the outlet pressure in pascal
- `mass_flux` : the mass flux in kg/(m^2 s)
- `temperature` : the static temperature in kelvin
- `gas_constant` : the gas constant in J/(kg K)
- `friction_factor` : the Darcy friction factor (no unit)
- `length` : the pipe length in metres
- `diameter` : the pipe inner diameter in metres

**Result:** A number.

### adiabatic_mass_flux

**In plain words:** Tells you how much gas per area flows through a long insulated pipe when you know the pressure at both ends and the gas state at the start. It also gives the Mach numbers at both ends. Only the subsonic branch is solved.

`adiabatic_mass_flux(gamma, p1, t1, p2, gas_constant, loss)`

**Inputs:**
- `gamma` : the ratio of specific heats, finite and above 1
- `p1` : the inlet pressure in pascal
- `t1` : the inlet temperature in kelvin
- `p2` : the outlet pressure in pascal
- `gas_constant` : the gas constant in J/(kg K)
- `loss` : the friction loss f L / D (no unit), finite and above 0

**Result:** A named vector of numbers: mass_flux, mach_1, mach_2, temperature_2, outlet_pressure, choked.

### volumetric_flow_at_reference

**In plain words:** Turns a mass flow of gas into the volume flow at a pressure and temperature that you choose.

`volumetric_flow_at_reference(mass_flow, gas_constant, reference_pressure, reference_temperature)`

**Inputs:**
- `mass_flow` : the mass flow in kg/s
- `gas_constant` : the gas constant in J/(kg K)
- `reference_pressure` : the reference pressure in pascal
- `reference_temperature` : the reference temperature in kelvin

**Result:** A number.

### nozzle_mass_flow_parameter

**In plain words:** Gives the flow per unit area, scaled by the stagnation state, at one Mach number in a nozzle.

`nozzle_mass_flow_parameter(mach, k)`

**Inputs:**
- `mach` : The Mach number. (no unit)
- `k` : The ratio of specific heats. (no unit)

**Result:** One number: the mass flow parameter (no unit).

### nozzle_choked_flow_parameter

**In plain words:** Gives the largest value of the mass flow parameter, which is the value at Mach 1.

`nozzle_choked_flow_parameter(k)`

**Inputs:**
- `k` : The ratio of specific heats. (no unit)

**Result:** One number: the choked flow parameter (no unit).

### nozzle_mass_flow

**In plain words:** Tells you the mass flow of gas through a nozzle section of known area and Mach number.

`nozzle_mass_flow(area, mach, p0, t0, k, r)`

**Inputs:**
- `area` : The flow area. (square metre)
- `mach` : The Mach number at that area. (no unit)
- `p0` : The stagnation pressure. (pascal)
- `t0` : The stagnation temperature. (kelvin)
- `k` : The ratio of specific heats. (no unit)
- `r` : The gas constant of the gas. (J/(kg K))

**Result:** One number: the mass flow in kg/s.

### nozzle_choked_mass_flow

**In plain words:** Tells you the largest mass flow that a nozzle throat can pass, when the flow is choked.

`nozzle_choked_mass_flow(throat_area, p0, t0, k, r)`

**Inputs:**
- `throat_area` : The throat area. (square metre)
- `p0` : The stagnation pressure. (pascal)
- `t0` : The stagnation temperature. (kelvin)
- `k` : The ratio of specific heats. (no unit)
- `r` : The gas constant of the gas. (J/(kg K))

**Result:** One number: the choked mass flow in kg/s.

### nozzle_throat_area_for_mass_flow

**In plain words:** Tells you the throat area that passes a given mass flow when the flow is choked.

`nozzle_throat_area_for_mass_flow(mdot, p0, t0, k, r)`

**Inputs:**
- `mdot` : The mass flow. (kg/s)
- `p0` : The stagnation pressure. (pascal)
- `t0` : The stagnation temperature. (kelvin)
- `k` : The ratio of specific heats. (no unit)
- `r` : The gas constant of the gas. (J/(kg K))

**Result:** One number: the throat area in square metres.

### nozzle_critical_pressure_ratio

**In plain words:** Gives the pressure ratio p / p0 at which the flow in a nozzle reaches Mach 1.

`nozzle_critical_pressure_ratio(k)`

**Inputs:**
- `k` : The ratio of specific heats. (no unit)

**Result:** One number: the critical pressure ratio (no unit).

### nozzle_thrust_coefficient

**In plain words:** Gives the thrust coefficient of a nozzle from its area ratio and the ambient pressure ratio.

`nozzle_thrust_coefficient(area_ratio, ambient_pressure_ratio, k)`

**Inputs:**
- `area_ratio` : The exit area over the throat area. (no unit)
- `ambient_pressure_ratio` : The ambient pressure over the chamber pressure. (no unit)
- `k` : The ratio of specific heats. (no unit)

**Result:** One number: the thrust coefficient (no unit).

### nozzle_thrust

**In plain words:** Gives the thrust from the throat area, the chamber pressure and the thrust coefficient.

`nozzle_thrust(throat_area, p0, coefficient)`

**Inputs:**
- `throat_area` : The throat area. (square metre)
- `p0` : The chamber pressure. (pascal)
- `coefficient` : The thrust coefficient. (no unit)

**Result:** One number: the thrust in newtons.

### nozzle_characteristic_velocity

**In plain words:** Gives the characteristic velocity c* of a chamber from its temperature and gas.

`nozzle_characteristic_velocity(t0, k, r)`

**Inputs:**
- `t0` : The chamber temperature. (kelvin)
- `k` : The ratio of specific heats. (no unit)
- `r` : The gas constant of the gas. (J/(kg K))

**Result:** One number: c* in m/s.

### nozzle_specific_impulse

**In plain words:** Gives the specific impulse from the thrust coefficient and the characteristic velocity.

`nozzle_specific_impulse(thrust_coefficient, characteristic_velocity)`

**Inputs:**
- `thrust_coefficient` : The thrust coefficient. (no unit)
- `characteristic_velocity` : The characteristic velocity c*. (m/s)

**Result:** One number: the specific impulse in seconds.

### nozzle_discharge_mass_flow

**In plain words:** Tells you the mass flow of a nozzle for a given back pressure, with a discharge coefficient, and says if it is choked.

`nozzle_discharge_mass_flow(area, p0, t0, back_pressure, k, r, discharge_coefficient)`

**Inputs:**
- `area` : The throat area. (square metre)
- `p0` : The stagnation pressure. (pascal)
- `t0` : The stagnation temperature. (kelvin)
- `back_pressure` : The pressure after the nozzle. (pascal)
- `k` : The ratio of specific heats. (no unit)
- `r` : The gas constant of the gas. (J/(kg K))
- `discharge_coefficient` : The discharge coefficient. (no unit)

**Result:** A list of 2 numbers: the mass flow in kg/s and the choked flag (1 or 0).

### nozzle_pressure_ratios

**In plain words:** Gives three characteristic pressure ratios of a converging-diverging nozzle of a given area ratio.

`nozzle_pressure_ratios(area_ratio, k)`

**Inputs:**
- `area_ratio` : The exit area over the throat area. (no unit)
- `k` : The ratio of specific heats. (no unit)

**Result:** A list of 3 numbers: the pressure ratios r1, r2 and r3 (no unit), as the C header defines them.

### nozzle_shock_location

**In plain words:** Finds the normal shock inside the diverging part of a nozzle for a given back pressure.

`nozzle_shock_location(area_ratio, back_pressure_ratio, k)`

**Inputs:**
- `area_ratio` : The exit area over the throat area. (no unit)
- `back_pressure_ratio` : The back pressure over the stagnation pressure. (no unit)
- `k` : The ratio of specific heats. (no unit)

**Result:** A list of 4 numbers: the Mach number before the shock, the area ratio at the shock, the exit Mach number and the total pressure ratio across the shock. It is an error when the back pressure puts no shock in the nozzle.

### isothermal_work_compression

**In plain words:** Gives the work to compress a gas at constant temperature, for one mole.

`isothermal_work_compression(p1, p2, t, z)`

**Inputs:**
- `p1` : The inlet pressure. (pascal)
- `p2` : The outlet pressure. (pascal)
- `t` : The gas temperature. (kelvin)
- `z` : The compressibility factor. (no unit)

**Result:** One number: the work in J/mol.

### isentropic_work_compression

**In plain words:** Gives the work to compress a gas with an isentropic efficiency, for one mole.

`isentropic_work_compression(t1, k, p1, p2, z, eta)`

**Inputs:**
- `t1` : The inlet temperature. (kelvin)
- `k` : The ratio of specific heats. (no unit)
- `p1` : The inlet pressure. (pascal)
- `p2` : The outlet pressure. (pascal)
- `z` : The compressibility factor. (no unit)
- `eta` : The isentropic efficiency, above 0 and not above 1. (no unit)

**Result:** One number: the work in J/mol.

### isentropic_t_rise_compression

**In plain words:** Gives the rise of the gas temperature in a compressor with an isentropic efficiency.

`isentropic_t_rise_compression(t1, p1, p2, k, eta)`

**Inputs:**
- `t1` : The inlet temperature. (kelvin)
- `p1` : The inlet pressure. (pascal)
- `p2` : The outlet pressure. (pascal)
- `k` : The ratio of specific heats. (no unit)
- `eta` : The isentropic efficiency, above 0 and not above 1. (no unit)

**Result:** One number: the temperature rise in kelvin.

### polytropic_exponent

**In plain words:** Gives the polytropic exponent n of a compression from the polytropic efficiency.

`polytropic_exponent(k, eta_p)`

**Inputs:**
- `k` : The ratio of specific heats. (no unit)
- `eta_p` : The polytropic efficiency. (no unit)

**Result:** One number: the exponent n (no unit).

### polytropic_efficiency_from_exponent

**In plain words:** Gives the polytropic efficiency from the polytropic exponent.

`polytropic_efficiency_from_exponent(k, n)`

**Inputs:**
- `k` : The ratio of specific heats. (no unit)
- `n` : The polytropic exponent. (no unit)

**Result:** One number: the polytropic efficiency (no unit).

### isentropic_efficiency_from_polytropic

**In plain words:** Converts a polytropic efficiency to an isentropic efficiency for a given pressure ratio.

`isentropic_efficiency_from_polytropic(pressure_ratio, k, eta_p)`

**Inputs:**
- `pressure_ratio` : The outlet pressure over the inlet pressure. (no unit)
- `k` : The ratio of specific heats. (no unit)
- `eta_p` : The polytropic efficiency. (no unit)

**Result:** One number: the isentropic efficiency (no unit).

### polytropic_efficiency_from_isentropic

**In plain words:** Converts an isentropic efficiency to a polytropic efficiency for a given pressure ratio.

`polytropic_efficiency_from_isentropic(pressure_ratio, k, eta_s)`

**Inputs:**
- `pressure_ratio` : The outlet pressure over the inlet pressure. (no unit)
- `k` : The ratio of specific heats. (no unit)
- `eta_s` : The isentropic efficiency. (no unit)

**Result:** One number: the polytropic efficiency (no unit).

### compression_power

**In plain words:** Gives the power of a compressor from the work for one mole and the molar flow.

`compression_power(work_per_mol, molar_flow)`

**Inputs:**
- `work_per_mol` : The work for one mole. (J/mol)
- `molar_flow` : The molar flow. (mol/s)

**Result:** One number: the power in watts.

### compression_power_mass

**In plain words:** Gives the power of a compressor from the work for one mole, the molar mass and the mass flow.

`compression_power_mass(work_per_mol, molar_mass, mass_flow)`

**Inputs:**
- `work_per_mol` : The work for one mole. (J/mol)
- `molar_mass` : The molar mass of the gas. (kg/mol)
- `mass_flow` : The mass flow. (kg/s)

**Result:** One number: the power in watts.

### nozzle_regime

**In plain words:** Tells in which flow state a converging-diverging nozzle works.

`nozzle_regime(area_ratio, back_pressure_ratio, k)`

**Inputs:**
- `area_ratio` : The exit area over the throat area. (no unit)
- `back_pressure_ratio` : The back pressure over the stagnation pressure. (no unit)
- `k` : The ratio of specific heats. (no unit)

**Result:** One integer code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded.

### pipeline_flow

**In plain words:** Gives the gas flow of a pipeline from the pressures at its two ends, for one pipeline formula.

`pipeline_flow(formula, input)`

**Inputs:**
- `formula` : The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT. (no unit)
- `input` : The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. (record)

**Result:** One number: the volume flow at the standard state in m^3/s.

### pipeline_flow_all

**In plain words:** Gives the gas flow of a pipeline for all eight pipeline formulas.

`pipeline_flow_all(input)`

**Inputs:**
- `input` : The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. (record)

**Result:** A list of 8 numbers: the flows in the order of the formula codes.

### pipeline_inlet_pressure

**In plain words:** Gives the inlet pressure that a pipeline needs for a given flow, for one pipeline formula.

`pipeline_inlet_pressure(formula, input, q)`

**Inputs:**
- `formula` : The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT. (no unit)
- `input` : The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. (record)
- `q` : The volume flow at the standard state. (m^3/s)

**Result:** One number: the inlet pressure in pascals.

### pipeline_outlet_pressure

**In plain words:** Gives the outlet pressure of a pipeline for a given flow, for one pipeline formula.

`pipeline_outlet_pressure(formula, input, q)`

**Inputs:**
- `formula` : The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT. (no unit)
- `input` : The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. (record)
- `q` : The volume flow at the standard state. (m^3/s)

**Result:** One number: the outlet pressure in pascals.

### pipeline_length

**In plain words:** Gives the pipeline length that passes a given flow, for one pipeline formula.

`pipeline_length(formula, input, q)`

**Inputs:**
- `formula` : The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT. (no unit)
- `input` : The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. (record)
- `q` : The volume flow at the standard state. (m^3/s)

**Result:** One number: the length in metres.

### pipeline_diameter

**In plain words:** Gives the pipe diameter that passes a given flow, for one pipeline formula.

`pipeline_diameter(formula, input, q)`

**Inputs:**
- `formula` : The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT. (no unit)
- `input` : The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. (record)
- `q` : The volume flow at the standard state. (m^3/s)

**Result:** One number: the diameter in metres.

## Numbers with an uncertainty (optional)

A worked example in each language is in the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md).

This section is optional. Plain calls do not change: a plain number gives the same type and the same result bits as before, and the package has no `Imports` entry for an uncertainty package.

All 50 functions (and their `_f32` forms) accept an uncertain number in place of a plain number, under the same function name. An uncertain number is an S3 object of class `uncertain`. You supply the accessors `nominal()` and `std_dev()` for its class, and the arithmetic operators. A `covariance()` accessor is optional and gives correlation between the inputs of one call.

Plain call and uncertain call side by side:

<!-- uncertainty example -->
```r
library(ricemathfluidcompressible)

measured <- function(nominal, std_dev) {
  structure(list(nominal = nominal, std_dev = std_dev), class = c("measured", "uncertain"))
}
nominal.measured <- function(x) if (inherits(x, "measured")) x$nominal else x
std_dev.measured <- function(x) x$std_dev
Ops.measured <- function(e1, e2) {
  one <- if (inherits(e1, "measured")) e1 else e2
  other <- if (inherits(e1, "measured")) e2 else e1
  scale <- if (.Generic == "*") abs(other) else 1
  measured(get(.Generic)(nominal.measured(e1), nominal.measured(e2)), scale * one$std_dev)
}

isentropic_pressure_ratio(1.4, 2)
result <- isentropic_pressure_ratio(1.4, measured(2, 0.02))
nominal.measured(result)
std_dev.measured(result)
```

The output is:

<!-- uncertainty output -->
```
[1] 7.824449
[1] 7.824449
[1] 0.2434273
```

The nominal of the uncertain result has the same bits as the plain result. When the interval of two deviations around an input leaves its valid range, or the point is near a corner, the call returns the result and signals a warning of class `near_limit` with the input name. A point where the C function gives an error raises the error of the binding, with the input or output name. A bad `std_dev` is named in the error. A list with an uncertain element gives `ricemath_type_error`: pass scalars.

Use one uncertain input in two calls and subtract the results: the deviation follows the combined derivative, not that of independent values, when the class of the caller tracks its sources.

## Library information

- `rm_version()`: the version of the C library, as text.
- `rm_error_kind(code)`: the error kind of a return code of the C library.
- `rm_error_kind_name(code)`: the name of that kind.
- `rm_status_name(status)`: the name of a kind number.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, isentropic_temperature_ratio_u, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_u, isentropic_pressure_ratio_propagate, isentropic_density_ratio_u, isentropic_density_ratio_propagate, isentropic_area_ratio_u, isentropic_area_ratio_propagate, fanno_temperature_ratio_u, fanno_temperature_ratio_propagate, fanno_pressure_ratio_u, fanno_pressure_ratio_propagate, fanno_density_ratio_u, fanno_density_ratio_propagate, fanno_velocity_ratio_u, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_u, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_u, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_u, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_u, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_u, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_u, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_u, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_propagate, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate, normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_propagate, oblique_shock_deflection_u, oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u, rayleigh_pressure_ratio_u, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_u, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_u, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_u, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_u, prandtl_meyer_mach_propagate, expansion_fan_mach_u, expansion_fan_mach_propagate, mach_angle_u, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_u, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_u, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_u, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_u, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_u, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_u, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate

## Release notes

First version of the R package: every function of the C library header, in double and single precision.

## Source

The source of the R package is in <https://github.com/ricemath/ricemath-fluid-compressible/tree/main/r>.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

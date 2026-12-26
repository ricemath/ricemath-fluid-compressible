# ricemath_fluid_compressible, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#vb)

This library calculates compressible flow of a gas: the flow of a gas that moves so fast that its density changes. It covers isentropic flow, normal and oblique shock waves, expansion fans, flow in a duct with friction (Fanno flow) and flow with heating (Rayleigh flow).

The source folder is [fortran/](https://github.com/ricemath/ricemath-fluid-compressible/tree/main/fortran).

## Install

You need `gfortran`, the Fortran package manager `fpm`, and the Rust tool `cargo`. The Fortran module calls the C library of this project, so you build that library first. These commands are for Linux.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-fluid-compressible.git
cd ricemath-fluid-compressible
cargo build --release -p ricemath-fluid-compressible-capi
```

2. In the `fpm.toml` file of your project, name the `fortran` folder of your copy:

```toml
[dependencies]
ricemath_fluid_compressible = { path = "../ricemath-fluid-compressible/fortran" }
```

3. Tell the linker and your program where the C library is:

```sh
export LD_LIBRARY_PATH="$PWD/../ricemath-fluid-compressible/target/release"
fpm run --link-flag "-L$LD_LIBRARY_PATH"
```

## Example

This program finds the pressure rise and the Mach number behind a normal shock at Mach 2 in air. Then it gives a wrong input on purpose.

```fortran
program quickstart
  use ricemath_fluid_compressible
  implicit none
  real(c_double) :: pressure, mach2
  integer(c_int32_t) :: status
  type(error_detail) :: detail

  call normal_shock_pressure_ratio(1.4_c_double, 2.0_c_double, pressure, status)
  if (status /= rm_ok) error stop "pressure ratio failed"
  call normal_shock_mach(1.4_c_double, 2.0_c_double, mach2, status)
  if (status /= rm_ok) error stop "downstream Mach failed"
  print "(a, f8.4)", "pressure ratio:  ", pressure
  print "(a, f8.4)", "downstream Mach: ", mach2

  call normal_shock_mach(1.4_c_double, 0.5_c_double, mach2, status, detail)
  print "(4a)", "error: ", error_kind_name(status), " in ", error_field(detail)
end program
```

Output:

<!-- expected output of fortran/example/quickstart.f90 -->
```text
pressure ratio:    4.5000
downstream Mach:   0.5774
error: invalid_input in mach
```

## How to read an error

Each subroutine takes its inputs, then `out`, then `status`. A `status` of `rm_ok` (0) means success. Any other value is an error. Then `out` is NaN (not a number) and your program goes on.

| `error_kind(status)` | Meaning |
| --- | --- |
| `rm_invalid_input` | An input is outside its range. |
| `rm_no_value` | The inputs are valid, but no finite result exists. |
| `rm_no_convergence` | The solver did not finish. |
| `rm_panic` | The library failed inside. |
| `rm_unknown_error` | An error that this version does not know. |

- `error_kind_name(status)` gives the kind as text.
- `error_position(status)` gives the number of the refused argument. The first argument is 0. It is -1 when no argument is named.
- To learn more, add a last argument of type `error_detail`. Then `error_field(detail)` gives the name of the refused input.

## Numbers and constants

Give all real inputs and `out` the same kind: `real(c_double)` or `real(c_float)`. The module gives you both kind names. `status`, `regime` and `branch` are of kind `integer(c_int32_t)`. Where a function has two answers, you choose one: `rm_subsonic` or `rm_supersonic` for `regime`, and `rm_weak` or `rm_strong` for `branch`. All angles are in radians. `library_version()` gives the version of the C library.

## Functions

Each call below also accepts a last argument `detail`.

### isentropic_temperature_ratio

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

`call isentropic_temperature_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T0/T, the stagnation temperature over the local temperature (no unit).

### isentropic_pressure_ratio

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

`call isentropic_pressure_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p0/p, the stagnation pressure over the local pressure (no unit).

### isentropic_density_ratio

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

`call isentropic_density_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio rho0/rho, the stagnation density over the local density (no unit).

### isentropic_area_ratio

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

`call isentropic_area_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio A/A*, the flow area over the throat area (no unit).

### isentropic_mach_from_temperature_ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

`call isentropic_mach_from_temperature_ratio(gamma, ratio, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T0/T, the stagnation temperature over the local temperature. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

### isentropic_mach_from_pressure_ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

`call isentropic_mach_from_pressure_ratio(gamma, ratio, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p, the stagnation pressure over the local pressure. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

### isentropic_mach_from_density_ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

`call isentropic_mach_from_density_ratio(gamma, ratio, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): rho0/rho, the stagnation density over the local density. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

### isentropic_mach_from_area_ratio

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

`call isentropic_mach_from_area_ratio(gamma, ratio, regime, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): A/A*, the flow area over the throat area. It is finite and at least 1.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

### normal_shock_mach

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

`call normal_shock_mach(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio the Mach number after the shock (no unit).

### normal_shock_pressure_ratio

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

`call normal_shock_pressure_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p2/p1, the pressure after the shock over the pressure before it (no unit).

### normal_shock_density_ratio

**In plain words:** Tells you how much denser the gas gets across a straight shock.

`call normal_shock_density_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio rho2/rho1, the density after the shock over the density before it (no unit).

### normal_shock_temperature_ratio

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

`call normal_shock_temperature_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio T2/T1, the temperature after the shock over the temperature before it (no unit).

### normal_shock_total_pressure_ratio

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

`call normal_shock_total_pressure_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit).

### normal_shock_pitot_ratio

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

`call normal_shock_pitot_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit).

### oblique_shock_deflection

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

`call oblique_shock_deflection(gamma, mach, beta, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** The flow turning angle (radian).

### oblique_shock_downstream_mach

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

`call oblique_shock_downstream_mach(gamma, mach, beta, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** The Mach number after the shock (no unit).

### oblique_shock_max_deflection

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

`call oblique_shock_max_deflection(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The largest turning angle (radian).

### oblique_shock_max_deflection_wave_angle

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

`call oblique_shock_max_deflection_wave_angle(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The shock angle (radian) at the largest turn.

### oblique_shock_sonic_wave_angle

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

`call oblique_shock_sonic_wave_angle(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The shock angle (radian) at which the Mach number after the shock is 1.

### oblique_shock_sonic_deflection

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

`call oblique_shock_sonic_deflection(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The turning angle (radian) at which the Mach number after the shock is 1.

### prandtl_meyer_angle

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

`call prandtl_meyer_angle(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The Prandtl-Meyer angle (radian). It is 0 at Mach 1.

### prandtl_meyer_max_angle

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

`call prandtl_meyer_max_angle(gamma, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.

**Result:** The limit angle (radian).

### prandtl_meyer_mach

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

`call prandtl_meyer_mach(gamma, nu, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `nu` (radian): the Prandtl-Meyer angle. It is finite, at least 0 and below the limit angle.

**Result:** The Mach number (no unit), at least 1.

### expansion_fan_mach

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

`call expansion_fan_mach(gamma, mach, turn, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the Mach number before the corner. It is finite and at least 1.
- `turn` (radian): the angle of the corner. It is finite and at least 0.

**Result:** The Mach number after the corner (no unit).

### mach_angle

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

`call mach_angle(mach, out, status)`

**Inputs:**
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The Mach angle (radian). It is pi / 2 at Mach 1.

### fanno_temperature_ratio

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

`call fanno_temperature_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

### fanno_pressure_ratio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

`call fanno_pressure_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

### fanno_density_ratio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

`call fanno_density_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit).

### fanno_velocity_ratio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

`call fanno_velocity_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit).

### fanno_total_pressure_ratio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

`call fanno_total_pressure_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

### fanno_friction_parameter

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

`call fanno_friction_parameter(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit).

### rayleigh_pressure_ratio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

`call rayleigh_pressure_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

### rayleigh_temperature_ratio

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

`call rayleigh_temperature_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

### rayleigh_density_ratio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

`call rayleigh_density_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit).

### rayleigh_velocity_ratio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

`call rayleigh_velocity_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit).

### rayleigh_total_temperature_ratio

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

`call rayleigh_total_temperature_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit).

### rayleigh_total_pressure_ratio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

`call rayleigh_total_pressure_ratio(gamma, mach, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

### normal_shock_mach_from_pressure_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

`call normal_shock_mach_from_pressure_ratio(gamma, ratio, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p2/p1, the pressure after the shock over that before it. It is finite and at least 1.

**Result:** The Mach number before the shock (no unit), at least 1.

### normal_shock_mach_from_density_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

`call normal_shock_mach_from_density_ratio(gamma, ratio, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): rho2/rho1, the density after the shock over that before it. It is finite, at least 1 and below (gamma + 1) / (gamma - 1).

**Result:** The Mach number before the shock (no unit), at least 1.

### normal_shock_mach_from_temperature_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

`call normal_shock_mach_from_temperature_ratio(gamma, ratio, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T2/T1, the temperature after the shock over that before it (absolute temperatures). It is finite and at least 1.

**Result:** The Mach number before the shock (no unit), at least 1.

### normal_shock_mach_from_total_pressure_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

`call normal_shock_mach_from_total_pressure_ratio(gamma, ratio, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p02/p01, the stagnation pressure after the shock over that before it. It is finite, above 0 and at most 1.

**Result:** The Mach number before the shock (no unit), at least 1.

### normal_shock_mach_from_downstream_mach

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

`call normal_shock_mach_from_downstream_mach(gamma, mach2, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach2` (no unit): the Mach number after the shock. It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1.

**Result:** The Mach number before the shock (no unit), at least 1.

### fanno_mach_from_temperature_ratio

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

`call fanno_mach_from_temperature_ratio(gamma, ratio, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T/T*, the temperature over that at Mach 1. It is finite, above 0 and below (gamma + 1) / 2.

**Result:** The Mach number (no unit).

### fanno_mach_from_pressure_ratio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

`call fanno_mach_from_pressure_ratio(gamma, ratio, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite and above 0.

**Result:** The Mach number (no unit).

### rayleigh_mach_from_pressure_ratio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

`call rayleigh_mach_from_pressure_ratio(gamma, ratio, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite, above 0 and below gamma + 1.

**Result:** The Mach number (no unit).

### fanno_mach_from_friction_parameter

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

`call fanno_mach_from_friction_parameter(gamma, value, regime, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `value` (no unit): the friction parameter. It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

### fanno_mach_from_total_pressure_ratio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

`call fanno_mach_from_total_pressure_ratio(gamma, ratio, regime, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 1.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

### rayleigh_mach_from_total_temperature_ratio

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

`call rayleigh_mach_from_total_temperature_ratio(gamma, ratio, regime, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T0/T0*, the stagnation temperature over that at Mach 1. It is finite and at least 0. The branch gives the upper limit.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

### rayleigh_mach_from_total_pressure_ratio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

`call rayleigh_mach_from_total_pressure_ratio(gamma, ratio, regime, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 0. The branch gives the range.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

### oblique_shock_wave_angle

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

`call oblique_shock_wave_angle(gamma, mach, theta, branch, out, status)`

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `theta` (radian): the angle by which the flow turns. It is finite and at least 0.
- `branch` (`ShockBranch::Weak` or `ShockBranch::Strong`): which of the two possible shocks you want. The weak shock is the usual one.

**Result:** The shock angle (radian) of the branch that you chose.

### conical_shock_flow_taylor_maccoll

**In plain words:** Tells you the cone shape and surface flow that fit a known shock angle around a sharp cone pointed into the flow.

- **Call:** `call conical_shock_flow_taylor_maccoll(gamma, mach, beta, out, status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |
  | `beta` | number | radian | The shock wave angle. | It is finite, from the Mach angle to pi/2. |

- **Result:** An array `out(3)`: cone_angle, surface_mach, surface_pressure_ratio.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Taylor-Maccoll equations integrated with fixed-step fourth-order Runge-Kutta.

### conical_shock_max_cone_angle_taylor_maccoll

**In plain words:** Tells you the widest sharp cone whose shock can remain attached at the given speed.

- **Call:** `call conical_shock_max_cone_angle_taylor_maccoll(gamma, mach, out, status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |

- **Result:** A number.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Golden-section search over Taylor-Maccoll cone solutions.

### conical_shock_wave_angle_taylor_maccoll

**In plain words:** Tells you the shock angle around a sharp cone when you know the cone half angle.

- **Call:** `call conical_shock_wave_angle_taylor_maccoll(gamma, mach, theta, branch, out, status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |
  | `theta` | number | radian | The cone half angle. | It is finite and above 0. |
  | `branch` | integer | no unit | Which of the two possible shocks you want. | `rm_weak` or `rm_strong`. |

- **Result:** A number.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Taylor-Maccoll cone solutions with branch selection and bisection.

### shock_polar_velocity

**In plain words:** Tells you the two parts of the speed behind a slanted shock so you can draw how the flow changes direction.

- **Call:** `call shock_polar_velocity(gamma, mach, beta, out, status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |
  | `beta` | number | radian | The shock wave angle. | It is finite, from the Mach angle to pi/2. |

- **Result:** An array `out(2)`: u, v.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Oblique-shock relations and the density jump.

### shock_polar_pressure

**In plain words:** Tells you the turn and pressure rise behind a slanted shock so you can draw the possible downstream states.

- **Call:** `call shock_polar_pressure(gamma, mach, beta, out, status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |
  | `beta` | number | radian | The shock wave angle. | It is finite, from the Mach angle to pi/2. |

- **Result:** An array `out(2)`: deflection, pressure_ratio.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Oblique-shock deflection and normal-shock pressure from the normal Mach component.

### oblique_shock_regular_reflection

**In plain words:** Tells you the flow state after a slanted shock hits a flat wall and a second shock turns the flow back along the wall.

- **Call:** `call oblique_shock_regular_reflection(gamma, mach, beta, branch, out, status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |
  | `beta` | number | radian | The shock wave angle. | It is finite, from the Mach angle to pi/2. |
  | `branch` | integer | no unit | Which of the two possible shocks you want. | `rm_weak` or `rm_strong`. |

- **Result:** An array `out(6)`: deflection, intermediate_mach, reflected_wave_angle, wall_angle, downstream_mach, pressure_ratio.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Two consecutive oblique shocks with equal and opposite flow turns.

### end_wall_reflected_shock_pressure_ratio

**In plain words:** Tells you how much a moving shock raises the pressure again when it reflects from the closed end of a tube.

- **Call:** `call end_wall_reflected_shock_pressure_ratio(gamma, mach, out, status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |

- **Result:** A number.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Closed reflected-shock pressure relation from the incident pressure ratio.

### vibrational_gamma

**In plain words:** Tells you how molecular vibration changes the way a hot gas stores heat.

- **Call:** `call vibrational_gamma(gamma, theta_v, temperature, out, status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `theta_v` | number | kelvin | The vibrational temperature of the gas. | It is finite and above 0. |
  | `temperature` | number | kelvin | The static temperature. | It is finite and above 0. |

- **Result:** A number.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Specific heat of one equilibrium harmonic-oscillator vibration mode.

### vibrational_isentropic_mach

**In plain words:** Tells you the speed of a hot gas from its temperature drop while allowing the molecules to store energy in vibration.

- **Call:** `call vibrational_isentropic_mach(gamma, theta_v, total_temperature, temperature, out, status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `theta_v` | number | kelvin | The vibrational temperature of the gas. | It is finite and above 0. |
  | `total_temperature` | number | kelvin | The total temperature. | It is finite and above 0. |
  | `temperature` | number | kelvin | The static temperature. | It is finite and above 0. |

- **Result:** A number.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Energy balance with temperature-dependent enthalpy and sound speed.

### vibrational_isentropic_pressure_ratio

**In plain words:** Tells you how pressure changes between a hot gas at rest and the moving gas while allowing molecular vibration.

- **Call:** `call vibrational_isentropic_pressure_ratio(gamma, theta_v, total_temperature, temperature, out, status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `theta_v` | number | kelvin | The vibrational temperature of the gas. | It is finite and above 0. |
  | `total_temperature` | number | kelvin | The total temperature. | It is finite and above 0. |
  | `temperature` | number | kelvin | The static temperature. | It is finite and above 0. |

- **Result:** A number.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Exponential of the temperature-dependent entropy difference.

### vibrational_normal_shock

**In plain words:** Tells you the pressure, density and temperature rise across a normal shock when hot molecules can vibrate.

- **Call:** `call vibrational_normal_shock(gamma, theta_v, mach, temperature, out, status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `theta_v` | number | kelvin | The vibrational temperature of the gas. | It is finite and above 0. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | It is finite and at least 1 for a shock function, and above 0 for a vibrational gas. |
  | `temperature` | number | kelvin | The static temperature. | It is finite and above 0. |

- **Result:** An array `out(3)`: pressure_ratio, density_ratio, temperature_ratio.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Bisection of the energy balance with mass and momentum conservation.

### isothermal_choke_pressure_ratio

**In plain words:** Tells you how far the pressure can fall along a long pipe with friction at constant temperature before the flow chokes. The result is the ratio of the inlet pressure to the outlet pressure at the choke.

- **Call:** `call isothermal_choke_pressure_ratio(loss, out, status)`. Add `use ricemath_fluid_compressible_pipe_flow`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `loss` | number | no unit | The friction loss f L / D: the Darcy friction factor times the pipe length, divided by the diameter. | It is finite and at least 0. |

- **Result:** A number: the pressure ratio p1 / p2 at the choke.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Bisection on the isothermal choke equation.

### isothermal_mass_flux

**In plain words:** Tells you how much gas flows through a pipe at constant temperature when you know the pressure at each end. If the pressure drop is too large, the flow chokes and the result says so.

- **Call:** `call isothermal_mass_flux(p1, p2, temperature, gas_constant, friction_factor, length, diameter, out, status)`. Add `use ricemath_fluid_compressible_pipe_flow`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p1` | number | pascal | The inlet pressure. | It is finite and above 0. |
  | `p2` | number | pascal | The outlet pressure. | It is finite, above 0 and not above `p1`. |
  | `temperature` | number | kelvin | The gas temperature. | It is finite and above 0. |
  | `gas_constant` | number | joule per kilogram kelvin | The specific gas constant. | It is finite and above 0. |
  | `friction_factor` | number | no unit | The Darcy friction factor. | It is finite and above 0. |
  | `length` | number | metre | The pipe length. | It is finite and above 0. |
  | `diameter` | number | metre | The inner pipe diameter. | It is finite and above 0. |

- **Result:** Three numbers: the mass flux (kilogram per square metre per second), the outlet pressure (pascal; at a choke it is the choke pressure) and the choked flag (0 or 1). `out` is an array of that size.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Closed formula for the isothermal flow; bisection for the choke ratio.

### isothermal_outlet_pressure

**In plain words:** Tells you the pressure at the end of a long pipe at constant temperature when you know the inlet pressure and the mass flux.

- **Call:** `call isothermal_outlet_pressure(p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter, out, status)`. Add `use ricemath_fluid_compressible_pipe_flow`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p1` | number | pascal | The inlet pressure. | It is finite and above 0. |
  | `mass_flux` | number | kilogram per square metre per second | The mass flux. | It is finite and at least 0. |
  | `temperature` | number | kelvin | The gas temperature. | It is finite and above 0. |
  | `gas_constant` | number | joule per kilogram kelvin | The specific gas constant. | It is finite and above 0. |
  | `friction_factor` | number | no unit | The Darcy friction factor. | It is finite and above 0. |
  | `length` | number | metre | The pipe length. | It is finite and above 0. |
  | `diameter` | number | metre | The inner pipe diameter. | It is finite and above 0. |

- **Result:** A number: the outlet pressure (pascal).
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Inverse of the isothermal mass flux, found by bisection.

### isothermal_inlet_pressure

**In plain words:** Tells you the pressure at the start of a long pipe at constant temperature when you know the outlet pressure and the mass flux.

- **Call:** `call isothermal_inlet_pressure(p2, mass_flux, temperature, gas_constant, friction_factor, length, diameter, out, status)`. Add `use ricemath_fluid_compressible_pipe_flow`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p2` | number | pascal | The outlet pressure. | It is finite and above 0. |
  | `mass_flux` | number | kilogram per square metre per second | The mass flux. | It is finite and at least 0. |
  | `temperature` | number | kelvin | The gas temperature. | It is finite and above 0. |
  | `gas_constant` | number | joule per kilogram kelvin | The specific gas constant. | It is finite and above 0. |
  | `friction_factor` | number | no unit | The Darcy friction factor. | It is finite and above 0. |
  | `length` | number | metre | The pipe length. | It is finite and above 0. |
  | `diameter` | number | metre | The inner pipe diameter. | It is finite and above 0. |

- **Result:** A number: the inlet pressure (pascal).
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Closed formula for the isothermal flow.

### adiabatic_mass_flux

**In plain words:** Tells you how much gas flows through a pipe with friction and no heat exchange when you know the inlet state and the outlet pressure. If the pressure drop is too large, the flow chokes at Mach 1.

- **Call:** `call adiabatic_mass_flux(gamma, p1, t1, p2, gas_constant, loss, out, status)`. Add `use ricemath_fluid_compressible_pipe_flow`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | It is finite and greater than 1. |
  | `p1` | number | pascal | The inlet pressure. | It is finite and above 0. |
  | `t1` | number | kelvin | The inlet temperature. | It is finite and above 0. |
  | `p2` | number | pascal | The outlet pressure. | It is finite and above 0. |
  | `gas_constant` | number | joule per kilogram kelvin | The specific gas constant. | It is finite and above 0. |
  | `loss` | number | no unit | The friction loss f L / D. | It is finite and at least 0. |

- **Result:** Six numbers: the mass flux (kilogram per square metre per second), the inlet Mach number, the outlet Mach number, the outlet temperature (kelvin), the outlet pressure (pascal) and the choked flag (0 or 1). `out` is an array of that size.
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Bisection of the Fanno-flow relations between the inlet and the outlet.

### volumetric_flow_at_reference

**In plain words:** Tells you the volume flow of a gas at a reference pressure and temperature when you know the mass flow.

- **Call:** `call volumetric_flow_at_reference(mass_flow, gas_constant, reference_pressure, reference_temperature, out, status)`. Add `use ricemath_fluid_compressible_pipe_flow`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `mass_flow` | number | kilogram per second | The mass flow. | It is finite and at least 0. |
  | `gas_constant` | number | joule per kilogram kelvin | The specific gas constant. | It is finite and above 0. |
  | `reference_pressure` | number | pascal | The reference pressure. | It is finite and above 0. |
  | `reference_temperature` | number | kelvin | The reference temperature. | It is finite and above 0. |

- **Result:** A number: the volume flow (cubic metre per second).
- **Errors:** `status` is not `rm_ok` and `out` is NaN.
  - An input is outside its allowed range (`rm_invalid_input`). Correct the input and call again.
  - No value exists, or the solver does not finish (`rm_no_value`, `rm_no_convergence`). Correct the input and call again.
- **Method:** Ideal gas law.

### nozzle_mass_flow_parameter

**In plain words:** Gives the dimensionless mass flow of the gas at a Mach number. Multiply it by the area and the stagnation pressure and divide by the square root of R times T0 to get kg/s.

- **Call:** `call nozzle_mass_flow_parameter(mach, k, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `mach` (no unit): finite and at least 0. - `k` (no unit): ratio of specific heats, finite and greater than 1.

  | Name | Unit |
  | --- | --- |
  | `mach` | no unit |
  | `k` | no unit |

- **Result:** The dimensionless mass flow (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_mass_flow_parameter(2_c_double, 1.4_c_double, out, status)
! out = 0.405766788964
```

### nozzle_choked_flow_parameter

**In plain words:** Gives the dimensionless mass flow of a throat at Mach 1.

- **Call:** `call nozzle_choked_flow_parameter(k, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `k` (no unit): finite and greater than 1.

  | Name | Unit |
  | --- | --- |
  | `k` | no unit |

- **Result:** The dimensionless choked mass flow (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_choked_flow_parameter(1.4_c_double, out, status)
! out = 0.684731456377
```

### nozzle_mass_flow

**In plain words:** Gives the mass flow through an area at a Mach number.

- **Call:** `call nozzle_mass_flow(area, mach, p0, t0, k, r, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `area` (m^2), `p0` (Pa), `t0` (K): greater than 0. - `mach` (no unit): at least 0. - `k` (no unit): greater than 1; `r` (J/(kg K)): greater than 0.

  | Name | Unit |
  | --- | --- |
  | `area` | m^2 |
  | `mach` | no unit |
  | `p0` | Pa |
  | `t0` | K |
  | `k` | no unit |
  | `r` | J/(kg K) |

- **Result:** The mass flow in kg/s.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_mass_flow(0.001_c_double, 1_c_double, 1000000_c_double, 300_c_double, 1.4_c_double, 287.05_c_double, out, status)
! out = 2.33335531551
```

### nozzle_choked_mass_flow

**In plain words:** Gives the mass flow of a choked throat: the largest flow that the stagnation state and the throat area allow.

- **Call:** `call nozzle_choked_mass_flow(throat_area, p0, t0, k, r, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `throat_area` (m^2), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `throat_area` | m^2 |
  | `p0` | Pa |
  | `t0` | K |
  | `k` | no unit |
  | `r` | J/(kg K) |

- **Result:** The mass flow in kg/s.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_choked_mass_flow(0.001_c_double, 1000000_c_double, 300_c_double, 1.4_c_double, 287.05_c_double, out, status)
! out = 2.33335531551
```

### nozzle_throat_area_for_mass_flow

**In plain words:** Gives the throat area that passes a wanted choked mass flow.

- **Call:** `call nozzle_throat_area_for_mass_flow(mdot, p0, t0, k, r, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `mdot` (kg/s), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `mdot` | kg/s |
  | `p0` | Pa |
  | `t0` | K |
  | `k` | no unit |
  | `r` | J/(kg K) |

- **Result:** The throat area in m^2.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_throat_area_for_mass_flow(2_c_double, 1000000_c_double, 300_c_double, 1.4_c_double, 287.05_c_double, out, status)
! out = 0.000857134782133
```

### nozzle_critical_pressure_ratio

**In plain words:** Gives the pressure ratio p/p0 at which a nozzle chokes.

- **Call:** `call nozzle_critical_pressure_ratio(k, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `k` | no unit |

- **Result:** The critical ratio p*/p0 (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_critical_pressure_ratio(1.4_c_double, out, status)
! out = 0.528281787717
```

### nozzle_thrust_coefficient

**In plain words:** Gives the thrust coefficient F/(p0 A*) of a nozzle with the supersonic design solution.

- **Call:** `call nozzle_thrust_coefficient(area_ratio, ambient_pressure_ratio, k, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `area_ratio` (no unit): at least 1. - `ambient_pressure_ratio` (no unit): pa/p0, at least 0 (0 is vacuum). - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `area_ratio` | no unit |
  | `ambient_pressure_ratio` | no unit |
  | `k` | no unit |

- **Result:** The thrust coefficient (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_thrust_coefficient(2_c_double, 0.05_c_double, 1.4_c_double, out, status)
! out = 1.35760009695
```

### nozzle_thrust

**In plain words:** Gives the thrust from the thrust coefficient.

- **Call:** `call nozzle_thrust(throat_area, p0, coefficient, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `throat_area` (m^2) and `p0` (Pa): greater than 0. - `coefficient` (no unit): finite.

  | Name | Unit |
  | --- | --- |
  | `throat_area` | m^2 |
  | `p0` | Pa |
  | `coefficient` | 1 |

- **Result:** The thrust in N.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_thrust(0.001_c_double, 1000000_c_double, 1.5_c_double, out, status)
! out = 1500
```

### nozzle_characteristic_velocity

**In plain words:** Gives the characteristic velocity c* of the gas in the chamber.

- **Call:** `call nozzle_characteristic_velocity(t0, k, r, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `t0` (K), `r` (J/(kg K)): greater than 0. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `t0` | K |
  | `k` | no unit |
  | `r` | J/(kg K) |

- **Result:** The characteristic velocity in m/s.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_characteristic_velocity(3000_c_double, 1.2_c_double, 400_c_double, out, status)
! out = 1689.11713807
```

### nozzle_specific_impulse

**In plain words:** Gives the specific impulse in seconds from the thrust coefficient and the characteristic velocity.

- **Call:** `call nozzle_specific_impulse(thrust_coefficient, characteristic_velocity, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `thrust_coefficient` (no unit): finite. - `characteristic_velocity` (m/s): greater than 0.

  | Name | Unit |
  | --- | --- |
  | `thrust_coefficient` | 1 |
  | `characteristic_velocity` | m/s |

- **Result:** The specific impulse in seconds.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_specific_impulse(1.5_c_double, 1689_c_double, out, status)
! out = 258.345102558
```

### nozzle_discharge_mass_flow

**In plain words:** Gives the mass flow of a convergent nozzle or an orifice from the back pressure, and tells whether it is choked.

- **Call:** `call nozzle_discharge_mass_flow(area, p0, t0, back_pressure, k, r, discharge_coefficient, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `area` (m^2), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0. - `back_pressure` (Pa): greater than 0 and at most `p0`. - `k` (no unit): greater than 1; `discharge_coefficient`: greater than 0 (1 for the ideal nozzle).

  | Name | Unit |
  | --- | --- |
  | `area` | m^2 |
  | `p0` | Pa |
  | `t0` | K |
  | `back_pressure` | Pa |
  | `k` | no unit |
  | `r` | J/(kg K) |
  | `discharge_coefficient` | no unit |

- **Result:** The pair (mass flow in kg/s, choked). `out` holds 2 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_discharge_mass_flow(0.001_c_double, 1000000_c_double, 300_c_double, 800000_c_double, 1.4_c_double, 287.05_c_double, 0.9_c_double, out, status)
! out = 1.7195051015, 0
```

### nozzle_pressure_ratios

**In plain words:** Gives the three exit pressure ratios p/p0 that mark the regimes of a convergent-divergent nozzle.

- **Call:** `call nozzle_pressure_ratios(area_ratio, k, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `area_ratio` (no unit): exit area over throat area, at least 1. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `area_ratio` | no unit |
  | `k` | no unit |

- **Result:** The triple (r1, r2, r3) (no unit). `out` holds 3 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_pressure_ratios(2_c_double, 1.4_c_double, out, status)
! out = 0.937162502432, 0.513400727996, 0.0939326457328
```

### nozzle_shock_location

**In plain words:** Finds the normal shock inside the divergent part of a choked nozzle.

- **Call:** `call nozzle_shock_location(area_ratio, back_pressure_ratio, k, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `area_ratio` (no unit): at least 1. - `back_pressure_ratio` (no unit): greater than 0 and at most 1; the regime must be `ShockInside`. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `area_ratio` | no unit |
  | `back_pressure_ratio` | no unit |
  | `k` | no unit |

- **Result:** The tuple (shock Mach number, shock area ratio A/A*, exit Mach number, total pressure ratio across the shock). `out` holds 4 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_shock_location(2_c_double, 0.6_c_double, 1.4_c_double, out, status)
! out = 2.0471572961, 1.75574926198, 0.471861371556, 0.69883617976
```

### isothermal_work_compression

**In plain words:** Gives the work to compress a gas at constant temperature.

- **Call:** `call isothermal_work_compression(p1, p2, t, z, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `p1`, `p2` (Pa), `t` (K), `z`, all above 0.

  | Name | Unit |
  | --- | --- |
  | `p1` | Pa |
  | `p2` | Pa |
  | `t` | K |
  | `z` | no unit |

- **Result:** Work in J/mol.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call isothermal_work_compression(100000_c_double, 1000000_c_double, 300_c_double, 1_c_double, out, status)
! out = 5743.42730424
```

### isentropic_work_compression

**In plain words:** Gives the work to compress a gas along an isentrope, with the compressor efficiency.

- **Call:** `call isentropic_work_compression(t1, k, p1, p2, z, eta, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `t1` (K), `k` above 1, `p1`, `p2` (Pa), `z`, `eta` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `t1` | K |
  | `k` | no unit |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z` | no unit |
  | `eta` | no unit |

- **Result:** Work in J/mol.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call isentropic_work_compression(300_c_double, 1.4_c_double, 100000_c_double, 1000000_c_double, 1_c_double, 0.78_c_double, out, status)
! out = 10416.8769864
```

### isentropic_t_rise_compression

**In plain words:** Gives the outlet temperature of a compressor.

- **Call:** `call isentropic_t_rise_compression(t1, p1, p2, k, eta, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `t1` (K), `p1`, `p2` (Pa), `k` above 1, `eta` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `t1` | K |
  | `p1` | Pa |
  | `p2` | Pa |
  | `k` | no unit |
  | `eta` | no unit |

- **Result:** Outlet temperature in K.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call isentropic_t_rise_compression(286.8_c_double, 54050_c_double, 432400_c_double, 1.4_c_double, 0.78_c_double, out, status)
! out = 585.162940797
```

### polytropic_exponent

**In plain words:** Gives the polytropic exponent from the polytropic efficiency.

- **Call:** `call polytropic_exponent(k, eta_p, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `k` above 1, `eta_p` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `k` | no unit |
  | `eta_p` | no unit |

- **Result:** The exponent `n`.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call polytropic_exponent(1.4_c_double, 0.78_c_double, out, status)
! out = 1.57803468208
```

### polytropic_efficiency_from_exponent

**In plain words:** Gives the polytropic efficiency from the exponent (inverse of `polytropic_exponent`).

- **Call:** `call polytropic_efficiency_from_exponent(k, n, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `k` above 1, `n` above 1.

  | Name | Unit |
  | --- | --- |
  | `k` | no unit |
  | `n` | no unit |

- **Result:** `eta_p` in (0, 1].
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call polytropic_efficiency_from_exponent(1.4_c_double, 1.5_c_double, out, status)
! out = 0.857142857143
```

### isentropic_efficiency_from_polytropic

**In plain words:** Gives the isentropic efficiency of a compressor from its polytropic efficiency.

- **Call:** `call isentropic_efficiency_from_polytropic(pressure_ratio, k, eta_p, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `pressure_ratio` above 1, `k` above 1, `eta_p` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `pressure_ratio` | no unit |
  | `k` | no unit |
  | `eta_p` | no unit |

- **Result:** `eta_s`.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call isentropic_efficiency_from_polytropic(10_c_double, 1.4_c_double, 0.78_c_double, out, status)
! out = 0.702761419126
```

### polytropic_efficiency_from_isentropic

**In plain words:** Gives the polytropic efficiency from the isentropic efficiency.

- **Call:** `call polytropic_efficiency_from_isentropic(pressure_ratio, k, eta_s, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `pressure_ratio` above 1, `k` above 1, `eta_s` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `pressure_ratio` | no unit |
  | `k` | no unit |
  | `eta_s` | no unit |

- **Result:** `eta_p`.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call polytropic_efficiency_from_isentropic(10_c_double, 1.4_c_double, 0.7_c_double, out, status)
! out = 0.777929219406
```

### compression_power

**In plain words:** Gives the compressor power from the work per mole and the molar flow.

- **Call:** `call compression_power(work_per_mol, molar_flow, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `work_per_mol` (J/mol), `molar_flow` (mol/s), both above 0.

  | Name | Unit |
  | --- | --- |
  | `work_per_mol` | J/mol |
  | `molar_flow` | mol/s |

- **Result:** Power in W.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call compression_power(5000_c_double, 3_c_double, out, status)
! out = 15000
```

### compression_power_mass

**In plain words:** Gives the compressor power from the work per mole, the molar mass and the mass flow.

- **Call:** `call compression_power_mass(work_per_mol, molar_mass, mass_flow, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `work_per_mol` (J/mol), `molar_mass` (kg/mol), `mass_flow` (kg/s), all above 0.

  | Name | Unit |
  | --- | --- |
  | `work_per_mol` | J/mol |
  | `molar_mass` | kg/mol |
  | `mass_flow` | kg/s |

- **Result:** Power in W.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call compression_power_mass(5000_c_double, 0.016_c_double, 2_c_double, out, status)
! out = 625000
```

### nozzle_regime

**In plain words:** Tells how a convergent-divergent nozzle runs at a given back pressure: subsonic, shock inside, overexpanded, design or underexpanded.

- **Call:** `call nozzle_regime(area_ratio, back_pressure_ratio, k, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** - `area_ratio` (no unit): at least 1. - `back_pressure_ratio` (no unit): greater than 0 and at most 1. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `area_ratio` | no unit |
  | `back_pressure_ratio` | no unit |
  | `k` | no unit |

- **Result:** A `NozzleRegime` value. The result is an integer code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
call nozzle_regime(2_c_double, 0.6_c_double, 1.4_c_double, out, status)
! out = 1
```

### pipeline_flow

**In plain words:** Gives the gas flow in a long pipeline from the named formula (Weymouth, Panhandle A and B, Spitzglass high pressure, Oliphant, Fritzsche, Muller or IGT).

- **Call:** `call pipeline_flow(0_c_int32_t, input, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `formula`, and a `PipelineInput` (`PipelineInput::new` sets `t_std` = 288.7 K, `p_std` = 101325 Pa, `z_avg` = 1, `efficiency` = 1, `viscosity` = 1e-5 Pa s): `sg`, `t_avg` (K), `length` (m), `diameter` (m), `p1`, `p2` (Pa, absolute).

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The volume flow in m^3/s at the standard state.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
type(pipeline_input) :: input
input = pipeline_input(0.693_c_double, 277.15_c_double, 160000_c_double, 0.34_c_double, 9000000_c_double, 2000000_c_double, 1_c_double, 1_c_double, 1e-05_c_double, 288.7_c_double, 101325_c_double)
call pipeline_flow(0_c_int32_t, input, out, status)
! out = 34.8666199205
```

### pipeline_flow_all

**In plain words:** Gives the flow of all eight formulas at once, in the order of the enum, so you see how far they differ.

- **Call:** `call pipeline_flow_all(input, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** A `PipelineInput` and `out: &mut [T; 8]`.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |

- **Result:** `out` holds the eight flows in m^3/s. `out` holds 8 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
type(pipeline_input) :: input
input = pipeline_input(0.693_c_double, 277.15_c_double, 160000_c_double, 0.34_c_double, 9000000_c_double, 2000000_c_double, 1_c_double, 1_c_double, 1e-05_c_double, 288.7_c_double, 101325_c_double)
call pipeline_flow_all(input, out, status)
! out = 34.8666199205, 46.2617605856, 46.0365878585, 29.4267024628, 28.8515145314, 39.421493844, 60.4575872166, 48.9234691619
```

### pipeline_inlet_pressure

**In plain words:** Gives the inlet pressure that carries a given flow with a given outlet pressure.

- **Call:** `call pipeline_inlet_pressure(0_c_int32_t, input, 34.8666199205_c_double, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `formula`, a `PipelineInput` (the field `p1` is not used) and the flow `q` in m^3/s at the standard state.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `q` | m^3/s |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The inlet pressure in Pa.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
type(pipeline_input) :: input
input = pipeline_input(0.693_c_double, 277.15_c_double, 160000_c_double, 0.34_c_double, 9000000_c_double, 2000000_c_double, 1_c_double, 1_c_double, 1e-05_c_double, 288.7_c_double, 101325_c_double)
call pipeline_inlet_pressure(0_c_int32_t, input, 34.8666199205_c_double, out, status)
! out = 9000000
```

### pipeline_outlet_pressure

**In plain words:** Gives the outlet pressure that results from a given flow and inlet pressure.

- **Call:** `call pipeline_outlet_pressure(0_c_int32_t, input, 34.8666199205_c_double, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `formula`, a `PipelineInput` (the field `p2` is not used) and `q` in m^3/s.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `q` | m^3/s |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The outlet pressure in Pa.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
type(pipeline_input) :: input
input = pipeline_input(0.693_c_double, 277.15_c_double, 160000_c_double, 0.34_c_double, 9000000_c_double, 2000000_c_double, 1_c_double, 1_c_double, 1e-05_c_double, 288.7_c_double, 101325_c_double)
call pipeline_outlet_pressure(0_c_int32_t, input, 34.8666199205_c_double, out, status)
! out = 2000000
```

### pipeline_length

**In plain words:** Gives the pipe length that carries a given flow between two pressures.

- **Call:** `call pipeline_length(0_c_int32_t, input, 34.8666199205_c_double, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `formula`, a `PipelineInput` (the field `length` is not used) and `q`.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `q` | m^3/s |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The length in m.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
type(pipeline_input) :: input
input = pipeline_input(0.693_c_double, 277.15_c_double, 160000_c_double, 0.34_c_double, 9000000_c_double, 2000000_c_double, 1_c_double, 1_c_double, 1e-05_c_double, 288.7_c_double, 101325_c_double)
call pipeline_length(0_c_int32_t, input, 34.8666199205_c_double, out, status)
! out = 160000
```

### pipeline_diameter

**In plain words:** Gives the inner diameter that carries a given flow between two pressures.

- **Call:** `call pipeline_diameter(0_c_int32_t, input, 34.8666199205_c_double, out, status)`. Add `use ricemath_fluid_compressible_nozzle_pipeline`. Give all numbers as `real(c_double)` or all as `real(c_float)`.
- **Inputs:** `formula`, a `PipelineInput` (the field `diameter` is not used) and `q`.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `q` | m^3/s |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The diameter in m.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```fortran
type(pipeline_input) :: input
input = pipeline_input(0.693_c_double, 277.15_c_double, 160000_c_double, 0.34_c_double, 9000000_c_double, 2000000_c_double, 1_c_double, 1_c_double, 1e-05_c_double, 288.7_c_double, 101325_c_double)
call pipeline_diameter(0_c_int32_t, input, 34.8666199205_c_double, out, status)
! out = 0.34
```

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, isentropic_temperature_ratio_u, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_u, isentropic_pressure_ratio_propagate, isentropic_density_ratio_u, isentropic_density_ratio_propagate, isentropic_area_ratio_u, isentropic_area_ratio_propagate, fanno_temperature_ratio_u, fanno_temperature_ratio_propagate, fanno_pressure_ratio_u, fanno_pressure_ratio_propagate, fanno_density_ratio_u, fanno_density_ratio_propagate, fanno_velocity_ratio_u, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_u, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_u, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_u, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_u, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_u, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_u, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_u, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_propagate, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate, normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_propagate, oblique_shock_deflection_u, oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u, rayleigh_pressure_ratio_u, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_u, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_u, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_u, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_u, prandtl_meyer_mach_propagate, expansion_fan_mach_u, expansion_fan_mach_propagate, mach_angle_u, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_u, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_u, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_u, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_u, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_u, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_u, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate

## Release notes

The newest release is first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/CHANGELOG.md).

### Unreleased

- First version of the Fortran module. It has all 50 functions, for both `real(c_double)` and `real(c_float)`.
- It is in no package registry. Build it from a copy of the source, as the Install section shows.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-compressible/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Measured inputs and uncertainty notes

A worked example in each language is in the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Every function above also takes one `measured` value per real input, in the same order as the plain call.
A `measured` holds a `value` and a `std_dev` (0 for an exact input). The call returns a `measured_result`
in `out`. The plain calls do not change: their names, arguments, results, errors and speed are the same,
and the existing specific procedures stay in each generic interface.

Side by side:

```fortran
call isentropic_temperature_ratio(1.4_c_double, 2.0_c_double, y, status)
call isentropic_temperature_ratio(measured(1.4_c_double, 0.01_c_double), &
  measured(2.0_c_double, 0.05_c_double), r, status)
! r%value is bit for bit equal to y.
```

A regime or branch code keeps its place in the plain argument list. After `detail`, the optional keyword
`correlation=` takes an N by N matrix of the real inputs; leaving it out means independent inputs. The
variance is the full sum of `g(i) g(j) u(i) u(j) r(i,j)`, so exact inputs add nothing.

The `measured_result` components are `value`, `std_dev`, `gradient` (the output by each input, in plain
order), `note`, `note_kind`, `note_input` and `note_message`. `note` is 0 when there is nothing to report.
`note_kind` is `rm_note_near_limit` (an input is within two standard deviations of a limit, or of a formula
switch; the result is still valid) or `rm_note_unavailable` (the output has no correct standard deviation;
value and `std_dev` are NaN). `note_input` is the 1-based position of the input that the note names, or 0.
`note_text(note)` returns the text of a note; `note_message` adds the input name. Check the note even when
`status` is 0. A bad deviation gives `rm_bad_std_dev` with the field `std_dev`; a bad matrix gives
`rm_bad_correlation`; an output with no usable result gives `rm_unavailable`. After an error the
components are NaN.

The generics are made by `tools/gen_fortran_measured.py` and call the `_propagate` functions of the C library.

# ricemath.fluidcompressible, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#vb)

This library does the arithmetic of gas flow at high speed. Think of air that rushes through a rocket nozzle, a jet engine inlet or a supersonic wind tunnel. At such speeds the air gets squeezed and heated, and simple rules do not work. The library gives you the right formulas, ready to call from your own program. Engineers, students and hobby builders use it. For example, air moves at twice the speed of sound. You call `isentropic_pressure_ratio` and learn that the pressure in the tank that feeds this flow is about 7.8 times the pressure in the flow. The library assumes a perfect gas (a gas with simple, constant properties). Each function checks its inputs and returns an error when an input makes no sense.

This page is for MATLAB and Octave. The package is `ricemath.fluidcompressible`. It has 50 numerical functions and one `version` function. This page stands alone.

## Install

The package is in this repository. It is in no package registry, no File Exchange and no Octave package list. You build it from a checkout of the repository.

**Supported versions and platforms:**

- Octave 8 or newer, with `mkoctfile`. The gate builds and tests it on Linux.
- MATLAB with its own `mex` command (the build uses `-R2018a`). The build command below is for Linux. Other platforms need other compiler and library options.
- Both need a C compiler and Rust (to build the C library).
- Python 3 (standard library only) is needed only to build the Octave package archive.

### Build with Octave

Run this from the root of the checkout:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-compressible-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidcompressible_mex
```

### Build with MATLAB

Build the C library with the `cargo` command above. Then run this in MATLAB from the root of the checkout:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_compressible_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidcompressible_mex');
```

### Import line

Add the three folders to the path. This is the import line for both programs:

```matlab
root = pwd;
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
```

Then call a function by its full name, for example `ricemath.fluidcompressible.mach_angle(2)`. In this page, `fc` is short for `ricemath.fluidcompressible`. It is not an alias. In MATLAB you can write `import ricemath.fluidcompressible.*` to drop the prefix. Octave has no package import, so use the full name there.

To install a local Octave package instead, see the Technical notes at the end of this page.

## Quick start

### A program that gets a result

This is the program `matlab/examples/example.m`. Angles are in radians.

```matlab
% Perfect-gas flow through the C library. Angles are in radians.
% Copyright (c) 2026 Kevin J. Rice
fprintf('T0/T = %.12g\n', ricemath.fluidcompressible.isentropic_temperature_ratio(1.4, 2));
fprintf('Shock M2 = %.12g\n', ricemath.fluidcompressible.normal_shock_mach(1.4, 2));
fprintf('Prandtl-Meyer angle = %.12g\n', ricemath.fluidcompressible.prandtl_meyer_angle(1.4, 2));
fprintf('Fanno p/p* = %.12g\n', ricemath.fluidcompressible.fanno_pressure_ratio(1.4, 2));
fprintf('Rayleigh T0/T0* = %.12g\n', ...
        ricemath.fluidcompressible.rayleigh_total_temperature_ratio(1.4, 2));
[result, err] = ricemath.fluidcompressible.isentropic_temperature_ratio(0.5, 2);
fprintf('Error: %.12g %s (%s)\n', err.status, err.kind_name, err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
T0/T = 1.8
Shock M2 = 0.57735026919
Prandtl-Meyer angle = 0.460413682083
Fanno p/p* = 0.408248290464
Rayleigh T0/T0* = 0.793388429752
Error: 257 invalid_input (invalid input gamma: must be finite and greater than 1)
```

### A program that shows an error

With one output, an error is thrown. Catch it with `try` and `catch`. The same code works in MATLAB and Octave.

```matlab
try
    ricemath.fluidcompressible.isentropic_temperature_ratio(0.5, 2);
catch caught
    disp(caught.identifier);
end
```

<!-- expected output of the error program -->
```text
ricemath:fluidcompressible:invalid_input
```

## Functions

Every function has two call forms:

- `out = fc.<name>(...)` returns the result. It throws an error with an identifier that starts with `ricemath:fluidcompressible:`.
- `[out, err] = fc.<name>(...)` returns `err = []` on success. On a C error it returns `out = []` and the error struct in `err`.

Angles are in radians. Mach numbers, `gamma` and all ratios have no unit. Arguments of the same size, or scalars, give an array result. Sizes that differ follow the broadcast rule (a size 1 dimension expands). A `single` input gives a `single` result.

| Function | What it gives |
|---|---|
| [`isentropic_temperature_ratio`](#isentropic_temperature_ratio) | Tells you how much colder the moving gas is than the same gas at rest. |
| [`isentropic_pressure_ratio`](#isentropic_pressure_ratio) | Tells you how much lower the pressure is in the moving gas than in the same gas at rest. |
| [`isentropic_density_ratio`](#isentropic_density_ratio) | Tells you how much less dense the moving gas is than the same gas at rest. |
| [`isentropic_area_ratio`](#isentropic_area_ratio) | Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). |
| [`isentropic_mach_from_temperature_ratio`](#isentropic_mach_from_temperature_ratio) | Tells you the Mach number when you know the ratio of tank temperature to local temperature. |
| [`isentropic_mach_from_pressure_ratio`](#isentropic_mach_from_pressure_ratio) | Tells you the Mach number when you know the ratio of tank pressure to local pressure. |
| [`isentropic_mach_from_density_ratio`](#isentropic_mach_from_density_ratio) | Tells you the Mach number when you know the ratio of tank density to local density. |
| [`isentropic_mach_from_area_ratio`](#isentropic_mach_from_area_ratio) | Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. |
| [`normal_shock_mach`](#normal_shock_mach) | Tells you how fast the gas moves after a straight shock, as a Mach number. |
| [`normal_shock_pressure_ratio`](#normal_shock_pressure_ratio) | Tells you how much the pressure rises across a straight shock. |
| [`normal_shock_density_ratio`](#normal_shock_density_ratio) | Tells you how much denser the gas gets across a straight shock. |
| [`normal_shock_temperature_ratio`](#normal_shock_temperature_ratio) | Tells you how much hotter the gas gets across a straight shock. |
| [`normal_shock_total_pressure_ratio`](#normal_shock_total_pressure_ratio) | Tells you how much of the stagnation pressure a straight shock destroys. |
| [`normal_shock_pitot_ratio`](#normal_shock_pitot_ratio) | Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. |
| [`oblique_shock_deflection`](#oblique_shock_deflection) | Tells you how far a slanted shock turns the flow, when you know the angle of the shock. |
| [`oblique_shock_downstream_mach`](#oblique_shock_downstream_mach) | Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock. |
| [`oblique_shock_max_deflection`](#oblique_shock_max_deflection) | Tells you the largest turn that an attached slanted shock can make at a given Mach number. |
| [`oblique_shock_max_deflection_wave_angle`](#oblique_shock_max_deflection_wave_angle) | Tells you the angle of the shock when the turn is the largest one possible. |
| [`oblique_shock_sonic_wave_angle`](#oblique_shock_sonic_wave_angle) | Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. |
| [`oblique_shock_sonic_deflection`](#oblique_shock_sonic_deflection) | Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1. |
| [`prandtl_meyer_angle`](#prandtl_meyer_angle) | Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. |
| [`prandtl_meyer_max_angle`](#prandtl_meyer_max_angle) | Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give. |
| [`prandtl_meyer_mach`](#prandtl_meyer_mach) | Tells you the Mach number that goes with a given Prandtl-Meyer angle. |
| [`expansion_fan_mach`](#expansion_fan_mach) | Tells you the Mach number after a flow turns around a convex corner. |
| [`mach_angle`](#mach_angle) | Tells you the angle of the faint wave that a supersonic flow makes. |
| [`fanno_temperature_ratio`](#fanno_temperature_ratio) | Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction. |
| [`fanno_pressure_ratio`](#fanno_pressure_ratio) | Tells you how the pressure compares with its value at Mach 1 in a duct with friction. |
| [`fanno_density_ratio`](#fanno_density_ratio) | Tells you how the density compares with its value at Mach 1 in a duct with friction. |
| [`fanno_velocity_ratio`](#fanno_velocity_ratio) | Tells you how the gas speed compares with its value at Mach 1 in a duct with friction. |
| [`fanno_total_pressure_ratio`](#fanno_total_pressure_ratio) | Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. |
| [`fanno_friction_parameter`](#fanno_friction_parameter) | Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. |
| [`rayleigh_pressure_ratio`](#rayleigh_pressure_ratio) | Tells you how the pressure compares with its value at Mach 1 in a duct with heating. |
| [`rayleigh_temperature_ratio`](#rayleigh_temperature_ratio) | Tells you how the temperature compares with its value at Mach 1 in a duct with heating. |
| [`rayleigh_density_ratio`](#rayleigh_density_ratio) | Tells you how the density compares with its value at Mach 1 in a duct with heating. |
| [`rayleigh_velocity_ratio`](#rayleigh_velocity_ratio) | Tells you how the gas speed compares with its value at Mach 1 in a duct with heating. |
| [`rayleigh_total_temperature_ratio`](#rayleigh_total_temperature_ratio) | Tells you how much heat the flow can still take before it reaches Mach 1. |
| [`rayleigh_total_pressure_ratio`](#rayleigh_total_pressure_ratio) | Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating. |
| [`normal_shock_mach_from_pressure_ratio`](#normal_shock_mach_from_pressure_ratio) | Tells you how fast the flow was before a straight shock, when you know the pressure jump. |
| [`normal_shock_mach_from_density_ratio`](#normal_shock_mach_from_density_ratio) | Tells you how fast the flow was before a straight shock, when you know the density jump. |
| [`normal_shock_mach_from_temperature_ratio`](#normal_shock_mach_from_temperature_ratio) | Tells you how fast the flow was before a straight shock, when you know the temperature jump. |
| [`normal_shock_mach_from_total_pressure_ratio`](#normal_shock_mach_from_total_pressure_ratio) | Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost. |
| [`normal_shock_mach_from_downstream_mach`](#normal_shock_mach_from_downstream_mach) | Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock. |
| [`fanno_mach_from_temperature_ratio`](#fanno_mach_from_temperature_ratio) | Tells you the Mach number when you know the temperature compared with its value at Mach 1. |
| [`fanno_mach_from_pressure_ratio`](#fanno_mach_from_pressure_ratio) | Tells you the Mach number when you know the pressure compared with its value at Mach 1. |
| [`rayleigh_mach_from_pressure_ratio`](#rayleigh_mach_from_pressure_ratio) | Tells you the Mach number when you know the pressure compared with its value at Mach 1. |
| [`fanno_mach_from_friction_parameter`](#fanno_mach_from_friction_parameter) | Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. |
| [`fanno_mach_from_total_pressure_ratio`](#fanno_mach_from_total_pressure_ratio) | Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. |
| [`rayleigh_mach_from_total_temperature_ratio`](#rayleigh_mach_from_total_temperature_ratio) | Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. |
| [`rayleigh_mach_from_total_pressure_ratio`](#rayleigh_mach_from_total_pressure_ratio) | Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. |
| [`oblique_shock_wave_angle`](#oblique_shock_wave_angle) | Tells you the angle of the shock that a wedge makes, when you know the wedge turn. |
| [`version`](#version) | The version text of the library. |

### `isentropic_temperature_ratio`

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

- **Call:** `out = fc.isentropic_temperature_ratio(gamma, mach)` or `[out, err] = fc.isentropic_temperature_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio T0/T, the stagnation temperature over the local temperature (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.isentropic_temperature_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
1.8
```

- **Method:** Closed formula of the Mach number and gamma.

### `isentropic_pressure_ratio`

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

- **Call:** `out = fc.isentropic_pressure_ratio(gamma, mach)` or `[out, err] = fc.isentropic_pressure_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio p0/p, the stagnation pressure over the local pressure (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.isentropic_pressure_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
7.82444906687
```

- **Method:** Closed formula of the Mach number and gamma.

### `isentropic_density_ratio`

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

- **Call:** `out = fc.isentropic_density_ratio(gamma, mach)` or `[out, err] = fc.isentropic_density_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio rho0/rho, the stagnation density over the local density (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.isentropic_density_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
4.34691614826
```

- **Method:** Closed formula of the Mach number and gamma.

### `isentropic_area_ratio`

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

- **Call:** `out = fc.isentropic_area_ratio(gamma, mach)` or `[out, err] = fc.isentropic_area_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio A/A*, the flow area over the throat area (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.isentropic_area_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
1.6875
```

- **Method:** Closed formula of the Mach number and gamma.

### `isentropic_mach_from_temperature_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

- **Call:** `out = fc.isentropic_mach_from_temperature_ratio(gamma, ratio)` or `[out, err] = fc.isentropic_mach_from_temperature_ratio(gamma, ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | T0/T, the stagnation temperature over the local temperature. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number (no unit), at least 0.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio below 1 gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.isentropic_mach_from_temperature_ratio(1.4, 1.8));
```

<!-- expected output of the example -->
```text
2
```

- **Method:** Inverts the closed formula of the temperature ratio.

### `isentropic_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

- **Call:** `out = fc.isentropic_mach_from_pressure_ratio(gamma, ratio)` or `[out, err] = fc.isentropic_mach_from_pressure_ratio(gamma, ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | p0/p, the stagnation pressure over the local pressure. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number (no unit), at least 0.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio below 1 gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.isentropic_mach_from_pressure_ratio(1.4, 7.824));
```

<!-- expected output of the example -->
```text
1.99996310355
```

- **Method:** Inverts the closed formula of the pressure ratio.

### `isentropic_mach_from_density_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

- **Call:** `out = fc.isentropic_mach_from_density_ratio(gamma, ratio)` or `[out, err] = fc.isentropic_mach_from_density_ratio(gamma, ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | rho0/rho, the stagnation density over the local density. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number (no unit), at least 0.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio below 1 gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.isentropic_mach_from_density_ratio(1.4, 4.347));
```

<!-- expected output of the example -->
```text
2.00001736077
```

- **Method:** Inverts the closed formula of the density ratio.

### `isentropic_mach_from_area_ratio`

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

- **Call:** `out = fc.isentropic_mach_from_area_ratio(gamma, ratio, regime)` or `[out, err] = fc.isentropic_mach_from_area_ratio(gamma, ratio, regime)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | A/A*, the flow area over the throat area. | It is finite and at least 1. |
| `regime` | `double` scalar | none | Chooses one of two answers: 0 is the subsonic answer, 1 is the supersonic answer. | 0 or 1 |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio below 1 gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
  - The solver does not finish (identifier `ricemath:fluidcompressible:no_convergence`). Change the inputs. If the inputs are valid, report the case on the issues page.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.isentropic_mach_from_area_ratio(1.4, 1.688, 1));
```

<!-- expected output of the example -->
```text
2.00035547833
```

- **Method:** Finds the root of the area ratio formula with a bracketing solver on the chosen branch.

### `normal_shock_mach`

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

- **Call:** `out = fc.normal_shock_mach(gamma, mach)` or `[out, err] = fc.normal_shock_mach(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio the Mach number after the shock (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.normal_shock_mach(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.57735026919
```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_pressure_ratio`

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

- **Call:** `out = fc.normal_shock_pressure_ratio(gamma, mach)` or `[out, err] = fc.normal_shock_pressure_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio p2/p1, the pressure after the shock over the pressure before it (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.normal_shock_pressure_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
4.5
```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_density_ratio`

**In plain words:** Tells you how much denser the gas gets across a straight shock.

- **Call:** `out = fc.normal_shock_density_ratio(gamma, mach)` or `[out, err] = fc.normal_shock_density_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio rho2/rho1, the density after the shock over the density before it (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.normal_shock_density_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
2.66666666667
```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_temperature_ratio`

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

- **Call:** `out = fc.normal_shock_temperature_ratio(gamma, mach)` or `[out, err] = fc.normal_shock_temperature_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio T2/T1, the temperature after the shock over the temperature before it (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.normal_shock_temperature_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
1.6875
```

- **Method:** Closed formula, the pressure ratio divided by the density ratio.

### `normal_shock_total_pressure_ratio`

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

- **Call:** `out = fc.normal_shock_total_pressure_ratio(gamma, mach)` or `[out, err] = fc.normal_shock_total_pressure_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.normal_shock_total_pressure_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.720873861485
```

- **Method:** Closed formula of the Mach number before the shock and gamma. A very small result becomes zero.

### `normal_shock_pitot_ratio`

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

- **Call:** `out = fc.normal_shock_pitot_ratio(gamma, mach)` or `[out, err] = fc.normal_shock_pitot_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.normal_shock_pitot_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
5.64044081282
```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `oblique_shock_deflection`

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

- **Call:** `out = fc.oblique_shock_deflection(gamma, mach, beta)` or `[out, err] = fc.oblique_shock_deflection(gamma, mach, beta)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
| `beta` | `double` or `single`, scalar or array | radian | the angle between the shock wave and the flow direction. | It is finite, greater than 0 and at most pi / 2. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The flow turning angle (radian).
- **Errors:**
  - An input is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The shock angle is below the Mach angle, so no shock exists (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.oblique_shock_deflection(1.4, 2.0, 0.8));
```

<!-- expected output of the example -->
```text
0.268115816631
```

- **Method:** Closed formula that links the shock angle, the Mach number and the turning angle.

### `oblique_shock_downstream_mach`

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

- **Call:** `out = fc.oblique_shock_downstream_mach(gamma, mach, beta)` or `[out, err] = fc.oblique_shock_downstream_mach(gamma, mach, beta)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
| `beta` | `double` or `single`, scalar or array | radian | the angle between the shock wave and the flow direction. | It is finite, greater than 0 and at most pi / 2. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number after the shock (no unit).
- **Errors:**
  - An input is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The shock angle is below the Mach angle, so no shock exists (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.oblique_shock_downstream_mach(1.4, 2.0, 0.8));
```

<!-- expected output of the example -->
```text
1.43058894271
```

- **Method:** Closed formula from the part of the Mach number normal to the shock and the turning angle.

### `oblique_shock_max_deflection`

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

- **Call:** `out = fc.oblique_shock_max_deflection(gamma, mach)` or `[out, err] = fc.oblique_shock_max_deflection(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The largest turning angle (radian).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.oblique_shock_max_deflection(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.40096377004
```

- **Method:** Closed formula for the maximum of the turning angle.

### `oblique_shock_max_deflection_wave_angle`

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

- **Call:** `out = fc.oblique_shock_max_deflection_wave_angle(gamma, mach)` or `[out, err] = fc.oblique_shock_max_deflection_wave_angle(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The shock angle (radian) at the largest turn.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.oblique_shock_max_deflection_wave_angle(1.4, 2.0));
```

<!-- expected output of the example -->
```text
1.12868662195
```

- **Method:** Closed formula for the shock angle at the maximum turn.

### `oblique_shock_sonic_wave_angle`

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

- **Call:** `out = fc.oblique_shock_sonic_wave_angle(gamma, mach)` or `[out, err] = fc.oblique_shock_sonic_wave_angle(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The shock angle (radian) at which the Mach number after the shock is 1.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.oblique_shock_sonic_wave_angle(1.4, 2.0));
```

<!-- expected output of the example -->
```text
1.07312217698
```

- **Method:** Closed formula for the shock angle where the Mach number after the shock is 1.

### `oblique_shock_sonic_deflection`

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

- **Call:** `out = fc.oblique_shock_sonic_deflection(gamma, mach)` or `[out, err] = fc.oblique_shock_sonic_deflection(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The turning angle (radian) at which the Mach number after the shock is 1.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.oblique_shock_sonic_deflection(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.396294228747
```

- **Method:** Closed formula for the turning angle where the Mach number after the shock is 1.

### `prandtl_meyer_angle`

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

- **Call:** `out = fc.prandtl_meyer_angle(gamma, mach)` or `[out, err] = fc.prandtl_meyer_angle(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Prandtl-Meyer angle (radian). It is 0 at Mach 1.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.prandtl_meyer_angle(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.460413682083
```

- **Method:** Closed formula of the Mach number and gamma.

### `prandtl_meyer_max_angle`

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

- **Call:** `out = fc.prandtl_meyer_max_angle(gamma)` or `[out, err] = fc.prandtl_meyer_max_angle(gamma)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The limit angle (radian).
- **Errors:**
  - `gamma` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is not finite (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.prandtl_meyer_max_angle(1.4));
```

<!-- expected output of the example -->
```text
2.27685316369
```

- **Method:** Closed formula of gamma: the angle at infinite Mach number.

### `prandtl_meyer_mach`

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

- **Call:** `out = fc.prandtl_meyer_mach(gamma, nu)` or `[out, err] = fc.prandtl_meyer_mach(gamma, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `nu` | `double` or `single`, scalar or array | radian | the Prandtl-Meyer angle. | It is finite, at least 0 and below the limit angle. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number (no unit), at least 1.
- **Errors:**
  - `gamma` or `nu` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - `nu` is at or above the limit angle (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
  - The solver does not finish (identifier `ricemath:fluidcompressible:no_convergence`). Change the inputs. If the inputs are valid, report the case on the issues page.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.prandtl_meyer_mach(1.4, 0.5));
```

<!-- expected output of the example -->
```text
2.08326364916
```

- **Method:** Finds the root of the Prandtl-Meyer formula with a bracketing solver.

### `expansion_fan_mach`

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

- **Call:** `out = fc.expansion_fan_mach(gamma, mach, turn)` or `[out, err] = fc.expansion_fan_mach(gamma, mach, turn)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the Mach number before the corner. | It is finite and at least 1. |
| `turn` | `double` or `single`, scalar or array | radian | the angle of the corner. | It is finite and at least 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number after the corner (no unit).
- **Errors:**
  - An input is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The sum of the Prandtl-Meyer angle and the turn reaches the limit angle (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
  - The solver does not finish (identifier `ricemath:fluidcompressible:no_convergence`). Change the inputs. If the inputs are valid, report the case on the issues page.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.expansion_fan_mach(1.4, 2.0, 0.1));
```

<!-- expected output of the example -->
```text
2.21456675143
```

- **Method:** Adds the turn to the Prandtl-Meyer angle, then inverts the formula.

### `mach_angle`

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

- **Call:** `out = fc.mach_angle(mach)` or `[out, err] = fc.mach_angle(mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach angle (radian). It is pi / 2 at Mach 1.
- **Errors:**
  - `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is not finite (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.mach_angle(2.0));
```

<!-- expected output of the example -->
```text
0.523598775598
```

- **Method:** The arcsine of one over the Mach number.

### `fanno_temperature_ratio`

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

- **Call:** `out = fc.fanno_temperature_ratio(gamma, mach)` or `[out, err] = fc.fanno_temperature_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.fanno_temperature_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.666666666667
```

- **Method:** Closed formula of the Mach number and gamma.

### `fanno_pressure_ratio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

- **Call:** `out = fc.fanno_pressure_ratio(gamma, mach)` or `[out, err] = fc.fanno_pressure_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.fanno_pressure_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.408248290464
```

- **Method:** Closed formula of the Mach number and gamma.

### `fanno_density_ratio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

- **Call:** `out = fc.fanno_density_ratio(gamma, mach)` or `[out, err] = fc.fanno_density_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio rho/rho*, the density over the density at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.fanno_density_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.612372435696
```

- **Method:** Closed formula of the Mach number and gamma.

### `fanno_velocity_ratio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

- **Call:** `out = fc.fanno_velocity_ratio(gamma, mach)` or `[out, err] = fc.fanno_velocity_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio u/u*, the speed over the speed at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.fanno_velocity_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
1.63299316186
```

- **Method:** Closed formula of the Mach number and gamma.

### `fanno_total_pressure_ratio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

- **Call:** `out = fc.fanno_total_pressure_ratio(gamma, mach)` or `[out, err] = fc.fanno_total_pressure_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.fanno_total_pressure_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
1.6875
```

- **Method:** Closed formula of the Mach number and gamma.

### `fanno_friction_parameter`

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

- **Call:** `out = fc.fanno_friction_parameter(gamma, mach)` or `[out, err] = fc.fanno_friction_parameter(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.fanno_friction_parameter(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.304996502581
```

- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_pressure_ratio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

- **Call:** `out = fc.rayleigh_pressure_ratio(gamma, mach)` or `[out, err] = fc.rayleigh_pressure_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.rayleigh_pressure_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.363636363636
```

- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_temperature_ratio`

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

- **Call:** `out = fc.rayleigh_temperature_ratio(gamma, mach)` or `[out, err] = fc.rayleigh_temperature_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.rayleigh_temperature_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.528925619835
```

- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_density_ratio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

- **Call:** `out = fc.rayleigh_density_ratio(gamma, mach)` or `[out, err] = fc.rayleigh_density_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio rho/rho*, the density over the density at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.rayleigh_density_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.6875
```

- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_velocity_ratio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

- **Call:** `out = fc.rayleigh_velocity_ratio(gamma, mach)` or `[out, err] = fc.rayleigh_velocity_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio u/u*, the speed over the speed at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.rayleigh_velocity_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
1.45454545455
```

- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_total_temperature_ratio`

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

- **Call:** `out = fc.rayleigh_total_temperature_ratio(gamma, mach)` or `[out, err] = fc.rayleigh_total_temperature_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.rayleigh_total_temperature_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
0.793388429752
```

- **Method:** Closed formula of the Mach number and gamma.

### `rayleigh_total_pressure_ratio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

- **Call:** `out = fc.rayleigh_total_pressure_ratio(gamma, mach)` or `[out, err] = fc.rayleigh_total_pressure_ratio(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - The result is too large for the number type (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.rayleigh_total_pressure_ratio(1.4, 2.0));
```

<!-- expected output of the example -->
```text
1.50309597853
```

- **Method:** Closed formula of the Mach number and gamma.

### `normal_shock_mach_from_pressure_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

- **Call:** `out = fc.normal_shock_mach_from_pressure_ratio(gamma, ratio)` or `[out, err] = fc.normal_shock_mach_from_pressure_ratio(gamma, ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | p2/p1, the pressure after the shock over that before it. | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio below 1 gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.normal_shock_mach_from_pressure_ratio(1.4, 4.5));
```

<!-- expected output of the example -->
```text
2
```

- **Method:** Inverts the closed formula of the pressure ratio.

### `normal_shock_mach_from_density_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

- **Call:** `out = fc.normal_shock_mach_from_density_ratio(gamma, ratio)` or `[out, err] = fc.normal_shock_mach_from_density_ratio(gamma, ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | rho2/rho1, the density after the shock over that before it. | It is finite, at least 1 and below (gamma + 1) / (gamma - 1). |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio outside the range gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.normal_shock_mach_from_density_ratio(1.4, 2.667));
```

<!-- expected output of the example -->
```text
2.00022500984
```

- **Method:** Inverts the closed formula of the density ratio.

### `normal_shock_mach_from_temperature_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

- **Call:** `out = fc.normal_shock_mach_from_temperature_ratio(gamma, ratio)` or `[out, err] = fc.normal_shock_mach_from_temperature_ratio(gamma, ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | T2/T1, the temperature after the shock over that before it (absolute temperatures). | It is finite and at least 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio below 1 gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.normal_shock_mach_from_temperature_ratio(1.4, 1.687));
```

<!-- expected output of the example -->
```text
1.99938453688
```

- **Method:** Inverts the closed formula of the temperature ratio.

### `normal_shock_mach_from_total_pressure_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

- **Call:** `out = fc.normal_shock_mach_from_total_pressure_ratio(gamma, ratio)` or `[out, err] = fc.normal_shock_mach_from_total_pressure_ratio(gamma, ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | p02/p01, the stagnation pressure after the shock over that before it. | It is finite, above 0 and at most 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio of 0 or above 1 gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
  - The solver does not finish (identifier `ricemath:fluidcompressible:no_convergence`). Change the inputs. If the inputs are valid, report the case on the issues page.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.normal_shock_mach_from_total_pressure_ratio(1.4, 0.7209));
```

<!-- expected output of the example -->
```text
1.99994405674
```

- **Method:** Finds the root of the total pressure ratio formula with a bracketing solver.

### `normal_shock_mach_from_downstream_mach`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

- **Call:** `out = fc.normal_shock_mach_from_downstream_mach(gamma, mach2)` or `[out, err] = fc.normal_shock_mach_from_downstream_mach(gamma, mach2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach2` | `double` or `single`, scalar or array | none | the Mach number after the shock. | It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `gamma` or `mach2` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A `mach2` outside the interval gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.normal_shock_mach_from_downstream_mach(1.4, 0.5774));
```

<!-- expected output of the example -->
```text
1.999709344
```

- **Method:** Inverts the closed formula of the downstream Mach number.

### `fanno_mach_from_temperature_ratio`

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

- **Call:** `out = fc.fanno_mach_from_temperature_ratio(gamma, ratio)` or `[out, err] = fc.fanno_mach_from_temperature_ratio(gamma, ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | T/T*, the temperature over that at Mach 1. | It is finite, above 0 and below (gamma + 1) / 2. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number (no unit).
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio of 0 or above (gamma + 1) / 2 gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.fanno_mach_from_temperature_ratio(1.4, 0.6667));
```

<!-- expected output of the example -->
```text
1.99988750246
```

- **Method:** Inverts the closed formula of the temperature ratio.

### `fanno_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

- **Call:** `out = fc.fanno_mach_from_pressure_ratio(gamma, ratio)` or `[out, err] = fc.fanno_mach_from_pressure_ratio(gamma, ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | p/p*, the pressure over that at Mach 1. | It is finite and above 0. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number (no unit).
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio of 0 gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.fanno_mach_from_pressure_ratio(1.4, 0.4082));
```

<!-- expected output of the example -->
```text
2.0001637961
```

- **Method:** Inverts the closed formula of the pressure ratio.

### `rayleigh_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

- **Call:** `out = fc.rayleigh_mach_from_pressure_ratio(gamma, ratio)` or `[out, err] = fc.rayleigh_mach_from_pressure_ratio(gamma, ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | p/p*, the pressure over that at Mach 1. | It is finite, above 0 and below gamma + 1. |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number (no unit).
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio of 0 or at least gamma + 1 gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.rayleigh_mach_from_pressure_ratio(1.4, 0.3636));
```

<!-- expected output of the example -->
```text
2.00011786546
```

- **Method:** Inverts the closed formula of the pressure ratio.

---
## Conical shocks, shock polars, reflected shocks, vibrational gas

These eleven functions use the same call form as the functions above. Angles are in radians. A function with several results gives a numeric array with one row for each input element and one column for each result, in the order given here. The results agree with the Rust results bit for bit (`matlab/tests/test_x28.m`). Each of them also has a `single` form.

- `out = fc.conical_shock_flow_taylor_maccoll(gamma, mach, beta)`: 3 columns: cone angle (rad), surface Mach number, p_cone/p1.
- `out = fc.conical_shock_max_cone_angle_taylor_maccoll(gamma, mach)`: the largest cone angle (rad) with an attached shock.
- `out = fc.conical_shock_wave_angle_taylor_maccoll(gamma, mach, theta, branch)`: the shock wave angle (rad) for a cone angle theta; branch 0 weak, 1 strong.
- `out = fc.shock_polar_velocity(gamma, mach, beta)`: 2 columns: u/V1 and v/V1.
- `out = fc.shock_polar_pressure(gamma, mach, beta)`: 2 columns: flow deflection (rad) and p2/p1.
- `out = fc.oblique_shock_regular_reflection(gamma, mach, beta, branch)`: 6 columns: deflection (rad), intermediate Mach number, reflected wave angle (rad), wall angle (rad), downstream Mach number, p3/p1.
- `out = fc.end_wall_reflected_shock_pressure_ratio(gamma, mach)`: the pressure ratio p5/p2 after reflection from an end wall.
- `out = fc.vibrational_gamma(gamma, theta_v, temperature)`: the ratio of specific heats of a gas with vibration.
- `out = fc.vibrational_isentropic_mach(gamma, theta_v, total_temperature, temperature)`: the Mach number in isentropic flow of a gas with vibration.
- `out = fc.vibrational_isentropic_pressure_ratio(gamma, theta_v, total_temperature, temperature)`: the pressure ratio p0/p in isentropic flow of a gas with vibration.
- `out = fc.vibrational_normal_shock(gamma, theta_v, mach, temperature)`: 3 columns: pressure, density and temperature ratios across a normal shock.

The vibration temperature `theta_v` is in the unit of the temperatures. Cones at very small angles are less accurate.

---
## Pipe flow with friction

These six functions use the same call form as the functions above. The results agree with the Rust tests at the tolerance of `tests/pipe_flow.rs` (`matlab/tests/test_pipe_flow.m`). A function with several results gives a numeric array with one row for each input element and one column for each result, in the order given here. An invalid input raises the error `ricemath:fluidcompressible:invalid_input`, or the other error kinds named above.

- `out = fc.isothermal_choke_pressure_ratio(loss)`: a number: the pressure ratio p1 / p2 at the choke.
- `out = fc.isothermal_mass_flux(p1, p2, temperature, gas_constant, friction_factor, length, diameter)`: three numbers: the mass flux (kilogram per square metre per second), the outlet pressure (pascal; at a choke it is the choke pressure) and the choked flag (0 or 1).
- `out = fc.isothermal_outlet_pressure(p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter)`: a number: the outlet pressure (pascal).
- `out = fc.isothermal_inlet_pressure(p2, mass_flux, temperature, gas_constant, friction_factor, length, diameter)`: a number: the inlet pressure (pascal).
- `out = fc.adiabatic_mass_flux(gamma, p1, t1, p2, gas_constant, loss)`: six numbers: the mass flux (kilogram per square metre per second), the inlet Mach number, the outlet Mach number, the outlet temperature (kelvin), the outlet pressure (pascal) and the choked flag (0 or 1).
- `out = fc.volumetric_flow_at_reference(mass_flow, gas_constant, reference_pressure, reference_temperature)`: a number: the volume flow (cubic metre per second).

Units: pascal, kelvin, metre, joule per kilogram kelvin, kilogram per square metre per second for the mass flux, kilogram per second for the mass flow. The friction factor is the Darcy factor, and `loss` is f L / D.

## Nozzle, compressor and pipeline functions

These functions use the same call form as the functions above (`fc = ricemath.fluidcompressible`). An input is a real array, and inputs of different size broadcast to one size. A function with several results gives a numeric array with one row for each input element. The pipeline functions take the 11 fields of the C struct `rm_comp_pipeline_input` as separate inputs, then `q` when the function has it, then the formula code. An invalid input raises `ricemath:fluidcompressible:invalid_input`. The C library has no uncertain form of these functions. The results agree with the Rust tests at the tolerance of `tests/nozzle.rs`, `tests/pipeline.rs` and `tests/compression.rs` (`matlab/tests/test_nozzle_pipeline.m`).

### `nozzle_mass_flow_parameter`

**In plain words:** Gives the flow per unit area, scaled by the stagnation state, at one Mach number in a nozzle.

- **Call:** `out = fc.nozzle_mass_flow_parameter(mach, k)` or `[out, err] = fc.nozzle_mass_flow_parameter(mach, k)`
- **Inputs:**
  - `mach` (no unit): the Mach number.
  - `k` (no unit): the ratio of specific heats.
- **Result:** One number: the mass flow parameter (no unit).
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_mass_flow_parameter(0.3, 1.1);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
0.300153365
```

### `nozzle_choked_flow_parameter`

**In plain words:** Gives the largest value of the mass flow parameter, which is the value at Mach 1.

- **Call:** `out = fc.nozzle_choked_flow_parameter(k)` or `[out, err] = fc.nozzle_choked_flow_parameter(k)`
- **Inputs:**
  - `k` (no unit): the ratio of specific heats.
- **Result:** One number: the choked flow parameter (no unit).
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_choked_flow_parameter(1.1);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
0.628360248
```

### `nozzle_mass_flow`

**In plain words:** Tells you the mass flow of gas through a nozzle section of known area and Mach number.

- **Call:** `out = fc.nozzle_mass_flow(area, mach, p0, t0, k, r)` or `[out, err] = fc.nozzle_mass_flow(area, mach, p0, t0, k, r)`
- **Inputs:**
  - `area` (square metre): the flow area.
  - `mach` (no unit): the Mach number at that area.
  - `p0` (pascal): the stagnation pressure.
  - `t0` (kelvin): the stagnation temperature.
  - `k` (no unit): the ratio of specific heats.
  - `r` (J/(kg K)): the gas constant of the gas.
- **Result:** One number: the mass flow in kg/s.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_mass_flow(0.001, 1.0, 1000000.0, 300, 1.4, 287.05);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
2.33335532
```

### `nozzle_choked_mass_flow`

**In plain words:** Tells you the largest mass flow that a nozzle throat can pass, when the flow is choked.

- **Call:** `out = fc.nozzle_choked_mass_flow(throat_area, p0, t0, k, r)` or `[out, err] = fc.nozzle_choked_mass_flow(throat_area, p0, t0, k, r)`
- **Inputs:**
  - `throat_area` (square metre): the throat area.
  - `p0` (pascal): the stagnation pressure.
  - `t0` (kelvin): the stagnation temperature.
  - `k` (no unit): the ratio of specific heats.
  - `r` (J/(kg K)): the gas constant of the gas.
- **Result:** One number: the choked mass flow in kg/s.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_choked_mass_flow(0.001, 1000000.0, 300, 1.4, 287.05);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
2.33335532
```

### `nozzle_throat_area_for_mass_flow`

**In plain words:** Tells you the throat area that passes a given mass flow when the flow is choked.

- **Call:** `out = fc.nozzle_throat_area_for_mass_flow(mdot, p0, t0, k, r)` or `[out, err] = fc.nozzle_throat_area_for_mass_flow(mdot, p0, t0, k, r)`
- **Inputs:**
  - `mdot` (kg/s): the mass flow.
  - `p0` (pascal): the stagnation pressure.
  - `t0` (kelvin): the stagnation temperature.
  - `k` (no unit): the ratio of specific heats.
  - `r` (J/(kg K)): the gas constant of the gas.
- **Result:** One number: the throat area in square metres.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_throat_area_for_mass_flow(2.333355315510635, 1000000.0, 300, 1.4, 287.05);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
0.001
```

### `nozzle_critical_pressure_ratio`

**In plain words:** Gives the pressure ratio p / p0 at which the flow in a nozzle reaches Mach 1.

- **Call:** `out = fc.nozzle_critical_pressure_ratio(k)` or `[out, err] = fc.nozzle_critical_pressure_ratio(k)`
- **Inputs:**
  - `k` (no unit): the ratio of specific heats.
- **Result:** One number: the critical pressure ratio (no unit).
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_critical_pressure_ratio(1.1);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
0.584679289
```

### `nozzle_thrust_coefficient`

**In plain words:** Gives the thrust coefficient of a nozzle from its area ratio and the ambient pressure ratio.

- **Call:** `out = fc.nozzle_thrust_coefficient(area_ratio, ambient_pressure_ratio, k)` or `[out, err] = fc.nozzle_thrust_coefficient(area_ratio, ambient_pressure_ratio, k)`
- **Inputs:**
  - `area_ratio` (no unit): the exit area over the throat area.
  - `ambient_pressure_ratio` (no unit): the ambient pressure over the chamber pressure.
  - `k` (no unit): the ratio of specific heats.
- **Result:** One number: the thrust coefficient (no unit).
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_thrust_coefficient(2.0, 0.01, 1.4);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
1.4376001
```

### `nozzle_thrust`

**In plain words:** Gives the thrust from the throat area, the chamber pressure and the thrust coefficient.

- **Call:** `out = fc.nozzle_thrust(throat_area, p0, coefficient)` or `[out, err] = fc.nozzle_thrust(throat_area, p0, coefficient)`
- **Inputs:**
  - `throat_area` (square metre): the throat area.
  - `p0` (pascal): the chamber pressure.
  - `coefficient` (no unit): the thrust coefficient.
- **Result:** One number: the thrust in newtons.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_thrust(0.001, 1000000.0, 1.5);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
1500
```

### `nozzle_characteristic_velocity`

**In plain words:** Gives the characteristic velocity c* of a chamber from its temperature and gas.

- **Call:** `out = fc.nozzle_characteristic_velocity(t0, k, r)` or `[out, err] = fc.nozzle_characteristic_velocity(t0, k, r)`
- **Inputs:**
  - `t0` (kelvin): the chamber temperature.
  - `k` (no unit): the ratio of specific heats.
  - `r` (J/(kg K)): the gas constant of the gas.
- **Result:** One number: c* in m/s.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_characteristic_velocity(3000, 1.2, 400);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
1689.11714
```

### `nozzle_specific_impulse`

**In plain words:** Gives the specific impulse from the thrust coefficient and the characteristic velocity.

- **Call:** `out = fc.nozzle_specific_impulse(thrust_coefficient, characteristic_velocity)` or `[out, err] = fc.nozzle_specific_impulse(thrust_coefficient, characteristic_velocity)`
- **Inputs:**
  - `thrust_coefficient` (no unit): the thrust coefficient.
  - `characteristic_velocity` (m/s): the characteristic velocity c*.
- **Result:** One number: the specific impulse in seconds.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_specific_impulse(1.5, 1689.117138066511);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
258.36302
```

### `nozzle_discharge_mass_flow`

**In plain words:** Tells you the mass flow of a nozzle for a given back pressure, with a discharge coefficient, and says if it is choked.

- **Call:** `out = fc.nozzle_discharge_mass_flow(area, p0, t0, back_pressure, k, r, discharge_coefficient)` or `[out, err] = fc.nozzle_discharge_mass_flow(area, p0, t0, back_pressure, k, r, discharge_coefficient)`
- **Inputs:**
  - `area` (square metre): the throat area.
  - `p0` (pascal): the stagnation pressure.
  - `t0` (kelvin): the stagnation temperature.
  - `back_pressure` (pascal): the pressure after the nozzle.
  - `k` (no unit): the ratio of specific heats.
  - `r` (J/(kg K)): the gas constant of the gas.
  - `discharge_coefficient` (no unit): the discharge coefficient.
- **Result:** A list of 2 numbers: the mass flow in kg/s and the choked flag (1 or 0).
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_discharge_mass_flow(0.001, 1000000.0, 300, 800000.0, 1.4, 287.05, 0.9);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
1.7195051
```

### `nozzle_pressure_ratios`

**In plain words:** Gives three characteristic pressure ratios of a converging-diverging nozzle of a given area ratio.

- **Call:** `out = fc.nozzle_pressure_ratios(area_ratio, k)` or `[out, err] = fc.nozzle_pressure_ratios(area_ratio, k)`
- **Inputs:**
  - `area_ratio` (no unit): the exit area over the throat area.
  - `k` (no unit): the ratio of specific heats.
- **Result:** A list of 3 numbers: the pressure ratios r1, r2 and r3 (no unit), as the C header defines them.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_pressure_ratios(2.0, 1.4);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
0.937162502
```

### `nozzle_shock_location`

**In plain words:** Finds the normal shock inside the diverging part of a nozzle for a given back pressure.

- **Call:** `out = fc.nozzle_shock_location(area_ratio, back_pressure_ratio, k)` or `[out, err] = fc.nozzle_shock_location(area_ratio, back_pressure_ratio, k)`
- **Inputs:**
  - `area_ratio` (no unit): the exit area over the throat area.
  - `back_pressure_ratio` (no unit): the back pressure over the stagnation pressure.
  - `k` (no unit): the ratio of specific heats.
- **Result:** A list of 4 numbers: the Mach number before the shock, the area ratio at the shock, the exit Mach number and the total pressure ratio across the shock. It is an error when the back pressure puts no shock in the nozzle.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_shock_location(2.0, 0.6, 1.4);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
2.0471573
```

### `isothermal_work_compression`

**In plain words:** Gives the work to compress a gas at constant temperature, for one mole.

- **Call:** `out = fc.isothermal_work_compression(p1, p2, t, z)` or `[out, err] = fc.isothermal_work_compression(p1, p2, t, z)`
- **Inputs:**
  - `p1` (pascal): the inlet pressure.
  - `p2` (pascal): the outlet pressure.
  - `t` (kelvin): the gas temperature.
  - `z` (no unit): the compressibility factor.
- **Result:** One number: the work in J/mol.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.isothermal_work_compression(100000.0, 1000000.0, 300, 1);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
5743.4273
```

### `isentropic_work_compression`

**In plain words:** Gives the work to compress a gas with an isentropic efficiency, for one mole.

- **Call:** `out = fc.isentropic_work_compression(t1, k, p1, p2, z, eta)` or `[out, err] = fc.isentropic_work_compression(t1, k, p1, p2, z, eta)`
- **Inputs:**
  - `t1` (kelvin): the inlet temperature.
  - `k` (no unit): the ratio of specific heats.
  - `p1` (pascal): the inlet pressure.
  - `p2` (pascal): the outlet pressure.
  - `z` (no unit): the compressibility factor.
  - `eta` (no unit): the isentropic efficiency, above 0 and not above 1.
- **Result:** One number: the work in J/mol.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.isentropic_work_compression(300, 1.4, 100000.0, 1000000.0, 1, 0.78);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
10416.877
```

### `isentropic_t_rise_compression`

**In plain words:** Gives the rise of the gas temperature in a compressor with an isentropic efficiency.

- **Call:** `out = fc.isentropic_t_rise_compression(t1, p1, p2, k, eta)` or `[out, err] = fc.isentropic_t_rise_compression(t1, p1, p2, k, eta)`
- **Inputs:**
  - `t1` (kelvin): the inlet temperature.
  - `p1` (pascal): the inlet pressure.
  - `p2` (pascal): the outlet pressure.
  - `k` (no unit): the ratio of specific heats.
  - `eta` (no unit): the isentropic efficiency, above 0 and not above 1.
- **Result:** One number: the temperature rise in kelvin.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.isentropic_t_rise_compression(286.8, 54050, 432400, 1.4, 0.78);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
585.162941
```

### `polytropic_exponent`

**In plain words:** Gives the polytropic exponent n of a compression from the polytropic efficiency.

- **Call:** `out = fc.polytropic_exponent(k, eta_p)` or `[out, err] = fc.polytropic_exponent(k, eta_p)`
- **Inputs:**
  - `k` (no unit): the ratio of specific heats.
  - `eta_p` (no unit): the polytropic efficiency.
- **Result:** One number: the exponent n (no unit).
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.polytropic_exponent(1.4, 0.78);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
1.57803468
```

### `polytropic_efficiency_from_exponent`

**In plain words:** Gives the polytropic efficiency from the polytropic exponent.

- **Call:** `out = fc.polytropic_efficiency_from_exponent(k, n)` or `[out, err] = fc.polytropic_efficiency_from_exponent(k, n)`
- **Inputs:**
  - `k` (no unit): the ratio of specific heats.
  - `n` (no unit): the polytropic exponent.
- **Result:** One number: the polytropic efficiency (no unit).
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.polytropic_efficiency_from_exponent(1.4, 1.578034682080925);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
0.78
```

### `isentropic_efficiency_from_polytropic`

**In plain words:** Converts a polytropic efficiency to an isentropic efficiency for a given pressure ratio.

- **Call:** `out = fc.isentropic_efficiency_from_polytropic(pressure_ratio, k, eta_p)` or `[out, err] = fc.isentropic_efficiency_from_polytropic(pressure_ratio, k, eta_p)`
- **Inputs:**
  - `pressure_ratio` (no unit): the outlet pressure over the inlet pressure.
  - `k` (no unit): the ratio of specific heats.
  - `eta_p` (no unit): the polytropic efficiency.
- **Result:** One number: the isentropic efficiency (no unit).
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.isentropic_efficiency_from_polytropic(10, 1.4, 0.78);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
0.702761419
```

### `polytropic_efficiency_from_isentropic`

**In plain words:** Converts an isentropic efficiency to a polytropic efficiency for a given pressure ratio.

- **Call:** `out = fc.polytropic_efficiency_from_isentropic(pressure_ratio, k, eta_s)` or `[out, err] = fc.polytropic_efficiency_from_isentropic(pressure_ratio, k, eta_s)`
- **Inputs:**
  - `pressure_ratio` (no unit): the outlet pressure over the inlet pressure.
  - `k` (no unit): the ratio of specific heats.
  - `eta_s` (no unit): the isentropic efficiency.
- **Result:** One number: the polytropic efficiency (no unit).
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.polytropic_efficiency_from_isentropic(10, 1.4, 0.702761419126386);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
0.78
```

### `compression_power`

**In plain words:** Gives the power of a compressor from the work for one mole and the molar flow.

- **Call:** `out = fc.compression_power(work_per_mol, molar_flow)` or `[out, err] = fc.compression_power(work_per_mol, molar_flow)`
- **Inputs:**
  - `work_per_mol` (J/mol): the work for one mole.
  - `molar_flow` (mol/s): the molar flow.
- **Result:** One number: the power in watts.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.compression_power(5000, 3);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
15000
```

### `compression_power_mass`

**In plain words:** Gives the power of a compressor from the work for one mole, the molar mass and the mass flow.

- **Call:** `out = fc.compression_power_mass(work_per_mol, molar_mass, mass_flow)` or `[out, err] = fc.compression_power_mass(work_per_mol, molar_mass, mass_flow)`
- **Inputs:**
  - `work_per_mol` (J/mol): the work for one mole.
  - `molar_mass` (kg/mol): the molar mass of the gas.
  - `mass_flow` (kg/s): the mass flow.
- **Result:** One number: the power in watts.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.compression_power_mass(5000, 0.016, 2);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
625000
```

### `nozzle_regime`

**In plain words:** Tells in which flow state a converging-diverging nozzle works.

- **Call:** `out = fc.nozzle_regime(area_ratio, back_pressure_ratio, k)` or `[out, err] = fc.nozzle_regime(area_ratio, back_pressure_ratio, k)`
- **Inputs:**
  - `area_ratio` (no unit): the exit area over the throat area.
  - `back_pressure_ratio` (no unit): the back pressure over the stagnation pressure.
  - `k` (no unit): the ratio of specific heats.
- **Result:** One integer code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.nozzle_regime(2.0, 0.6, 1.4);
fprintf('%d\n', out(1));
```

<!-- expected output of the example -->
```text
1
```

### `pipeline_flow`

**In plain words:** Gives the gas flow of a pipeline from the pressures at its two ends, for one pipeline formula.

- **Call:** `out = fc.pipeline_flow(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, formula)` or `[out, err] = fc.pipeline_flow(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, formula)`
- **Inputs:**
  - `sg` (no unit): the gas specific gravity.
  - `t_avg` (K): the average gas temperature.
  - `length` (m): the pipe length.
  - `diameter` (m): the pipe inner diameter.
  - `p1` (Pa): the inlet pressure.
  - `p2` (Pa): the outlet pressure.
  - `z_avg` (no unit): the average compressibility factor.
  - `efficiency` (no unit): the pipeline efficiency.
  - `viscosity` (Pa s): the gas viscosity.
  - `t_std` (K): the standard temperature.
  - `p_std` (Pa): the standard pressure.
  - `formula` (no unit): the formula code, scalar: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT.
- **Result:** One number: the volume flow at the standard state in m^3/s.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.pipeline_flow(0.693, 277.15, 160000.0, 0.34, 9000000.0, 2000000.0, 1.0, 1.0, 1e-05, 288.7, 101325.0, 0);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
34.8666199
```

### `pipeline_flow_all`

**In plain words:** Gives the gas flow of a pipeline for all eight pipeline formulas.

- **Call:** `out = fc.pipeline_flow_all(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std)` or `[out, err] = fc.pipeline_flow_all(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std)`
- **Inputs:**
  - `sg` (no unit): the gas specific gravity.
  - `t_avg` (K): the average gas temperature.
  - `length` (m): the pipe length.
  - `diameter` (m): the pipe inner diameter.
  - `p1` (Pa): the inlet pressure.
  - `p2` (Pa): the outlet pressure.
  - `z_avg` (no unit): the average compressibility factor.
  - `efficiency` (no unit): the pipeline efficiency.
  - `viscosity` (Pa s): the gas viscosity.
  - `t_std` (K): the standard temperature.
  - `p_std` (Pa): the standard pressure.
- **Result:** A list of 8 numbers: the flows in the order of the formula codes.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.pipeline_flow_all(0.693, 277.15, 160000.0, 0.34, 9000000.0, 2000000.0, 1.0, 1.0, 1e-05, 288.7, 101325.0);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
34.8666199
```

### `pipeline_inlet_pressure`

**In plain words:** Gives the inlet pressure that a pipeline needs for a given flow, for one pipeline formula.

- **Call:** `out = fc.pipeline_inlet_pressure(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q, formula)` or `[out, err] = fc.pipeline_inlet_pressure(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q, formula)`
- **Inputs:**
  - `sg` (no unit): the gas specific gravity.
  - `t_avg` (K): the average gas temperature.
  - `length` (m): the pipe length.
  - `diameter` (m): the pipe inner diameter.
  - `p1` (Pa): the inlet pressure.
  - `p2` (Pa): the outlet pressure.
  - `z_avg` (no unit): the average compressibility factor.
  - `efficiency` (no unit): the pipeline efficiency.
  - `viscosity` (Pa s): the gas viscosity.
  - `t_std` (K): the standard temperature.
  - `p_std` (Pa): the standard pressure.
  - `q` (m^3/s): the volume flow at the standard state.
  - `formula` (no unit): the formula code, scalar: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT.
- **Result:** One number: the inlet pressure in pascals.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.pipeline_inlet_pressure(0.693, 277.15, 160000.0, 0.34, 9000000.0, 2000000.0, 1.0, 1.0, 1e-05, 288.7, 101325.0, 30.0, 0);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
7810574.71
```

### `pipeline_outlet_pressure`

**In plain words:** Gives the outlet pressure of a pipeline for a given flow, for one pipeline formula.

- **Call:** `out = fc.pipeline_outlet_pressure(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q, formula)` or `[out, err] = fc.pipeline_outlet_pressure(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q, formula)`
- **Inputs:**
  - `sg` (no unit): the gas specific gravity.
  - `t_avg` (K): the average gas temperature.
  - `length` (m): the pipe length.
  - `diameter` (m): the pipe inner diameter.
  - `p1` (Pa): the inlet pressure.
  - `p2` (Pa): the outlet pressure.
  - `z_avg` (no unit): the average compressibility factor.
  - `efficiency` (no unit): the pipeline efficiency.
  - `viscosity` (Pa s): the gas viscosity.
  - `t_std` (K): the standard temperature.
  - `p_std` (Pa): the standard pressure.
  - `q` (m^3/s): the volume flow at the standard state.
  - `formula` (no unit): the formula code, scalar: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT.
- **Result:** One number: the outlet pressure in pascals.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.pipeline_outlet_pressure(0.693, 277.15, 160000.0, 0.34, 9000000.0, 2000000.0, 1.0, 1.0, 1e-05, 288.7, 101325.0, 30.0, 0);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
4898461.25
```

### `pipeline_length`

**In plain words:** Gives the pipeline length that passes a given flow, for one pipeline formula.

- **Call:** `out = fc.pipeline_length(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q, formula)` or `[out, err] = fc.pipeline_length(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q, formula)`
- **Inputs:**
  - `sg` (no unit): the gas specific gravity.
  - `t_avg` (K): the average gas temperature.
  - `length` (m): the pipe length.
  - `diameter` (m): the pipe inner diameter.
  - `p1` (Pa): the inlet pressure.
  - `p2` (Pa): the outlet pressure.
  - `z_avg` (no unit): the average compressibility factor.
  - `efficiency` (no unit): the pipeline efficiency.
  - `viscosity` (Pa s): the gas viscosity.
  - `t_std` (K): the standard temperature.
  - `p_std` (Pa): the standard pressure.
  - `q` (m^3/s): the volume flow at the standard state.
  - `formula` (no unit): the formula code, scalar: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT.
- **Result:** One number: the length in metres.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.pipeline_length(0.693, 277.15, 160000.0, 0.34, 9000000.0, 2000000.0, 1.0, 1.0, 1e-05, 288.7, 101325.0, 30.0, 0);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
216121.099
```

### `pipeline_diameter`

**In plain words:** Gives the pipe diameter that passes a given flow, for one pipeline formula.

- **Call:** `out = fc.pipeline_diameter(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q, formula)` or `[out, err] = fc.pipeline_diameter(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q, formula)`
- **Inputs:**
  - `sg` (no unit): the gas specific gravity.
  - `t_avg` (K): the average gas temperature.
  - `length` (m): the pipe length.
  - `diameter` (m): the pipe inner diameter.
  - `p1` (Pa): the inlet pressure.
  - `p2` (Pa): the outlet pressure.
  - `z_avg` (no unit): the average compressibility factor.
  - `efficiency` (no unit): the pipeline efficiency.
  - `viscosity` (Pa s): the gas viscosity.
  - `t_std` (K): the standard temperature.
  - `p_std` (Pa): the standard pressure.
  - `q` (m^3/s): the volume flow at the standard state.
  - `formula` (no unit): the formula code, scalar: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT.
- **Result:** One number: the diameter in metres.
- **Example:** the call and the first number of its result:

```matlab
out = ricemath.fluidcompressible.pipeline_diameter(0.693, 277.15, 160000.0, 0.34, 9000000.0, 2000000.0, 1.0, 1.0, 1e-05, 288.7, 101325.0, 30.0, 0);
fprintf('%.9g\n', out(1));
```

<!-- expected output of the example -->
```text
0.321365132
```

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `fanno_mach_from_friction_parameter`

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `out = fc.fanno_mach_from_friction_parameter(gamma, value, regime)` or `[out, err] = fc.fanno_mach_from_friction_parameter(gamma, value, regime)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `value` | `double` or `single`, scalar or array | none | the friction parameter. On the supersonic branch it is below a finite limit that depends on gamma. | It is finite and at least 0. |
| `regime` | `double` scalar | none | Chooses one of two answers: 0 is the subsonic answer, 1 is the supersonic answer. | 0 or 1 |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `gamma` or the input value is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A supersonic value at or above the limit gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
  - The solver does not finish (identifier `ricemath:fluidcompressible:no_convergence`). Change the inputs. If the inputs are valid, report the case on the issues page.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.fanno_mach_from_friction_parameter(1.4, 0.305, 1));
```

<!-- expected output of the example -->
```text
2.00001175137
```

- **Method:** Finds the root of the friction parameter formula with a bracketing solver.

### `fanno_mach_from_total_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `out = fc.fanno_mach_from_total_pressure_ratio(gamma, ratio, regime)` or `[out, err] = fc.fanno_mach_from_total_pressure_ratio(gamma, ratio, regime)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | p0/p0*, the stagnation pressure over that at Mach 1. | It is finite and at least 1. |
| `regime` | `double` scalar | none | Chooses one of two answers: 0 is the subsonic answer, 1 is the supersonic answer. | 0 or 1 |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio below 1 gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
  - The solver does not finish (identifier `ricemath:fluidcompressible:no_convergence`). Change the inputs. If the inputs are valid, report the case on the issues page.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.fanno_mach_from_total_pressure_ratio(1.4, 1.688, 1));
```

<!-- expected output of the example -->
```text
2.00035547833
```

- **Method:** Finds the root of the total pressure formula with a bracketing solver.

### `rayleigh_mach_from_total_temperature_ratio`

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `out = fc.rayleigh_mach_from_total_temperature_ratio(gamma, ratio, regime)` or `[out, err] = fc.rayleigh_mach_from_total_temperature_ratio(gamma, ratio, regime)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | T0/T0*, the stagnation temperature over that at Mach 1. The branch gives the upper limit. | It is finite and at least 0. |
| `regime` | `double` scalar | none | Chooses one of two answers: 0 is the subsonic answer, 1 is the supersonic answer. | 0 or 1 |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio outside the range of the branch gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
  - The solver does not finish (identifier `ricemath:fluidcompressible:no_convergence`). Change the inputs. If the inputs are valid, report the case on the issues page.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.rayleigh_mach_from_total_temperature_ratio(1.4, 0.7934, 1));
```

<!-- expected output of the example -->
```text
1.99994225119
```

- **Method:** Finds the root of the total temperature formula with a bracketing solver.

### `rayleigh_mach_from_total_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `out = fc.rayleigh_mach_from_total_pressure_ratio(gamma, ratio, regime)` or `[out, err] = fc.rayleigh_mach_from_total_pressure_ratio(gamma, ratio, regime)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `ratio` | `double` or `single`, scalar or array | none | p0/p0*, the stagnation pressure over that at Mach 1. The branch gives the range. | It is finite and at least 0. |
| `regime` | `double` scalar | none | Chooses one of two answers: 0 is the subsonic answer, 1 is the supersonic answer. | 0 or 1 |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). A ratio outside the range of the branch gives `ricemath:fluidcompressible:no_value`. Give values inside the limits of the Inputs table. Change the inputs. No answer exists for them, or it is too large for the number type.
  - The solver does not finish (identifier `ricemath:fluidcompressible:no_convergence`). Change the inputs. If the inputs are valid, report the case on the issues page.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.rayleigh_mach_from_total_pressure_ratio(1.4, 1.503, 1));
```

<!-- expected output of the example -->
```text
1.99990968727
```

- **Method:** Finds the root of the total pressure formula with a bracketing solver.

### `oblique_shock_wave_angle`

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

- **Call:** `out = fc.oblique_shock_wave_angle(gamma, mach, theta, branch)` or `[out, err] = fc.oblique_shock_wave_angle(gamma, mach, theta, branch)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single`, scalar or array | none | the ratio of specific heats of the gas. Air is about 1.4. | It is finite and greater than 1. |
| `mach` | `double` or `single`, scalar or array | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
| `theta` | `double` or `single`, scalar or array | radian | the angle by which the flow turns. | It is finite and at least 0. |
| `branch` | `double` scalar | none | Chooses one of two answers: 0 is the weak answer, 1 is the strong answer. | 0 or 1 |

- **Result:** `out` is a `double` array, or a `single` array when an input is `single`. It has the size of the broadcast inputs. The shock angle (radian) of the branch that you chose.
- **Errors:**
  - `gamma`, `mach` or `theta` is outside its allowed range (identifier `ricemath:fluidcompressible:invalid_input`). Give values inside the limits of the Inputs table.
  - `theta` is above the largest turn, so the shock is detached (identifier `ricemath:fluidcompressible:no_value`). Change the inputs. No answer exists for them, or it is too large for the number type.
  - The solver does not finish (identifier `ricemath:fluidcompressible:no_convergence`). Change the inputs. If the inputs are valid, report the case on the issues page.
- **Example:** the call and its printed result:

```matlab
fprintf('%.12g\n', ricemath.fluidcompressible.oblique_shock_wave_angle(1.4, 2.0, 0.2, 0));
```

<!-- expected output of the example -->
```text
0.714650878526
```

- **Method:** Finds the root of the turn formula with a bracketing solver on the chosen branch.

### `version`

- **In plain words:** Tells you which version of the library you use.
- **Call:** `out = fc.version()`
- **Inputs:** none.
- **Result:** `out` is the version text (a character array).
- **Errors:** none.
- **Example:**

```matlab
disp(ricemath.fluidcompressible.version());
```

<!-- expected output of the example -->
```text
0.1.2
```

- **Method:** Returns the version text of the C library.

## Measured inputs

A worked example in each language is in the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Each function can also take a measured input in place of a number. Write a scalar struct with the fields `value` and `std_dev` where the number goes. Other arguments keep their order and their meaning. A plain number is exact. The call gives a struct with the fields `value`, `std_dev`, `gradient` and `unavailable`. The gradient has one number for each real input, in argument order.

Plain call:

```matlab
ratio = ricemath.fluidcompressible.isentropic_pressure_ratio(1.4, 2);
fprintf('%.6f\n', ratio);
```

<!-- expected output of the plain call -->
```text
7.824449
```

Equivalent measured call:

```matlab
r = ricemath.fluidcompressible.isentropic_pressure_ratio( ...
    struct('value', 1.4, 'std_dev', 0.002), ...
    struct('value', 2, 'std_dev', 0.02));
fprintf('%.6f %.6f\n', r.value, r.std_dev);
fprintf('%.6f %.6f\n', r.gradient);
```

<!-- expected output of the measured call -->
```text
7.824449 0.243451
1.683995 12.171365
```

Plain calls do not change. The package looks for a struct only after it finds an input that is not a number. The inputs are independent, and a temperature deviation is a difference in the unit of the input.

To combine inputs that are correlated, use the gradient with your own correlation. For two inputs with deviations `sa` and `sb` and correlation `rho`, the variance is `(g(1)*sa)^2 + (g(2)*sb)^2 + 2*rho*g(1)*g(2)*sa*sb`.

```matlab
r = ricemath.fluidcompressible.isentropic_pressure_ratio( ...
    struct('value', 1.4, 'std_dev', 0.002), ...
    struct('value', 2, 'std_dev', 0.02));
g = r.gradient;
sa = 0.002;
sb = 0.02;
rho = 0.5;
variance = (g(1) * sa)^2 + (g(2) * sb)^2 + 2 * rho * g(1) * g(2) * sa * sb;
fprintf('%.6f\n', sqrt(variance));
```

<!-- expected output of the correlated variance -->
```text
0.245129
```

An array of structs is an error: pass one scalar struct for each input. A negative, infinite or NaN `std_dev` throws `ricemath:fluidcompressible:bad_std_dev` and the message names `std_dev`. When an input is within two deviations of its limit, or of a seam, the call returns the full result and gives a warning with the identifier `ricemath:fluidcompressible:near_limit` that names the input. When a seam gives a jump, the affected output is `NaN`, its reason is in `unavailable`, and a call with no available output throws `ricemath:fluidcompressible:unavailable`. Functions with more than one output do not take measured inputs.

A RiceMath Uncertain handle that is stored in a plain `double` cannot be recognized. The package sees only a number and treats it as exact. Pass a struct with `value` and `std_dev` instead.

## Errors

A C error has a kind. The error identifier is `ricemath:fluidcompressible:<kind>`. The kinds are:

- `invalid_input`: an input is NaN, infinite or outside its limits. Correct the input.
- `no_value`: the inputs are valid, but no finite answer exists. Examples are a ratio that the flow cannot reach, a detached oblique shock and an overflow of the number type.
- `no_convergence`: an inverse solver did not finish. Change the inputs.
- `null_pointer`, `panic` and `unknown_error`: faults that a user should not see. Report them on the issues page.

To catch an error, use `try` and `catch`, and read `caught.identifier`. Or use the two-output call and test `isempty(err)`. For an array input, the first failing element stops the call. No partial array comes back.

The error struct `err` has these fields:

- `status`: the encoded code, a `double` scalar. For example, an invalid `gamma` gives 257.
- `kind_name`: the kind, for example `invalid_input`.
- `position`: the zero-based position of the argument, or -1.
- `field`: the name of the input in the library.
- `reason`: the reason text. `message`: the full message text.
- `set`: bits that tell which detail fields are present.
- `expected`, `found` and `index` (`uint64`): present when bits 1, 2 and 4 of `set` are set.
- `expected_value` and `found_value` (`double`): present when bits 8 and 16 of `set` are set.

A call with a wrong type, for example an integer or complex array, throws `ricemath:fluidcompressible:invalid_argument` in both call forms. Arrays of sizes that cannot broadcast raise the shape error of MATLAB or Octave. The text of that error differs between the two programs.

**What differs between MATLAB and Octave:**

- Build: MATLAB uses `mex` with `-R2018a`. Octave uses `mkoctfile --mex`.
- Octave can install the package with `pkg`. MATLAB has no package builder here.
- MATLAB has `import ricemath.fluidcompressible.*`. Octave needs the full name.
- The text of host errors, for example the shape error, is not the same.
- The tests of this repository run in Octave only. The code style check `checkcode` of MATLAB is a manual step of the owner.

## Number types

- Inputs are real `double` or `single` arrays. Any `single` input makes the call run in single precision and the result is `single`. Without a `single` input, the result is `double`.
- `single` inputs are rounded to single precision before the call. In every function section above, the same call works with `single` inputs.
- `regime` and `branch` are `double` scalars with the value 0 or 1.
- Integer arrays and complex arrays are errors.

## Accuracy

The library does its arithmetic in Rust through the C library. The tests of this repository compare the results with reference values computed at 70 digits (with the `mpmath` program), and with `numpy` and `scipy` where they have the function. They cover 50 functions with 6,653 `double` rows and 6,609 `single` rows. Some of the rows expect an error.

The largest difference is 127.9 times the size that the tests accept as one step of the number type, for `double`, and 51.93 times for `single`. The [validation report](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/validation-report.json) lists the value for each function. The tests of Octave replay every row and compare the bits, the status and the details with the Rust result.

There is no comparison with the printed tables of NACA Report 1135 or with another gas-dynamics package.

The batch functions and `batch_kernel` are in the Rust library only.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, isentropic_temperature_ratio_u, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_u, isentropic_pressure_ratio_propagate, isentropic_density_ratio_u, isentropic_density_ratio_propagate, isentropic_area_ratio_u, isentropic_area_ratio_propagate, fanno_temperature_ratio_u, fanno_temperature_ratio_propagate, fanno_pressure_ratio_u, fanno_pressure_ratio_propagate, fanno_density_ratio_u, fanno_density_ratio_propagate, fanno_velocity_ratio_u, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_u, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_u, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_u, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_u, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_u, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_u, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_u, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_propagate, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate, normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_propagate, oblique_shock_deflection_u, oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u, rayleigh_pressure_ratio_u, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_u, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_u, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_u, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_u, prandtl_meyer_mach_propagate, expansion_fan_mach_u, expansion_fan_mach_propagate, mach_angle_u, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_u, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_u, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_u, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_u, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_u, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_u, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/CHANGELOG.md).

### Unreleased

- MATLAB and Octave: the bindings are in this repository. They give all 50 functions and `version` through one MEX file. Build them from a checkout, as the Install section shows. There is no File Exchange or Octave package release yet. See the [C API page](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) for the number ranges of the C library.

### 0.1.0 for Rust (2026-12-08)

- The 50 functions of the library work for `f32` and `f64`. The MATLAB and Octave functions use the same formulas.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-fluid-compressible/issues).

## Technical notes

### Status

The bindings in `matlab/` cover all 50 C numerical functions and a version query through one MEX gateway. See [the C API](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) for domains, status encoding and error details.

### Octave package

To build and install a local Octave package in the same session:

```matlab
addpath(fullfile(root, 'matlab', 'pkg'));
archive = build_pkg(tempname(), which('ricemath_fluidcompressible_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidcompressible');
```

`build_pkg(out_dir, mex_file)` returns the archive path and stages only under an external `out_dir`, leaving only the
archive. It includes the source helper, generated namespace, MEX, DESCRIPTION, INDEX, and both licences (MIT also as
COPYING). Its version must match Cargo.toml. The binary package requires the build platform and Octave ABI. Installation
above uses the normal local prefix; the test uses a temporary prefix and package list, then removes both through
`onCleanup`.

### Build notes for MATLAB

Build with MATLAB's own `mex`; compiler and system library options depend on the platform. The gate has no MATLAB licence. `checkcode` is an owner step (D54). The package builder is Octave-only.

### C exports and API table

In the table, `fc` abbreviates `ricemath.fluidcompressible`; it is not an alias. Each numerical row also has an `_f32` C
export. The gateway handles output/detail pointers; results are numeric arrays `out`. Mach, gamma, and ratios are
dimensionless; angles are radians. Real floating arrays broadcast by singleton expansion. Any `single` input selects f32
and `single` output; otherwise output is `double`. Integer and complex arrays are rejected. Scalar double integer codes
`regime` and `branch` select 0 (subsonic/weak) or 1 (supersonic/strong). See [the function index](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md#function-index) and [specifications](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/spec/) for domains.

| C export (also `_f32`) | MATLAB call | Arguments in order | Result fields / value |
|---|---|---|---|
| `rm_comp_isentropic_temperature_ratio` | `fc.isentropic_temperature_ratio(gamma, mach)` | `gamma, mach` | `out`: T0/T (1) |
| `rm_comp_isentropic_pressure_ratio` | `fc.isentropic_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p0/p (1) |
| `rm_comp_isentropic_density_ratio` | `fc.isentropic_density_ratio(gamma, mach)` | `gamma, mach` | `out`: rho0/rho (1) |
| `rm_comp_isentropic_area_ratio` | `fc.isentropic_area_ratio(gamma, mach)` | `gamma, mach` | `out`: A/A* (1) |
| `rm_comp_isentropic_mach_from_temperature_ratio` | `fc.isentropic_mach_from_temperature_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Mach from T0/T (1) |
| `rm_comp_isentropic_mach_from_pressure_ratio` | `fc.isentropic_mach_from_pressure_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Mach from p0/p (1) |
| `rm_comp_isentropic_mach_from_density_ratio` | `fc.isentropic_mach_from_density_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Mach from rho0/rho (1) |
| `rm_comp_isentropic_mach_from_area_ratio` | `fc.isentropic_mach_from_area_ratio(gamma, ratio, regime)` | `gamma, ratio, regime` | `out`: Mach from A/A* (1) |
| `rm_comp_normal_shock_mach` | `fc.normal_shock_mach(gamma, mach)` | `gamma, mach` | `out`: Downstream Mach M2 (1) |
| `rm_comp_normal_shock_pressure_ratio` | `fc.normal_shock_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p2/p1 (1) |
| `rm_comp_normal_shock_density_ratio` | `fc.normal_shock_density_ratio(gamma, mach)` | `gamma, mach` | `out`: rho2/rho1 (1) |
| `rm_comp_normal_shock_temperature_ratio` | `fc.normal_shock_temperature_ratio(gamma, mach)` | `gamma, mach` | `out`: T2/T1 (1) |
| `rm_comp_normal_shock_total_pressure_ratio` | `fc.normal_shock_total_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p02/p01 (1) |
| `rm_comp_normal_shock_pitot_ratio` | `fc.normal_shock_pitot_ratio(gamma, mach)` | `gamma, mach` | `out`: p02/p1 (Pitot ratio) (1) |
| `rm_comp_oblique_shock_deflection` | `fc.oblique_shock_deflection(gamma, mach, beta)` | `gamma, mach, beta` | `out`: Deflection theta from beta (rad) |
| `rm_comp_oblique_shock_downstream_mach` | `fc.oblique_shock_downstream_mach(gamma, mach, beta)` | `gamma, mach, beta` | `out`: Downstream Mach from beta (1) |
| `rm_comp_oblique_shock_max_deflection` | `fc.oblique_shock_max_deflection(gamma, mach)` | `gamma, mach` | `out`: Maximum deflection theta (rad) |
| `rm_comp_oblique_shock_max_deflection_wave_angle` | `fc.oblique_shock_max_deflection_wave_angle(gamma, mach)` | `gamma, mach` | `out`: Wave angle at maximum deflection (rad) |
| `rm_comp_oblique_shock_sonic_wave_angle` | `fc.oblique_shock_sonic_wave_angle(gamma, mach)` | `gamma, mach` | `out`: Wave angle at M2 = 1 (rad) |
| `rm_comp_oblique_shock_sonic_deflection` | `fc.oblique_shock_sonic_deflection(gamma, mach)` | `gamma, mach` | `out`: Deflection at M2 = 1 (rad) |
| `rm_comp_prandtl_meyer_angle` | `fc.prandtl_meyer_angle(gamma, mach)` | `gamma, mach` | `out`: Prandtl-Meyer angle nu(M) (rad) |
| `rm_comp_prandtl_meyer_max_angle` | `fc.prandtl_meyer_max_angle(gamma)` | `gamma` | `out`: Maximum nu as Mach tends to infinity (rad) |
| `rm_comp_prandtl_meyer_mach` | `fc.prandtl_meyer_mach(gamma, nu)` | `gamma, nu` | `out`: Mach from nu (1) |
| `rm_comp_expansion_fan_mach` | `fc.expansion_fan_mach(gamma, mach, turn)` | `gamma, mach, turn` | `out`: Mach after an expansion turn (1) |
| `rm_comp_mach_angle` | `fc.mach_angle(mach)` | `mach` | `out`: Mach angle (rad) |
| `rm_comp_fanno_temperature_ratio` | `fc.fanno_temperature_ratio(gamma, mach)` | `gamma, mach` | `out`: T/T* (1) |
| `rm_comp_fanno_pressure_ratio` | `fc.fanno_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p/p* (1) |
| `rm_comp_fanno_density_ratio` | `fc.fanno_density_ratio(gamma, mach)` | `gamma, mach` | `out`: rho/rho* (1) |
| `rm_comp_fanno_velocity_ratio` | `fc.fanno_velocity_ratio(gamma, mach)` | `gamma, mach` | `out`: V/V* (1) |
| `rm_comp_fanno_total_pressure_ratio` | `fc.fanno_total_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p0/p0* (1) |
| `rm_comp_fanno_friction_parameter` | `fc.fanno_friction_parameter(gamma, mach)` | `gamma, mach` | `out`: 4 f L* / D (Fanning factor f) (1) |
| `rm_comp_rayleigh_pressure_ratio` | `fc.rayleigh_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p/p* (1) |
| `rm_comp_rayleigh_temperature_ratio` | `fc.rayleigh_temperature_ratio(gamma, mach)` | `gamma, mach` | `out`: T/T* (1) |
| `rm_comp_rayleigh_density_ratio` | `fc.rayleigh_density_ratio(gamma, mach)` | `gamma, mach` | `out`: rho/rho* (1) |
| `rm_comp_rayleigh_velocity_ratio` | `fc.rayleigh_velocity_ratio(gamma, mach)` | `gamma, mach` | `out`: V/V* (1) |
| `rm_comp_rayleigh_total_temperature_ratio` | `fc.rayleigh_total_temperature_ratio(gamma, mach)` | `gamma, mach` | `out`: T0/T0* (1) |
| `rm_comp_rayleigh_total_pressure_ratio` | `fc.rayleigh_total_pressure_ratio(gamma, mach)` | `gamma, mach` | `out`: p0/p0* (1) |
| `rm_comp_normal_shock_mach_from_pressure_ratio` | `fc.normal_shock_mach_from_pressure_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Upstream Mach from p2/p1 (1) |
| `rm_comp_normal_shock_mach_from_density_ratio` | `fc.normal_shock_mach_from_density_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Upstream Mach from rho2/rho1 (1) |
| `rm_comp_normal_shock_mach_from_temperature_ratio` | `fc.normal_shock_mach_from_temperature_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Upstream Mach from T2/T1 (1) |
| `rm_comp_normal_shock_mach_from_total_pressure_ratio` | `fc.normal_shock_mach_from_total_pressure_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Upstream Mach from p02/p01 (1) |
| `rm_comp_normal_shock_mach_from_downstream_mach` | `fc.normal_shock_mach_from_downstream_mach(gamma, mach2)` | `gamma, mach2` | `out`: Upstream Mach from M2 (1) |
| `rm_comp_fanno_mach_from_temperature_ratio` | `fc.fanno_mach_from_temperature_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Mach from T/T* (1) |
| `rm_comp_fanno_mach_from_pressure_ratio` | `fc.fanno_mach_from_pressure_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Mach from p/p* (1) |
| `rm_comp_rayleigh_mach_from_pressure_ratio` | `fc.rayleigh_mach_from_pressure_ratio(gamma, ratio)` | `gamma, ratio` | `out`: Mach from p/p* (1) |
| `rm_comp_fanno_mach_from_friction_parameter` | `fc.fanno_mach_from_friction_parameter(gamma, value, regime)` | `gamma, value, regime` | `out`: Mach from 4 f L* / D (1) |
| `rm_comp_fanno_mach_from_total_pressure_ratio` | `fc.fanno_mach_from_total_pressure_ratio(gamma, ratio, regime)` | `gamma, ratio, regime` | `out`: Mach from p0/p0* (1) |
| `rm_comp_rayleigh_mach_from_total_temperature_ratio` | `fc.rayleigh_mach_from_total_temperature_ratio(gamma, ratio, regime)` | `gamma, ratio, regime` | `out`: Mach from T0/T0* (1) |
| `rm_comp_rayleigh_mach_from_total_pressure_ratio` | `fc.rayleigh_mach_from_total_pressure_ratio(gamma, ratio, regime)` | `gamma, ratio, regime` | `out`: Mach from p0/p0* (1) |
| `rm_comp_oblique_shock_wave_angle` | `fc.oblique_shock_wave_angle(gamma, mach, theta, branch)` | `gamma, mach, theta, branch` | `out`: Wave angle beta from theta (weak or strong) (rad) |
| `rm_comp_version` (no f32 partner) | `fc.version()` | none | version text |

C helpers `rm_comp_status_name`, `rm_comp_error_kind`, and `rm_comp_error_kind_name` have no MATLAB functions; the error
struct provides their decoded information.

There are two numerical output forms:

- `out = ricemath.fluidcompressible.<function>(...)` raises a C error as
  `ricemath:fluidcompressible:<kind>` with the core reason text.
- `[out, err] = ricemath.fluidcompressible.<function>(...)` returns `err = []`
  on success. A C error gives `out = []` and a scalar error struct. For an array,
  the first failing element aborts the call; no partial numeric array is returned.

Error fields are `status` (encoded code), `kind_name`, `position` (zero-based C argument, or -1), `field` (core input
name), `reason`, `message`, and `set` (detail presence bits). Optional `expected`, `found`, and `index` are `uint64`
fields, present when bits 1, 2, and 4 are set. Optional `expected_value` and `found_value` are double fields, present
when bits 8 and 16 are set. Status, position, and set are double scalars. Kinds are `invalid_input`, `no_value`,
`no_convergence`, `null_pointer`, `panic`, and `unknown_error`. For example an invalid gamma returns code 257 and
position 0. Binding input errors still throw in the two-output form: `invalid_argument` for bad wrapper types and
gateway argument errors, with prefix `ricemath:fluidcompressible:`. Incompatible array sizes raise the host's shape
error.

### Bits

Numerical operations run in Rust through the C ABI; transcendental math uses `libm`. Octave replays every fixture row
against native Rust bits, status, and details: 6,653 f64 and 6,609 f32 rows, including errors. Single inputs round
before the call. Example `%.12g` is display formatting; see [measured bounds](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/validation-report.json).

### Lint and tests

Run `nice -n 10 tools/gate.sh`; its last line must be `GATE GREEN`. Checks include:
`python3 -I tools/matlab/gen_mex.py --check`, miss_hit `mh_style`, `mh_lint`, and `mh_metric --ci` on `matlab/`,
plus gateway GCC and available clang-tidy/cppcheck. Generated files are checked by regeneration. Lint exceptions require `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");`.

The gate builds the MEX and native Rust replay, then sets `RICEMATH_FLUID_COMPRESSIBLE_RESULTS` to its TSV.

`matlab/tests/run_tests.m` runs every `test_*.m` via Octave `%!test` blocks. `test_docs.m` checks the script, all
`--list` functions, and each output line; a mutation test verifies rejection with a line number. `test_pkg.m` builds,
installs, loads, calls, and uninstalls with temporary settings in a child process. It removes checkout wrapper/MEX paths
before loading, then cleans up. New tests finish in under one minute.

The test `matlab/tests/test_docs.m` runs every `matlab` block of this page that a `text` block follows, and compares the printed output with that `text` block.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

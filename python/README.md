# pyrmathfluidcompressible

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/vb/README.md)

This library does the arithmetic of gas flow at high speed. Think of air that rushes through a rocket nozzle, a jet engine inlet or a supersonic wind tunnel. At such speeds the air gets squeezed and heated, and simple rules do not work. The library gives you the right formulas, ready to call from your own program. Engineers, students and hobby builders use it. For example, air moves at twice the speed of sound. You call `isentropic_pressure_ratio` and learn that the pressure in the tank that feeds this flow is about 7.8 times the pressure in the flow. The library assumes a perfect gas (a gas with simple, constant properties). Each function checks its inputs and returns an error when an input makes no sense.

This page is for people who write Python. You do not need to know Rust.

## Install

```sh
pip install pyrmathfluidcompressible
```

You need Python 3.11 or later.
There are wheels for these platforms:

- Linux x86_64 and aarch64.
- macOS x86_64 and arm64.
- Windows x86_64.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (see above) | wheel | install with `pip install pyrmathfluidcompressible` |
| Other systems with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | use `pip install pyrmathfluidcompressible`; if the registry does not have this version, build from source below |
| Free-threaded Python 3.14t | wheel for free-threaded Python | use `pip install pyrmathfluidcompressible`; if the registry does not have this version, build from source below |

A wheel has no runtime dependency.
Import the package like this:

```python
import pyrmathfluidcompressible as flow
```

Read the [install guide](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/python-notes.md).
The [technical document](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/python.md) gives the details of how the package works.

## Quick start

This program calculates the temperature ratio and a normal shock at Mach 2 in air.
It then gets the supersonic Mach number for a nozzle area ratio of 2.

```python
import pyrmathfluidcompressible as flow

gamma = 1.4
print(f"T0/T  = {flow.isentropic_temperature_ratio(gamma, 2.0):.6f}")
print(f"M2    = {flow.normal_shock_mach(gamma, 2.0):.6f}")
print(f"p2/p1 = {flow.normal_shock_pressure_ratio(gamma, 2.0):.6f}")
mach = flow.isentropic_mach_from_area_ratio(gamma, 2.0, flow.Regime.SUPERSONIC)
print(f"M     = {mach:.6f}")
```

Output:

```text
T0/T  = 1.800000
M2    = 0.577350
p2/p1 = 4.500000
M     = 2.197198
```

This program gives a wrong input. The package raises an error, and the program reads its attributes.
The Mach number is below 0, so the call raises `InvalidInputError`.

```python
import pyrmathfluidcompressible as flow

try:
    flow.isentropic_temperature_ratio(1.4, -1.0)
except flow.InvalidInputError as error:
    print(type(error).__name__)
    print(isinstance(error, ValueError))
    print(error.name)
    print(error.kind_name)
    print(error.reason)
    print(error.position)
    print(error.found_value)
```

Output:

```text
InvalidInputError
True
mach
invalid_input
must be finite and at least 0
1
None
```

## Functions

The package has 50 functions. Each one also has an `_f32` form, for example `mach_angle_f32`.
Ratios, Mach numbers and `gamma` have no unit. Angles are in radians.

Words to know:

- **Mach number:** the speed of the flow divided by the speed of sound in the same gas. Mach 1 is the speed of sound. Below Mach 1 the flow is subsonic. Above Mach 1 it is supersonic.
- **Ratio of specific heats (`gamma`):** a number that tells how the gas stores heat. It is about 1.4 for air. It must be greater than 1.
- **Perfect gas:** a gas with simple properties that do not change with temperature.
- **Stagnation state:** the state of the gas when it is brought to rest without loss. Its values have a zero in the name, for example `p0` and `T0`.
- **Isentropic flow:** flow with no friction, no heat exchange and no shock.
- **Throat:** the narrowest part of a nozzle. The Mach number is 1 there in a choked nozzle.
- **Normal shock:** a thin front that stands square to a supersonic flow. The flow slows down across it.
- **Oblique shock:** a slanted shock front. It forms when supersonic flow meets a wedge or a corner.
- **Wave angle (`beta`):** the angle between a shock and the flow direction.
- **Turning angle (`theta`):** the angle by which a shock turns the flow.
- **Weak and strong shock:** the two shock angles that fit one turn. The weak shock is the usual one.
- **Prandtl-Meyer expansion:** a fan of waves that speeds up a supersonic flow around a convex corner.
- **Mach angle:** the angle of the faint wave that a supersonic flow makes.
- **Fanno flow:** flow in a constant-area duct with friction and no heat exchange.
- **Rayleigh flow:** flow in a constant-area duct with heat exchange and no friction.
- **Subsonic and supersonic branch:** the two possible answers of an inverse function. You choose one with `Regime`, see below.
- **Radian:** a unit of angle. 180 degrees are pi radians.
- **Pitot tube:** a probe that faces the flow and measures its stagnation pressure.

For a `regime` argument, give `Regime.SUBSONIC` (0) or `Regime.SUPERSONIC` (1).
For the `branch` argument of `oblique_shock_wave_angle`, give 0 (weak) or 1 (strong).

Index of the functions:

**Isentropic flow:** [`isentropic_temperature_ratio`](#isentropic_temperature_ratio), [`isentropic_pressure_ratio`](#isentropic_pressure_ratio), [`isentropic_density_ratio`](#isentropic_density_ratio), [`isentropic_area_ratio`](#isentropic_area_ratio)

**Isentropic inverses:** [`isentropic_mach_from_temperature_ratio`](#isentropic_mach_from_temperature_ratio), [`isentropic_mach_from_pressure_ratio`](#isentropic_mach_from_pressure_ratio), [`isentropic_mach_from_density_ratio`](#isentropic_mach_from_density_ratio), [`isentropic_mach_from_area_ratio`](#isentropic_mach_from_area_ratio)

**Normal shock:** [`normal_shock_mach`](#normal_shock_mach), [`normal_shock_pressure_ratio`](#normal_shock_pressure_ratio), [`normal_shock_density_ratio`](#normal_shock_density_ratio), [`normal_shock_temperature_ratio`](#normal_shock_temperature_ratio), [`normal_shock_total_pressure_ratio`](#normal_shock_total_pressure_ratio), [`normal_shock_pitot_ratio`](#normal_shock_pitot_ratio)

**Normal shock inverses:** [`normal_shock_mach_from_pressure_ratio`](#normal_shock_mach_from_pressure_ratio), [`normal_shock_mach_from_density_ratio`](#normal_shock_mach_from_density_ratio), [`normal_shock_mach_from_temperature_ratio`](#normal_shock_mach_from_temperature_ratio), [`normal_shock_mach_from_downstream_mach`](#normal_shock_mach_from_downstream_mach), [`normal_shock_mach_from_total_pressure_ratio`](#normal_shock_mach_from_total_pressure_ratio)

**Oblique shock:** [`oblique_shock_deflection`](#oblique_shock_deflection), [`oblique_shock_downstream_mach`](#oblique_shock_downstream_mach), [`oblique_shock_max_deflection`](#oblique_shock_max_deflection), [`oblique_shock_max_deflection_wave_angle`](#oblique_shock_max_deflection_wave_angle), [`oblique_shock_sonic_wave_angle`](#oblique_shock_sonic_wave_angle), [`oblique_shock_sonic_deflection`](#oblique_shock_sonic_deflection)

**Oblique shock wave angle:** [`oblique_shock_wave_angle`](#oblique_shock_wave_angle)

**Prandtl-Meyer expansion:** [`prandtl_meyer_angle`](#prandtl_meyer_angle), [`prandtl_meyer_max_angle`](#prandtl_meyer_max_angle), [`prandtl_meyer_mach`](#prandtl_meyer_mach), [`expansion_fan_mach`](#expansion_fan_mach), [`mach_angle`](#mach_angle)

**Fanno flow:** [`fanno_temperature_ratio`](#fanno_temperature_ratio), [`fanno_pressure_ratio`](#fanno_pressure_ratio), [`fanno_density_ratio`](#fanno_density_ratio), [`fanno_velocity_ratio`](#fanno_velocity_ratio), [`fanno_total_pressure_ratio`](#fanno_total_pressure_ratio), [`fanno_friction_parameter`](#fanno_friction_parameter)

**Fanno inverses:** [`fanno_mach_from_friction_parameter`](#fanno_mach_from_friction_parameter), [`fanno_mach_from_total_pressure_ratio`](#fanno_mach_from_total_pressure_ratio), [`fanno_mach_from_temperature_ratio`](#fanno_mach_from_temperature_ratio), [`fanno_mach_from_pressure_ratio`](#fanno_mach_from_pressure_ratio)

**Rayleigh flow:** [`rayleigh_pressure_ratio`](#rayleigh_pressure_ratio), [`rayleigh_temperature_ratio`](#rayleigh_temperature_ratio), [`rayleigh_density_ratio`](#rayleigh_density_ratio), [`rayleigh_velocity_ratio`](#rayleigh_velocity_ratio), [`rayleigh_total_temperature_ratio`](#rayleigh_total_temperature_ratio), [`rayleigh_total_pressure_ratio`](#rayleigh_total_pressure_ratio)

**Rayleigh inverses:** [`rayleigh_mach_from_total_temperature_ratio`](#rayleigh_mach_from_total_temperature_ratio), [`rayleigh_mach_from_total_pressure_ratio`](#rayleigh_mach_from_total_pressure_ratio), [`rayleigh_mach_from_pressure_ratio`](#rayleigh_mach_from_pressure_ratio)

### `isentropic_temperature_ratio`

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

**Call:** `isentropic_temperature_ratio(gamma: float, mach: float) -> float`

The form `isentropic_temperature_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** `float`. The ratio T0/T, the stagnation temperature over the local temperature (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.isentropic_temperature_ratio(1.4, 2.0):.6f}")
```

Output:

```text
1.800000
```

**Method:** Closed formula of the Mach number and gamma.

### `isentropic_pressure_ratio`

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

**Call:** `isentropic_pressure_ratio(gamma: float, mach: float) -> float`

The form `isentropic_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** `float`. The ratio p0/p, the stagnation pressure over the local pressure (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.isentropic_pressure_ratio(1.4, 2.0):.6f}")
```

Output:

```text
7.824449
```

**Method:** Closed formula of the Mach number and gamma.

### `isentropic_density_ratio`

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

**Call:** `isentropic_density_ratio(gamma: float, mach: float) -> float`

The form `isentropic_density_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** `float`. The ratio rho0/rho, the stagnation density over the local density (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.isentropic_density_ratio(1.4, 2.0):.6f}")
```

Output:

```text
4.346916
```

**Method:** Closed formula of the Mach number and gamma.

### `isentropic_area_ratio`

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

**Call:** `isentropic_area_ratio(gamma: float, mach: float) -> float`

The form `isentropic_area_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

**Result:** `float`. The ratio A/A*, the flow area over the throat area (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.isentropic_area_ratio(1.4, 2.0):.6f}")
```

Output:

```text
1.687500
```

**Method:** Closed formula of the Mach number and gamma.

### `isentropic_mach_from_temperature_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

**Call:** `isentropic_mach_from_temperature_ratio(gamma: float, ratio: float) -> float`

The form `isentropic_mach_from_temperature_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | T0/T, the stagnation temperature over the local temperature. | It is finite and at least 1. |

**Result:** `float`. The Mach number (no unit), at least 0.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio below 1 gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.isentropic_mach_from_temperature_ratio(1.4, 1.8):.6f}")
```

Output:

```text
2.000000
```

**Method:** Inverts the closed formula of the temperature ratio.

### `isentropic_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

**Call:** `isentropic_mach_from_pressure_ratio(gamma: float, ratio: float) -> float`

The form `isentropic_mach_from_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | p0/p, the stagnation pressure over the local pressure. | It is finite and at least 1. |

**Result:** `float`. The Mach number (no unit), at least 0.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio below 1 gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.isentropic_mach_from_pressure_ratio(1.4, 7.8):.6f}")
```

Output:

```text
1.997988
```

**Method:** Inverts the closed formula of the pressure ratio.

### `isentropic_mach_from_density_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

**Call:** `isentropic_mach_from_density_ratio(gamma: float, ratio: float) -> float`

The form `isentropic_mach_from_density_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | rho0/rho, the stagnation density over the local density. | It is finite and at least 1. |

**Result:** `float`. The Mach number (no unit), at least 0.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio below 1 gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.isentropic_mach_from_density_ratio(1.4, 4.3):.6f}")
```

Output:

```text
1.990231
```

**Method:** Inverts the closed formula of the density ratio.

### `isentropic_mach_from_area_ratio`

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

**Call:** `isentropic_mach_from_area_ratio(gamma: float, ratio: float, regime: Regime | int) -> float`

The form `isentropic_mach_from_area_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | A/A*, the flow area over the throat area. | It is finite and at least 1. |
| `regime` | `Regime \| int` | none | which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. | Give `Regime.SUBSONIC` or `Regime.SUPERSONIC`. |

**Result:** `float`. The Mach number (no unit) on the branch that you chose.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio below 1 gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- The solver does not finish (`NoConvergenceError`, an `ArithmeticError`). Change the inputs: the solver did not finish.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.isentropic_mach_from_area_ratio(1.4, 2.0, flow.Regime.SUPERSONIC):.6f}")
```

Output:

```text
2.197198
```

**Method:** Finds the root of the area ratio formula with a bracketing solver on the chosen branch.

### `normal_shock_mach`

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

**Call:** `normal_shock_mach(gamma: float, mach: float) -> float`

The form `normal_shock_mach_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

**Result:** `float`. The ratio the Mach number after the shock (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.normal_shock_mach(1.4, 2.0):.6f}")
```

Output:

```text
0.577350
```

**Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_pressure_ratio`

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

**Call:** `normal_shock_pressure_ratio(gamma: float, mach: float) -> float`

The form `normal_shock_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

**Result:** `float`. The ratio p2/p1, the pressure after the shock over the pressure before it (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.normal_shock_pressure_ratio(1.4, 2.0):.6f}")
```

Output:

```text
4.500000
```

**Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_density_ratio`

**In plain words:** Tells you how much denser the gas gets across a straight shock.

**Call:** `normal_shock_density_ratio(gamma: float, mach: float) -> float`

The form `normal_shock_density_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

**Result:** `float`. The ratio rho2/rho1, the density after the shock over the density before it (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.normal_shock_density_ratio(1.4, 2.0):.6f}")
```

Output:

```text
2.666667
```

**Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_temperature_ratio`

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

**Call:** `normal_shock_temperature_ratio(gamma: float, mach: float) -> float`

The form `normal_shock_temperature_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

**Result:** `float`. The ratio T2/T1, the temperature after the shock over the temperature before it (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.normal_shock_temperature_ratio(1.4, 2.0):.6f}")
```

Output:

```text
1.687500
```

**Method:** Closed formula, the pressure ratio divided by the density ratio.

### `normal_shock_total_pressure_ratio`

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

**Call:** `normal_shock_total_pressure_ratio(gamma: float, mach: float) -> float`

The form `normal_shock_total_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

**Result:** `float`. The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.normal_shock_total_pressure_ratio(1.4, 2.0):.6f}")
```

Output:

```text
0.720874
```

**Method:** Closed formula of the Mach number before the shock and gamma. A very small result becomes zero.

### `normal_shock_pitot_ratio`

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

**Call:** `normal_shock_pitot_ratio(gamma: float, mach: float) -> float`

The form `normal_shock_pitot_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

**Result:** `float`. The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.normal_shock_pitot_ratio(1.4, 2.0):.6f}")
```

Output:

```text
5.640441
```

**Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_mach_from_pressure_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

**Call:** `normal_shock_mach_from_pressure_ratio(gamma: float, ratio: float) -> float`

The form `normal_shock_mach_from_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | p2/p1, the pressure after the shock over that before it. | It is finite and at least 1. |

**Result:** `float`. The Mach number before the shock (no unit), at least 1.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio below 1 gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.normal_shock_mach_from_pressure_ratio(1.4, 4.5):.6f}")
```

Output:

```text
2.000000
```

**Method:** Inverts the closed formula of the pressure ratio.

### `normal_shock_mach_from_density_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

**Call:** `normal_shock_mach_from_density_ratio(gamma: float, ratio: float) -> float`

The form `normal_shock_mach_from_density_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | rho2/rho1, the density after the shock over that before it. | It is finite, at least 1 and below (gamma + 1) / (gamma - 1). |

**Result:** `float`. The Mach number before the shock (no unit), at least 1.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio outside the range gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.normal_shock_mach_from_density_ratio(1.4, 2.5):.6f}")
```

Output:

```text
1.889822
```

**Method:** Inverts the closed formula of the density ratio.

### `normal_shock_mach_from_temperature_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

**Call:** `normal_shock_mach_from_temperature_ratio(gamma: float, ratio: float) -> float`

The form `normal_shock_mach_from_temperature_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | T2/T1, the temperature after the shock over that before it (absolute temperatures). | It is finite and at least 1. |

**Result:** `float`. The Mach number before the shock (no unit), at least 1.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio below 1 gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.normal_shock_mach_from_temperature_ratio(1.4, 1.6):.6f}")
```

Output:

```text
1.889822
```

**Method:** Inverts the closed formula of the temperature ratio.

### `normal_shock_mach_from_downstream_mach`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

**Call:** `normal_shock_mach_from_downstream_mach(gamma: float, mach2: float) -> float`

The form `normal_shock_mach_from_downstream_mach_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach2` | `float` | none | the Mach number after the shock. | It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1. |

**Result:** `float`. The Mach number before the shock (no unit), at least 1.

**Errors:**

- `gamma` or `mach2` is outside its allowed range (`InvalidInputError`, a `ValueError`). A `mach2` outside the interval gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.normal_shock_mach_from_downstream_mach(1.4, 0.5):.6f}")
```

Output:

```text
2.645751
```

**Method:** Inverts the closed formula of the downstream Mach number.

### `normal_shock_mach_from_total_pressure_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

**Call:** `normal_shock_mach_from_total_pressure_ratio(gamma: float, ratio: float) -> float`

The form `normal_shock_mach_from_total_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | p02/p01, the stagnation pressure after the shock over that before it. | It is finite, above 0 and at most 1. |

**Result:** `float`. The Mach number before the shock (no unit), at least 1.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio of 0 or above 1 gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- The solver does not finish (`NoConvergenceError`, an `ArithmeticError`). Change the inputs: the solver did not finish.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.normal_shock_mach_from_total_pressure_ratio(1.4, 0.7):.6f}")
```

Output:

```text
2.044666
```

**Method:** Finds the root of the total pressure ratio formula with a bracketing solver.

### `oblique_shock_deflection`

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

**Call:** `oblique_shock_deflection(gamma: float, mach: float, beta: float) -> float`

The form `oblique_shock_deflection_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
| `beta` | `float` | radian | the angle between the shock wave and the flow direction. | It is finite, greater than 0 and at most pi / 2. |

**Result:** `float`. The flow turning angle (radian).

**Errors:**

- An input is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The shock angle is below the Mach angle, so no shock exists (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.oblique_shock_deflection(1.4, 2.0, 0.8):.6f}")
```

Output:

```text
0.268116
```

**Method:** Closed formula that links the shock angle, the Mach number and the turning angle.

### `oblique_shock_downstream_mach`

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

**Call:** `oblique_shock_downstream_mach(gamma: float, mach: float, beta: float) -> float`

The form `oblique_shock_downstream_mach_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
| `beta` | `float` | radian | the angle between the shock wave and the flow direction. | It is finite, greater than 0 and at most pi / 2. |

**Result:** `float`. The Mach number after the shock (no unit).

**Errors:**

- An input is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The shock angle is below the Mach angle, so no shock exists (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.oblique_shock_downstream_mach(1.4, 2.0, 0.8):.6f}")
```

Output:

```text
1.430589
```

**Method:** Closed formula from the part of the Mach number normal to the shock and the turning angle.

### `oblique_shock_max_deflection`

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

**Call:** `oblique_shock_max_deflection(gamma: float, mach: float) -> float`

The form `oblique_shock_max_deflection_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

**Result:** `float`. The largest turning angle (radian).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.oblique_shock_max_deflection(1.4, 2.0):.6f}")
```

Output:

```text
0.400964
```

**Method:** Closed formula for the maximum of the turning angle.

### `oblique_shock_max_deflection_wave_angle`

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

**Call:** `oblique_shock_max_deflection_wave_angle(gamma: float, mach: float) -> float`

The form `oblique_shock_max_deflection_wave_angle_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

**Result:** `float`. The shock angle (radian) at the largest turn.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.oblique_shock_max_deflection_wave_angle(1.4, 2.0):.6f}")
```

Output:

```text
1.128687
```

**Method:** Closed formula for the shock angle at the maximum turn.

### `oblique_shock_sonic_wave_angle`

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

**Call:** `oblique_shock_sonic_wave_angle(gamma: float, mach: float) -> float`

The form `oblique_shock_sonic_wave_angle_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

**Result:** `float`. The shock angle (radian) at which the Mach number after the shock is 1.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.oblique_shock_sonic_wave_angle(1.4, 2.0):.6f}")
```

Output:

```text
1.073122
```

**Method:** Closed formula for the shock angle where the Mach number after the shock is 1.

### `oblique_shock_sonic_deflection`

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

**Call:** `oblique_shock_sonic_deflection(gamma: float, mach: float) -> float`

The form `oblique_shock_sonic_deflection_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

**Result:** `float`. The turning angle (radian) at which the Mach number after the shock is 1.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.oblique_shock_sonic_deflection(1.4, 2.0):.6f}")
```

Output:

```text
0.396294
```

**Method:** Closed formula for the turning angle where the Mach number after the shock is 1.

### `oblique_shock_wave_angle`

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

**Call:** `oblique_shock_wave_angle(gamma: float, mach: float, theta: float, branch: int) -> float`

The form `oblique_shock_wave_angle_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |
| `theta` | `float` | radian | the angle by which the flow turns. | It is finite and at least 0. |
| `branch` | `int` | none | which of the two possible shocks you want. The weak shock is the usual one. | Give `0` (weak) or `1` (strong). |

**Result:** `float`. The shock angle (radian) of the branch that you chose.

**Errors:**

- `gamma`, `mach` or `theta` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- `theta` is above the largest turn, so the shock is detached (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- The solver does not finish (`NoConvergenceError`, an `ArithmeticError`). Change the inputs: the solver did not finish.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.oblique_shock_wave_angle(1.4, 2.0, 0.2, 0):.6f}")
```

Output:

```text
0.714651
```

**Method:** Finds the root of the turn formula with a bracketing solver on the chosen branch.

### `prandtl_meyer_angle`

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

**Call:** `prandtl_meyer_angle(gamma: float, mach: float) -> float`

The form `prandtl_meyer_angle_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

**Result:** `float`. The Prandtl-Meyer angle (radian). It is 0 at Mach 1.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.prandtl_meyer_angle(1.4, 2.0):.6f}")
```

Output:

```text
0.460414
```

**Method:** Closed formula of the Mach number and gamma.

### `prandtl_meyer_max_angle`

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

**Call:** `prandtl_meyer_max_angle(gamma: float) -> float`

The form `prandtl_meyer_max_angle_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |

**Result:** `float`. The limit angle (radian).

**Errors:**

- `gamma` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is not finite (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.prandtl_meyer_max_angle(1.4):.6f}")
```

Output:

```text
2.276853
```

**Method:** Closed formula of gamma: the angle at infinite Mach number.

### `prandtl_meyer_mach`

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

**Call:** `prandtl_meyer_mach(gamma: float, nu: float) -> float`

The form `prandtl_meyer_mach_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `nu` | `float` | radian | the Prandtl-Meyer angle. | It is finite, at least 0 and below the limit angle. |

**Result:** `float`. The Mach number (no unit), at least 1.

**Errors:**

- `gamma` or `nu` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- `nu` is at or above the limit angle (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- The solver does not finish (`NoConvergenceError`, an `ArithmeticError`). Change the inputs: the solver did not finish.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.prandtl_meyer_mach(1.4, 0.5):.6f}")
```

Output:

```text
2.083264
```

**Method:** Finds the root of the Prandtl-Meyer formula with a bracketing solver.

### `expansion_fan_mach`

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

**Call:** `expansion_fan_mach(gamma: float, mach: float, turn: float) -> float`

The form `expansion_fan_mach_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the Mach number before the corner. | It is finite and at least 1. |
| `turn` | `float` | radian | the angle of the corner. | It is finite and at least 0. |

**Result:** `float`. The Mach number after the corner (no unit).

**Errors:**

- An input is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The sum of the Prandtl-Meyer angle and the turn reaches the limit angle (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- The solver does not finish (`NoConvergenceError`, an `ArithmeticError`). Change the inputs: the solver did not finish.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.expansion_fan_mach(1.4, 2.0, 0.1):.6f}")
```

Output:

```text
2.214567
```

**Method:** Adds the turn to the Prandtl-Meyer angle, then inverts the formula.

### `mach_angle`

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

**Call:** `mach_angle(mach: float) -> float`

The form `mach_angle_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 1. |

**Result:** `float`. The Mach angle (radian). It is pi / 2 at Mach 1.

**Errors:**

- `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is not finite (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.mach_angle(2.0):.6f}")
```

Output:

```text
0.523599
```

**Method:** The arcsine of one over the Mach number.

### `fanno_temperature_ratio`

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

**Call:** `fanno_temperature_ratio(gamma: float, mach: float) -> float`

The form `fanno_temperature_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** `float`. The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.fanno_temperature_ratio(1.4, 2.0):.6f}")
```

Output:

```text
0.666667
```

**Method:** Closed formula of the Mach number and gamma.

### `fanno_pressure_ratio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

**Call:** `fanno_pressure_ratio(gamma: float, mach: float) -> float`

The form `fanno_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

**Result:** `float`. The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.fanno_pressure_ratio(1.4, 2.0):.6f}")
```

Output:

```text
0.408248
```

**Method:** Closed formula of the Mach number and gamma.

### `fanno_density_ratio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

**Call:** `fanno_density_ratio(gamma: float, mach: float) -> float`

The form `fanno_density_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

**Result:** `float`. The ratio rho/rho*, the density over the density at Mach 1 (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.fanno_density_ratio(1.4, 2.0):.6f}")
```

Output:

```text
0.612372
```

**Method:** Closed formula of the Mach number and gamma.

### `fanno_velocity_ratio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

**Call:** `fanno_velocity_ratio(gamma: float, mach: float) -> float`

The form `fanno_velocity_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** `float`. The ratio u/u*, the speed over the speed at Mach 1 (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.fanno_velocity_ratio(1.4, 2.0):.6f}")
```

Output:

```text
1.632993
```

**Method:** Closed formula of the Mach number and gamma.

### `fanno_total_pressure_ratio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

**Call:** `fanno_total_pressure_ratio(gamma: float, mach: float) -> float`

The form `fanno_total_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

**Result:** `float`. The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.fanno_total_pressure_ratio(1.4, 2.0):.6f}")
```

Output:

```text
1.687500
```

**Method:** Closed formula of the Mach number and gamma.

### `fanno_friction_parameter`

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

**Call:** `fanno_friction_parameter(gamma: float, mach: float) -> float`

The form `fanno_friction_parameter_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

**Result:** `float`. The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.fanno_friction_parameter(1.4, 2.0):.6f}")
```

Output:

```text
0.304997
```

**Method:** Closed formula of the Mach number and gamma.

### `fanno_mach_from_friction_parameter`

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

**Call:** `fanno_mach_from_friction_parameter(gamma: float, value: float, regime: Regime | int) -> float`

The form `fanno_mach_from_friction_parameter_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `value` | `float` | none | the friction parameter. | It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma. |
| `regime` | `Regime \| int` | none | which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. | Give `Regime.SUBSONIC` or `Regime.SUPERSONIC`. |

**Result:** `float`. The Mach number (no unit) on the branch that you chose.

**Errors:**

- `gamma` or the input value is outside its allowed range (`InvalidInputError`, a `ValueError`). A supersonic value at or above the limit gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- The solver does not finish (`NoConvergenceError`, an `ArithmeticError`). Change the inputs: the solver did not finish.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.fanno_mach_from_friction_parameter(1.4, 0.3, flow.Regime.SUBSONIC):.6f}")
```

Output:

```text
0.659170
```

**Method:** Finds the root of the friction parameter formula with a bracketing solver.

### `fanno_mach_from_total_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Call:** `fanno_mach_from_total_pressure_ratio(gamma: float, ratio: float, regime: Regime | int) -> float`

The form `fanno_mach_from_total_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | p0/p0*, the stagnation pressure over that at Mach 1. | It is finite and at least 1. |
| `regime` | `Regime \| int` | none | which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. | Give `Regime.SUBSONIC` or `Regime.SUPERSONIC`. |

**Result:** `float`. The Mach number (no unit) on the branch that you chose.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio below 1 gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- The solver does not finish (`NoConvergenceError`, an `ArithmeticError`). Change the inputs: the solver did not finish.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.fanno_mach_from_total_pressure_ratio(1.4, 1.5, flow.Regime.SUBSONIC):.6f}")
```

Output:

```text
0.430262
```

**Method:** Finds the root of the total pressure formula with a bracketing solver.

### `fanno_mach_from_temperature_ratio`

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

**Call:** `fanno_mach_from_temperature_ratio(gamma: float, ratio: float) -> float`

The form `fanno_mach_from_temperature_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | T/T*, the temperature over that at Mach 1. | It is finite, above 0 and below (gamma + 1) / 2. |

**Result:** `float`. The Mach number (no unit).

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio of 0 or above (gamma + 1) / 2 gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.fanno_mach_from_temperature_ratio(1.4, 1.1):.6f}")
```

Output:

```text
0.674200
```

**Method:** Inverts the closed formula of the temperature ratio.

### `fanno_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**Call:** `fanno_mach_from_pressure_ratio(gamma: float, ratio: float) -> float`

The form `fanno_mach_from_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | p/p*, the pressure over that at Mach 1. | It is finite and above 0. |

**Result:** `float`. The Mach number (no unit).

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio of 0 gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.fanno_mach_from_pressure_ratio(1.4, 2.0):.6f}")
```

Output:

```text
0.532806
```

**Method:** Inverts the closed formula of the pressure ratio.

### `rayleigh_pressure_ratio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

**Call:** `rayleigh_pressure_ratio(gamma: float, mach: float) -> float`

The form `rayleigh_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** `float`. The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.rayleigh_pressure_ratio(1.4, 2.0):.6f}")
```

Output:

```text
0.363636
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleigh_temperature_ratio`

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

**Call:** `rayleigh_temperature_ratio(gamma: float, mach: float) -> float`

The form `rayleigh_temperature_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** `float`. The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.rayleigh_temperature_ratio(1.4, 2.0):.6f}")
```

Output:

```text
0.528926
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleigh_density_ratio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

**Call:** `rayleigh_density_ratio(gamma: float, mach: float) -> float`

The form `rayleigh_density_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

**Result:** `float`. The ratio rho/rho*, the density over the density at Mach 1 (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.rayleigh_density_ratio(1.4, 2.0):.6f}")
```

Output:

```text
0.687500
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleigh_velocity_ratio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

**Call:** `rayleigh_velocity_ratio(gamma: float, mach: float) -> float`

The form `rayleigh_velocity_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** `float`. The ratio u/u*, the speed over the speed at Mach 1 (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.rayleigh_velocity_ratio(1.4, 2.0):.6f}")
```

Output:

```text
1.454545
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleigh_total_temperature_ratio`

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

**Call:** `rayleigh_total_temperature_ratio(gamma: float, mach: float) -> float`

The form `rayleigh_total_temperature_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** `float`. The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.rayleigh_total_temperature_ratio(1.4, 2.0):.6f}")
```

Output:

```text
0.793388
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleigh_total_pressure_ratio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

**Call:** `rayleigh_total_pressure_ratio(gamma: float, mach: float) -> float`

The form `rayleigh_total_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `float` | none | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** `float`. The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

**Errors:**

- `gamma` or `mach` is outside its allowed range (`InvalidInputError`, a `ValueError`). Give inputs inside the limits of the table.
- The result is too large for the number type (`NoValueError`, an `ArithmeticError`). Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.rayleigh_total_pressure_ratio(1.4, 2.0):.6f}")
```

Output:

```text
1.503096
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleigh_mach_from_total_temperature_ratio`

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Call:** `rayleigh_mach_from_total_temperature_ratio(gamma: float, ratio: float, regime: int) -> float`

The form `rayleigh_mach_from_total_temperature_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | T0/T0*, the stagnation temperature over that at Mach 1. | It is finite and at least 0. The branch gives the upper limit. |
| `regime` | `int` | none | which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. | Give `Regime.SUBSONIC` or `Regime.SUPERSONIC`. |

**Result:** `float`. The Mach number (no unit) on the branch that you chose.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio outside the range of the branch gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- The solver does not finish (`NoConvergenceError`, an `ArithmeticError`). Change the inputs: the solver did not finish.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.rayleigh_mach_from_total_temperature_ratio(1.4, 0.8, flow.Regime.SUBSONIC):.6f}")
```

Output:

```text
0.583049
```

**Method:** Finds the root of the total temperature formula with a bracketing solver.

### `rayleigh_mach_from_total_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Call:** `rayleigh_mach_from_total_pressure_ratio(gamma: float, ratio: float, regime: int) -> float`

The form `rayleigh_mach_from_total_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | p0/p0*, the stagnation pressure over that at Mach 1. | It is finite and at least 0. The branch gives the range. |
| `regime` | `int` | none | which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. | Give `Regime.SUBSONIC` or `Regime.SUPERSONIC`. |

**Result:** `float`. The Mach number (no unit) on the branch that you chose.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio outside the range of the branch gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- The solver does not finish (`NoConvergenceError`, an `ArithmeticError`). Change the inputs: the solver did not finish.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.rayleigh_mach_from_total_pressure_ratio(1.4, 1.1, flow.Regime.SUBSONIC):.6f}")
```

Output:

```text
0.534676
```

**Method:** Finds the root of the total pressure formula with a bracketing solver.

### `rayleigh_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**Call:** `rayleigh_mach_from_pressure_ratio(gamma: float, ratio: float) -> float`

The form `rayleigh_mach_from_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `float` | none | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `float` | none | p/p*, the pressure over that at Mach 1. | It is finite, above 0 and below gamma + 1. |

**Result:** `float`. The Mach number (no unit).

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`InvalidInputError`, a `ValueError`). A ratio of 0 or at least gamma + 1 gives `NoValueError`, an `ArithmeticError`. Give inputs inside the limits of the table. Change the inputs: no answer exists for them.
- A wrong argument type or argument count gives a `TypeError`.

**Example:**

```python
import pyrmathfluidcompressible as flow

print(f"{flow.rayleigh_mach_from_pressure_ratio(1.4, 1.5):.6f}")
```

Output:

```text
0.654654
```

**Method:** Inverts the closed formula of the pressure ratio.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `isothermal_choke_pressure_ratio`

**In plain words:** Tells you how far the pressure can fall along a long pipe at constant temperature before the flow reaches its maximum.

**Call:** `pipe_flow.isothermal_choke_pressure_ratio(loss: float)` from `from pyrmathfluidcompressible import pipe_flow`

The form `isothermal_choke_pressure_ratio_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)). The module uses the C library through ctypes.

**Inputs:** Finite `loss >= 0`.

**Result:** Pressure ratio p1 / p2* at the top flow, with no unit. The flags are `bool`.

**Errors:** `loss` is negative or not finite (`Error::InvalidInput`). A bad input raises `InvalidInputError` (a `ValueError`); no result raises `NoValueError`. A wrong argument type or count gives a `TypeError`.

### `isothermal_mass_flux`

**In plain words:** Tells you how much gas per area flows through a long pipe at constant temperature when you know the pressure at both ends.

**Call:** `pipe_flow.isothermal_mass_flux(p1: float, p2: float, temperature: float, gas_constant: float, friction_factor: float, length: float, diameter: float)` from `from pyrmathfluidcompressible import pipe_flow`

The form `isothermal_mass_flux_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)). The module uses the C library through ctypes.

**Inputs:** Positive finite `p1` (Pa), `p2` (Pa, not above `p1`), `temperature` (K), `gas_constant` (J/(kg K)), `friction_factor`, `length` (m) and `diameter` (m).

**Result:** Mass flux in kg/(m^2 s), the outlet pressure in Pa and the choked flag. The flags are `bool`.

**Errors:** An input is invalid (`Error::InvalidInput`) or no result exists (`Error::NoValue`). A bad input raises `InvalidInputError` (a `ValueError`); no result raises `NoValueError`. A wrong argument type or count gives a `TypeError`.

### `isothermal_outlet_pressure`

**In plain words:** Tells you the pressure at the end of a long pipe at constant temperature when you know the inlet pressure and the mass flux.

**Call:** `pipe_flow.isothermal_outlet_pressure(p1: float, mass_flux: float, temperature: float, gas_constant: float, friction_factor: float, length: float, diameter: float)` from `from pyrmathfluidcompressible import pipe_flow`

The form `isothermal_outlet_pressure_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)). The module uses the C library through ctypes.

**Inputs:** Positive finite `p1` (Pa), `temperature` (K), `gas_constant` (J/(kg K)), `friction_factor`, `length` (m), `diameter` (m); `mass_flux` in kg/(m^2 s) is finite and at least 0.

**Result:** Outlet pressure in Pa. The flags are `bool`.

**Errors:** An input is invalid (`Error::InvalidInput`) or the flux is above the top flux (`Error::NoValue`). A bad input raises `InvalidInputError` (a `ValueError`); no result raises `NoValueError`. A wrong argument type or count gives a `TypeError`.

### `isothermal_inlet_pressure`

**In plain words:** Tells you the pressure at the start of a long pipe at constant temperature when you know the outlet pressure and the mass flux.

**Call:** `pipe_flow.isothermal_inlet_pressure(p2: float, mass_flux: float, temperature: float, gas_constant: float, friction_factor: float, length: float, diameter: float)` from `from pyrmathfluidcompressible import pipe_flow`

The form `isothermal_inlet_pressure_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)). The module uses the C library through ctypes.

**Inputs:** Positive finite `p2` (Pa), `temperature` (K), `gas_constant` (J/(kg K)), `friction_factor`, `length` (m), `diameter` (m); `mass_flux` in kg/(m^2 s) is finite and at least 0.

**Result:** Inlet pressure in Pa. The flags are `bool`.

**Errors:** An input is invalid (`Error::InvalidInput`) or no inlet pressure exists (`Error::NoValue`). A bad input raises `InvalidInputError` (a `ValueError`); no result raises `NoValueError`. A wrong argument type or count gives a `TypeError`.

### `adiabatic_mass_flux`

**In plain words:** Tells you how much gas per area flows through a long insulated pipe when you know the pressure at both ends and the gas state at the start. It also gives the Mach numbers at both ends. Only the subsonic branch is solved.

**Call:** `pipe_flow.adiabatic_mass_flux(gamma: float, p1: float, t1: float, p2: float, gas_constant: float, loss: float)` from `from pyrmathfluidcompressible import pipe_flow`

The form `adiabatic_mass_flux_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)). The module uses the C library through ctypes.

**Inputs:** Finite `gamma > 1`; positive finite `p1` (Pa), `t1` (K), `p2` (Pa, not above `p1`) and `gas_constant` (J/(kg K)); finite `loss > 0`.

**Result:** Mass flux in kg/(m^2 s), Mach 1, Mach 2, outlet temperature in K, outlet pressure in Pa and the choked flag. The flags are `bool`.

**Errors:** An input is invalid (`Error::InvalidInput`) or no result exists (`Error::NoValue`). A bad input raises `InvalidInputError` (a `ValueError`); no result raises `NoValueError`. A wrong argument type or count gives a `TypeError`.

### `volumetric_flow_at_reference`

**In plain words:** Turns a mass flow of gas into the volume flow at a pressure and temperature that you choose.

**Call:** `pipe_flow.volumetric_flow_at_reference(mass_flow: float, gas_constant: float, reference_pressure: float, reference_temperature: float)` from `from pyrmathfluidcompressible import pipe_flow`

The form `volumetric_flow_at_reference_f32` has the same arguments. It calculates in f32 (see [Number types](#number-types)). The module uses the C library through ctypes.

**Inputs:** Finite `mass_flow >= 0` (kg/s); positive finite `gas_constant` (J/(kg K)), `reference_pressure` (Pa) and `reference_temperature` (K).

**Result:** Volume flow in m^3/s. The flags are `bool`.

**Errors:** An input is invalid (`Error::InvalidInput`). A bad input raises `InvalidInputError` (a `ValueError`); no result raises `NoValueError`. A wrong argument type or count gives a `TypeError`.

**Example:**

```python
from pyrmathfluidcompressible import pipe_flow

flow = pipe_flow.isothermal_mass_flux(500000.0, 450000.0, 300.0, 287.05, 0.02, 100.0, 0.05)
print(f"{flow.mass_flux:.6f} {flow.outlet_pressure:.1f} {flow.choked}")
```

Output:

```text
117.121458 450000.0 False
```

## Errors

All calculation errors are subclasses of `FluidCompressibleError`.
A wrong argument type or argument count raises `TypeError`.

| Error | Also a | Cause |
| --- | --- | --- |
| `InvalidInputError` | `ValueError` | An input is not in its domain. |
| `NoValueError` | `ArithmeticError` | There is no finite answer. |
| `NoConvergenceError` | `ArithmeticError` | The solver reached its limit. |
| `NullPointerError` | none | The output pointer is null. |
| `CorePanicError` | none | The package caught a panic of the core. |
| `UnknownCoreError` | none | The core gave an error that the package does not know. |
| `LibraryNotFoundError` | `OSError` | The shared library file is missing. |

Inputs must be finite, and `gamma` must be greater than 1.
An error has these attributes: `status`, `kind`, `kind_name`, `name` (the function), `reason`, `position`
(the number of the wrong argument, from 0), `expected`, `found`, `index`, `expected_value` and `found_value`.
An attribute that does not apply to the error is `None`.

```python
import pyrmathfluidcompressible as flow

try:
    flow.isentropic_temperature_ratio(1.4, -1.0)
except flow.InvalidInputError as error:
    print(type(error).__name__)
    print(isinstance(error, ValueError))
    print(error.name)
    print(error.kind_name)
    print(error.reason)
    print(error.position)
    print(error.found_value)
```

Output:

```text
InvalidInputError
True
mach
invalid_input
must be finite and at least 0
1
None
```

The [technical document](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/python.md) gives more about the error attributes.

## Number types

The plain name selects a form from its real arguments. Python `float` inputs use
f64 and keep the same result bits. All `numpy.float32` inputs select f32; the
package never imports numpy for you. The existing `_f32` names also remain
available and return a Python `float` with the f32 value.

All `int` or `fractions.Fraction` inputs select the integer or ratio form.
A rounded form converts each input once to f64. An integer which f64 cannot hold
exactly, such as `2**53 + 1`, raises an error. Exact forms return a `Fraction`:
`nozzle_pipeline.compression_power`, `nozzle_pipeline.compression_power_mass`, and
`pipe_flow.volumetric_flow_at_reference`. Ratio numerators and denominators must
fit signed 64 bits, as must an exact result. A zero denominator is an error.
`bool` is refused. Branch and regime codes do not select the number form.

A `float` beside an integer or fraction selects the plain form; each integer is
checked for exact conversion. For example:

```python
from fractions import Fraction
import pyrmathfluidcompressible as flow
from pyrmathfluidcompressible import nozzle_pipeline as nozzle

print(f"{flow.isentropic_temperature_ratio(1.4, 2.0):.6f}")
print(f"{flow.isentropic_temperature_ratio(2, 1):.6f}")
print(nozzle.compression_power(Fraction(3, 2), Fraction(2, 3)))
```

Output:

```text
1.800000
1.500000
1
```

With numpy already imported, single precision uses the same name:

```python
import numpy as np
import pyrmathfluidcompressible as flow

print(f"{flow.isentropic_temperature_ratio(np.float32(1.4), np.float32(2)):.6f}")
```

Output:

```text
1.800000
```

The register has no ratio or integer forms for
`isentropic_mach_from_area_ratio`, `oblique_shock_wave_angle`, or
`high_speed.conical_shock_wave_angle_taylor_maccoll`: their enum argument has no
C ratio binding. These forms raise `TypeError` for exact inputs.

The pipeline functions take an input structure in C. They keep f64 and f32
(selected with `single=True`) without adding ratio or integer structures:
`pipeline_flow`, `pipeline_flow_all`, `pipeline_inlet_pressure`,
`pipeline_outlet_pressure`, `pipeline_length`, and `pipeline_diameter` in
`nozzle_pipeline`. The library allocates no buffers for these calls.
`batch_kernel` and the batch array functions have no Python binding.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/validation-report.json) compares the results of 50 functions with trusted reference values.
It has 6,653 rows for f64 and 6,609 rows for f32.
The reference values come from mpmath at 70 digits. The report also compares with numpy and scipy.
The report gives a `worst` value for each function. It is the largest value of `|y - o| / (eps * scale)`.
Here `y` is the result of the package, `o` is the reference value and `eps` is the precision of the number type.
This value is not a guarantee of relative error.
There is no comparison with the printed NACA Report 1135 tables or with another gas-dynamics package.

The batch functions and `batch_kernel` are in the Rust library only.
The pipe-flow functions are in the module `pipe_flow` through ctypes; the compiled pyo3 module does not have them yet.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, isentropic_temperature_ratio_u, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_u, isentropic_pressure_ratio_propagate, isentropic_density_ratio_u, isentropic_density_ratio_propagate, isentropic_area_ratio_u, isentropic_area_ratio_propagate, fanno_temperature_ratio_u, fanno_temperature_ratio_propagate, fanno_pressure_ratio_u, fanno_pressure_ratio_propagate, fanno_density_ratio_u, fanno_density_ratio_propagate, fanno_velocity_ratio_u, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_u, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_u, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_u, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_u, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_u, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_u, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_u, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_propagate, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate, normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_propagate, oblique_shock_deflection_u, oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u, rayleigh_pressure_ratio_u, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_u, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_u, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_u, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_u, prandtl_meyer_mach_propagate, expansion_fan_mach_u, expansion_fan_mach_propagate, mach_angle_u, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_u, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_u, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_u, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_u, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_u, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_u, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate

## Numbers with an uncertainty (optional)

A worked example in each language is in the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md).

This section is optional. Plain calls do not change: a plain number gives the same type and the same result bits as before, and the package does not import any uncertainty package.

All 50 functions (and their `_f32` forms) accept an uncertain number in place of a plain number, under the same function name. An uncertain number is any object that has the attributes `nominal` and `std_dev`. The package adds no dependency. The result of a call with an uncertain input is built from the same type as the input, so the caller's own arithmetic tracks the correlation between calls. An object with a `covariance(other)` method gives correlation between the inputs of one call.

Plain call and uncertain call side by side:

```python
import warnings
import pyrmathfluidcompressible as flow


class Measured:
    """A number with a standard deviation; it supports the few operators the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal = nominal
        self.std_dev = std_dev

    def __sub__(self, other):
        return Measured(self.nominal - other, self.std_dev)

    def __rmul__(self, scale):
        return Measured(scale * self.nominal, abs(scale) * self.std_dev)

    def __radd__(self, other):
        return Measured(other + self.nominal, self.std_dev)


plain = flow.isentropic_pressure_ratio(1.4, 2.0)
measured = flow.isentropic_pressure_ratio(1.4, Measured(2.0, 0.02))
print(f"plain   = {plain:.6f}")
print(f"nominal = {measured.nominal:.6f}")
print(f"std_dev = {measured.std_dev:.6f}")
print(measured.nominal == plain)
with warnings.catch_warnings(record=True) as caught:
    warnings.simplefilter("always")
    flow.isentropic_temperature_ratio(1.4, Measured(0.01, 0.02))
print(caught[0].category.__name__)
```

<!-- expected output of the uncertainty example -->
```text
plain   = 7.824449
nominal = 7.824449
std_dev = 0.243427
True
NearLimitWarning
```

The nominal of the uncertain result has the same bits as the plain result. When the interval of two deviations around an input leaves its valid range, or the point is near a corner, the call returns the result and issues `NearLimitWarning` with the input name. A point where the C function gives an error raises the error class of the binding, with the input or output name. A bad `std_dev` raises an error that names `std_dev`. A list or array with an uncertain element raises `TypeError`: pass scalars.

Use one uncertain input in two calls and subtract the results: the deviation follows the combined derivative, not that of independent values, when the number type of the caller tracks its sources.

## Release notes

The newest release is first. The [full change log](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/CHANGELOG.md) has all releases and all languages.

- 0.1.2 (2026-12-14): new pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- 0.1.1 (2026-12-13): the first release on PyPI, as `pyrmathfluidcompressible`. It has `f64` and `f32` functions.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-compressible/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

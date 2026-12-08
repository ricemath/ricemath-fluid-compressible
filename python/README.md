# pyrmathfluidcompressible

This package calculates one-dimensional compressible flow of a perfect gas with constant `gamma`.
It is for engineers and scientists who use Python.
It gives isentropic Mach relations, normal and oblique shocks and Prandtl-Meyer expansion.
It also gives Fanno flow with friction and Rayleigh flow with heat addition.
The formulas are the perfect-gas conservation and isentropic relations, as in NACA Report 1135.

## Install

```sh
pip install pyrmathfluidcompressible
```

You need Python 3.11 or later.
There are wheels for these platforms:

- Linux x86_64 and aarch64.
- macOS x86_64 and arm64.
- Windows x86_64.

A wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/python-notes.md).

## Example

This example calculates the temperature ratio and a normal shock at Mach 2 in air.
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

## What you can calculate

Ratios, Mach numbers and `gamma` have no unit. Angles are in radians.
Each function below also has an `_f32` form, for example `mach_angle_f32`.
The [function index](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md#function-index) gives each result and input range.

### Isentropic flow

- Ratios from Mach number: `isentropic_temperature_ratio`, `isentropic_pressure_ratio`,
  `isentropic_density_ratio`, `isentropic_area_ratio`.
- Mach number from a ratio: `isentropic_mach_from_temperature_ratio`,
  `isentropic_mach_from_pressure_ratio`, `isentropic_mach_from_density_ratio`,
  `isentropic_mach_from_area_ratio`.

### Normal shocks

- Downstream Mach number and ratios: `normal_shock_mach`, `normal_shock_pressure_ratio`,
  `normal_shock_density_ratio`, `normal_shock_temperature_ratio`,
  `normal_shock_total_pressure_ratio`, `normal_shock_pitot_ratio`.
- Upstream Mach number: `normal_shock_mach_from_pressure_ratio`,
  `normal_shock_mach_from_density_ratio`, `normal_shock_mach_from_temperature_ratio`,
  `normal_shock_mach_from_downstream_mach`, `normal_shock_mach_from_total_pressure_ratio`.

### Oblique shocks

- From the wave angle: `oblique_shock_deflection`, `oblique_shock_downstream_mach`.
- Limit angles: `oblique_shock_max_deflection`, `oblique_shock_max_deflection_wave_angle`,
  `oblique_shock_sonic_wave_angle`, `oblique_shock_sonic_deflection`.
- Weak or strong wave angle from the deflection: `oblique_shock_wave_angle`.

### Expansion and Mach angle

- Prandtl-Meyer angle and its inverse: `prandtl_meyer_angle`, `prandtl_meyer_max_angle`,
  `prandtl_meyer_mach`.
- Mach number after an expansion turn: `expansion_fan_mach`.
- Mach angle: `mach_angle`.

### Fanno flow (friction)

- Ratios and friction length: `fanno_temperature_ratio`, `fanno_pressure_ratio`,
  `fanno_density_ratio`, `fanno_velocity_ratio`, `fanno_total_pressure_ratio`,
  `fanno_friction_parameter`.
- Mach number: `fanno_mach_from_friction_parameter`, `fanno_mach_from_total_pressure_ratio`,
  `fanno_mach_from_temperature_ratio`, `fanno_mach_from_pressure_ratio`.

### Rayleigh flow (heat addition)

- Ratios: `rayleigh_pressure_ratio`, `rayleigh_temperature_ratio`, `rayleigh_density_ratio`,
  `rayleigh_velocity_ratio`, `rayleigh_total_temperature_ratio`,
  `rayleigh_total_pressure_ratio`.
- Mach number: `rayleigh_mach_from_total_temperature_ratio`,
  `rayleigh_mach_from_total_pressure_ratio`, `rayleigh_mach_from_pressure_ratio`.

For a `regime` argument, give `Regime.SUBSONIC` (0) or `Regime.SUPERSONIC` (1).
For the oblique shock `branch` argument, give 0 (weak) or 1 (strong).

## Errors and number types

The functions accept Python `float` and `int` arguments.
A function without a suffix calculates in f64 and returns a Python `float`.
An `_f32` function rounds all floating inputs to f32 and calculates in f32.
It returns the f32 result as a Python `float` of exactly the same value.
A wrong argument type or argument count raises `TypeError`.

All calculation errors are subclasses of `FluidCompressibleError`:

- `InvalidInputError` (also a `ValueError`): an input is not in its domain.
- `NoValueError` (also an `ArithmeticError`): there is no finite answer.
- `NoConvergenceError` (also an `ArithmeticError`): the solver reached its limit.
- `NullPointerError`: the output pointer is null.
- `CorePanicError`: the package caught a panic of the core.
- `UnknownCoreError`: the core gave an error that the package does not know.

Inputs must be finite, and `gamma` must be greater than 1.
`LibraryNotFoundError` (an `OSError`) means that the shared library file is missing.
The [Python document](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/python.md) gives the error attributes.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/validation-report.json) covers 50 functions with 6,653 f64 rows and 6,609 f32 rows.
It compares the results with mpmath at 70 digits, and also with numpy and scipy.
The reported `worst` value is the maximum of `|y - o| / (eps * scale)`.
It is not a guarantee of relative error.
There is no comparison with the printed NACA Report 1135 tables or with another gas-dynamics package.

## Rust core

The package calls the Rust crate [`ricemath-fluid-compressible`](https://crates.io/crates/ricemath-fluid-compressible).
A wheel uses a compiled pyo3 module.
It also holds the C library of the crate in `pyrmathfluidcompressible/_lib/`.
If Python cannot import the pyo3 module, the package calls that library through `ctypes`.

## Licence

`MIT OR Apache-2.0`

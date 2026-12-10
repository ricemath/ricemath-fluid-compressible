# ricemath-fluid-compressible

This crate calculates one-dimensional compressible flow of a perfect gas with constant `gamma`.
It is for engineers and scientists who write Rust.
It gives isentropic Mach relations, normal and oblique shocks (theta-beta-M), Prandtl-Meyer expansion,
Fanno flow with friction and Rayleigh flow with heat addition.
The formulas are the perfect-gas conservation and isentropic relations, as in NACA Report 1135.
Ratios have no unit, and angles are in radians.

- `no_std`: set `default-features = false`.
- No allocation.
- No unsafe code: the crate forbids it.
- `f32` and `f64` for every function.
- The same result bits on every platform: all transcendental math goes through `libm`.

## Install

```sh
cargo add ricemath-fluid-compressible
```

Or add this line to Cargo.toml:

```toml
[dependencies]
ricemath-fluid-compressible = "0.1"
```

For `no_std`, use `ricemath-fluid-compressible = { version = "0.1", default-features = false }`.

## Example

This example calculates the stagnation-to-static temperature, pressure and density ratios at Mach 2.
It checks the perfect-gas relation between the three ratios.
Put it in a function that returns `Result<(), Error>`.

```rust
use ricemath_fluid_compressible::{
    Error, isentropic_density_ratio, isentropic_pressure_ratio, isentropic_temperature_ratio,
};
let gamma = 1.4_f64;
let mach = 2.0;
let temperature_ratio = isentropic_temperature_ratio(gamma, mach)?;
let pressure_ratio = isentropic_pressure_ratio(gamma, mach)?;
let density_ratio = isentropic_density_ratio(gamma, mach)?;
assert!((pressure_ratio / density_ratio - temperature_ratio).abs() < 1e-12);
Ok::<(), Error>(())
```

## What you can calculate

The [guide index](docs/guide/index.md) connects usual questions to these pages.

- [Isentropic ratios and Mach number from nozzle area](docs/guide/isentropic-ratios-and-mach-number.md).
- [Normal shock ratios and upstream Mach number](docs/guide/normal-shock-ratios-and-mach-number.md).
- [Oblique shock wave angles and deflection](docs/guide/oblique-shock-wave-angle-and-deflection.md).
- [Prandtl-Meyer expansion and Mach angle](docs/guide/prandtl-meyer-expansion-and-mach-angle.md).
- [Fanno flow ratios and friction length](docs/guide/fanno-flow-ratios-and-friction-length.md).
- [Rayleigh flow ratios and Mach number](docs/guide/rayleigh-flow-ratios-and-mach-number.md).

## Function index

The crate root re-exports all 50 functions below, in [src/lib.rs](src/lib.rs).
Each function returns `Result<T, Error>`, where `T` is `f32` or `f64`.
The unit `(1)` means no unit. Mach number `M`, the specific-heat ratio `g` (`gamma`) and all ratios have no unit.
`beta`, `theta`, `nu` and `turn` are angles in radians (`rad`). The inputs are in argument order.
`regime` is `Regime::Subsonic` or `Regime::Supersonic`. `branch` is `ShockBranch::Weak` or `Strong`.
Subscript `0` is stagnation, `1` is upstream, `2` is downstream, and `*` is the sonic reference state.
For isentropic area, `A*` is the critical area. The gas has a constant `gamma`.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `fanno_density_ratio` | rho/rho* (1) | g (1), M (1) | M > 0 |
| `fanno_friction_parameter` | 4 f L* / D (Fanning factor f) (1) | g (1), M (1) | M > 0 |
| `fanno_pressure_ratio` | p/p* (1) | g (1), M (1) | M > 0 |
| `fanno_temperature_ratio` | T/T* (1) | g (1), M (1) | M >= 0 |
| `fanno_total_pressure_ratio` | p0/p0* (1) | g (1), M (1) | M > 0 |
| `fanno_velocity_ratio` | V/V* (1) | g (1), M (1) | M >= 0 |
| `fanno_mach_from_friction_parameter` | Mach from 4 f L* / D (1) | g (1), 4 f L* / D (1), regime | input >= 0; within chosen branch range |
| `fanno_mach_from_pressure_ratio` | Mach from p/p* (1) | g (1), p/p* (1) | ratio >= 0; within forward range |
| `fanno_mach_from_temperature_ratio` | Mach from T/T* (1) | g (1), T/T* (1) | ratio >= 0; within forward range |
| `fanno_mach_from_total_pressure_ratio` | Mach from p0/p0* (1) | g (1), p0/p0* (1), regime | input >= 0; within chosen branch range |
| `isentropic_area_ratio` | A/A* (1) | g (1), M (1) | M > 0 |
| `isentropic_density_ratio` | rho0/rho (1) | g (1), M (1) | M >= 0 |
| `isentropic_pressure_ratio` | p0/p (1) | g (1), M (1) | M >= 0 |
| `isentropic_temperature_ratio` | T0/T (1) | g (1), M (1) | M >= 0 |
| `isentropic_mach_from_area_ratio` | Mach from A/A* (1) | g (1), A/A* (1), regime | ratio >= 1 |
| `isentropic_mach_from_density_ratio` | Mach from rho0/rho (1) | g (1), rho0/rho (1) | ratio >= 1 |
| `isentropic_mach_from_pressure_ratio` | Mach from p0/p (1) | g (1), p0/p (1) | ratio >= 1 |
| `isentropic_mach_from_temperature_ratio` | Mach from T0/T (1) | g (1), T0/T (1) | ratio >= 1 |
| `normal_shock_density_ratio` | rho2/rho1 (1) | g (1), M (1) | M >= 1 |
| `normal_shock_mach` | Downstream Mach M2 (1) | g (1), M (1) | M >= 1 |
| `normal_shock_pitot_ratio` | p02/p1 (Pitot ratio) (1) | g (1), M (1) | M >= 1 |
| `normal_shock_pressure_ratio` | p2/p1 (1) | g (1), M (1) | M >= 1 |
| `normal_shock_temperature_ratio` | T2/T1 (1) | g (1), M (1) | M >= 1 |
| `normal_shock_total_pressure_ratio` | p02/p01 (1) | g (1), M (1) | M >= 1 |
| `normal_shock_mach_from_density_ratio` | Upstream Mach from rho2/rho1 (1) | g (1), rho2/rho1 (1) | input >= 0; within forward range |
| `normal_shock_mach_from_downstream_mach` | Upstream Mach from M2 (1) | g (1), M2 (1) | input >= 0; within forward range |
| `normal_shock_mach_from_pressure_ratio` | Upstream Mach from p2/p1 (1) | g (1), p2/p1 (1) | input >= 0; within forward range |
| `normal_shock_mach_from_temperature_ratio` | Upstream Mach from T2/T1 (1) | g (1), T2/T1 (1) | input >= 0; within forward range |
| `normal_shock_mach_from_total_pressure_ratio` | Upstream Mach from p02/p01 (1) | g (1), p02/p01 (1) | input >= 0; within forward range |
| `oblique_shock_deflection` | Deflection theta from beta (rad) | g (1), M (1), beta (rad) | M >= 1; 0 < beta <= pi/2; M sin(beta) >= 1 |
| `oblique_shock_downstream_mach` | Downstream Mach from beta (1) | g (1), M (1), beta (rad) | M >= 1; 0 < beta <= pi/2; M sin(beta) >= 1 |
| `oblique_shock_max_deflection` | Maximum deflection theta (rad) | g (1), M (1) | M >= 1 |
| `oblique_shock_max_deflection_wave_angle` | Wave angle at maximum deflection (rad) | g (1), M (1) | M >= 1 |
| `oblique_shock_sonic_deflection` | Deflection at M2 = 1 (rad) | g (1), M (1) | M >= 1 |
| `oblique_shock_sonic_wave_angle` | Wave angle at M2 = 1 (rad) | g (1), M (1) | M >= 1 |
| `oblique_shock_wave_angle` | Wave angle beta from theta (weak or strong) (rad) | g (1), M (1), theta (rad), branch | M >= 1; 0 <= theta <= theta_max |
| `expansion_fan_mach` | Mach after an expansion turn (1) | g (1), M (1), turn (rad) | M >= 1; turn >= 0; nu(M) + turn < nu_max |
| `mach_angle` | Mach angle (rad) | M (1) | M >= 1 |
| `prandtl_meyer_angle` | Prandtl-Meyer angle nu(M) (rad) | g (1), M (1) | M >= 1 |
| `prandtl_meyer_mach` | Mach from nu (1) | g (1), nu (rad) | 0 <= nu < nu_max |
| `prandtl_meyer_max_angle` | Maximum nu as Mach tends to infinity (rad) | g (1) | gamma > 1 |
| `rayleigh_density_ratio` | rho/rho* (1) | g (1), M (1) | M > 0 |
| `rayleigh_pressure_ratio` | p/p* (1) | g (1), M (1) | M >= 0 |
| `rayleigh_temperature_ratio` | T/T* (1) | g (1), M (1) | M >= 0 |
| `rayleigh_total_pressure_ratio` | p0/p0* (1) | g (1), M (1) | M >= 0 |
| `rayleigh_total_temperature_ratio` | T0/T0* (1) | g (1), M (1) | M >= 0 |
| `rayleigh_velocity_ratio` | V/V* (1) | g (1), M (1) | M >= 0 |
| `rayleigh_mach_from_pressure_ratio` | Mach from p/p* (1) | g (1), p/p* (1) | ratio >= 0; within forward range |
| `rayleigh_mach_from_total_pressure_ratio` | Mach from p0/p0* (1) | g (1), p0/p0* (1), regime | ratio >= 0; within chosen branch range |
| `rayleigh_mach_from_total_temperature_ratio` | Mach from T0/T0* (1) | g (1), T0/T0* (1), regime | ratio >= 0; within chosen branch range |

## Errors and input rules

On failure, every function returns the non-exhaustive [Error](src/error.rs) enum:

- `InvalidInput { name, reason }`: NaN, infinity, or an argument outside its input domain.
  The checks follow argument order. `gamma` is first where it is present. `gamma` must be finite and > 1.
  Negative Mach numbers and ratios are invalid. Normal shock, oblique shock and expansion functions
  need M >= 1. Wave angles need 0 < beta <= pi/2.
- `NoValue { reason }`: the inputs are valid, but there is no finite answer. Examples are a ratio that
  the flow cannot reach, a branch outside its range, a detached oblique shock, and overflow of the result type.
  For example, an isentropic inverse ratio in [0, 1) returns `NoValue`, not `InvalidInput`.
- `NoConvergence { reason }`: an inverse solver did not meet its stop rule within its step limit.

The [specifications](spec/) and the module rustdoc give the full domain and branch rules of each function.
For the oblique forward functions, M sin(beta) must be >= 1. Expansion angles must stay below nu_max.
Give `Regime` or `ShockBranch` explicitly when a function takes a branch argument.
The subsonic and supersonic branches meet at M = 1. The weak and strong shocks meet at theta_max.

## Number types

The sealed `Float` trait supports `f32` and `f64`. Select the type with a suffix, for example `1.4_f32`
or `1.4_f64`. All scalar arguments of one call use the same type.
For `no_std`, set `default-features = false` on the dependency. The core crate allocates nothing.
It forbids unsafe code. It uses `libm` for transcendental math.

## Accuracy and validation

The [validation report](docs/validation-report.json) covers 50 functions.
It has 6,653 f64 rows and 6,609 f32 rows. Of these, 1,159 f64 rows and 1,212 f32 rows expect an error.
Route O compares the results with mpmath at 70 digits.
Route S checks the oracle independently (sympy for the oblique wave-angle cubic).
Route X gives 5,390 f64 and 5,305 f32 comparisons with numpy and scipy.
It leaves out float64 references that are not available or not suitable.
Route P checks identities, limits, monotonicity and inverse round trips in the Rust tests.
The report does not count route P separately.
The reported `worst` is the maximum of `|y - o| / (eps * scale)`. It is not a relative-error guarantee.
Each fixture row defines its scale and bound.
There is no comparison with the printed NACA Report 1135 tables or with another gas-dynamics package.
[PLAN.md](PLAN.md) gives the validation limits.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathfluidcompressible`).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

The package `pyrmathfluidcompressible` in `python/` uses ctypes to call the C library
in f64 and f32; see [docs/python.md](docs/python.md).
The PyPI package is `pyrmathfluidcompressible` (`pip install pyrmathfluidcompressible`), a platform wheel with the C library inside.

### C

The repository of this crate also contains a C library over the Rust crate, with f64 and f32 entry points.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module and a JavaScript wrapper with types, in f64 and f32.
Install from npm:

```sh
npm install @ricemath/fluid-compressible
```

Use Node 22 or later.
Status: complete, published on npm. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `fluidcompressible`, standard library only).
Install: `go get ricemath.com/fluid-compressible@latest`.
Documentation: https://pkg.go.dev/ricemath.com/fluid-compressible.
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (FFI::Platypus, f64 and f32).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel over the WebAssembly module.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (double and single).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record the perfect-gas conservation and isentropic relations and
NACA Report 1135 as `read: none`, with `locator: missing`. No source text or printed table was read.
They also cite numpy 2.3.5 and scipy 1.16.3 (`scipy.optimize.brentq`) for route X values only,
with `read: none`. No source code of them was read.
[PROVENANCE.md](PROVENANCE.md) records mpmath 1.3.0, sympy 1.14.0, numpy and scipy as sources of
reference values, with their licences. No upstream gas-dynamics code was ported.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE).

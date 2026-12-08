# ricemath-fluid-compressible

Compute perfect-gas compressible flow in Rust for engineers and scientists: isentropic Mach relations,
normal and oblique shocks (theta-beta-M), Prandtl-Meyer expansion, Fanno friction and Rayleigh heat
addition, with dimensionless ratios and angles in radians.

## What you can compute

The [guide index](docs/guide/index.md) maps common questions to these pages.

- [Compute isentropic ratios and Mach number from nozzle area](docs/guide/isentropic-ratios-and-mach-number.md).
- [Compute normal shock ratios and upstream Mach number](docs/guide/normal-shock-ratios-and-mach-number.md).
- [Compute oblique shock wave angles and deflection](docs/guide/oblique-shock-wave-angle-and-deflection.md).
- [Compute Prandtl-Meyer expansion and Mach angle](docs/guide/prandtl-meyer-expansion-and-mach-angle.md).
- [Compute Fanno flow ratios and friction length](docs/guide/fanno-flow-ratios-and-friction-length.md).
- [Compute Rayleigh flow ratios and Mach number](docs/guide/rayleigh-flow-ratios-and-mach-number.md).

## Install and compute stagnation ratios

Release 0.1.0 is implemented but has not been published to crates.io; `publish = false` remains set.
After the owner publishes, add this dependency to your Cargo manifest:

```toml
[dependencies]
ricemath-fluid-compressible = "0.1.0"
```

For a local checkout now, use a path dependency instead (replace the path with your checkout):

```toml
[dependencies]
ricemath-fluid-compressible = { path = "../ricemath-fluid-compressible" }
```

Compute stagnation-to-static temperature, pressure and density ratios from Mach number.
This example checks the perfect-gas relation between those ratios; use it in a function returning
`Result<(), Error>`.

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

## Function index

All 50 functions below are re-exported at the crate root in [src/lib.rs](src/lib.rs).
Each returns `Result<T, Error>`, with `T` either `f32` or `f64`.
Units `(1)` mean dimensionless: Mach number `M`, specific-heat ratio `g` (`gamma`), and every ratio.
`beta`, `theta`, `nu` and `turn` are angles in radians (`rad`). Inputs are listed in argument order.
`regime` is `Regime::Subsonic` or `Regime::Supersonic`; `branch` is `ShockBranch::Weak` or `Strong`.
Subscript `0` denotes stagnation, `1` upstream, `2` downstream, and `*` the sonic reference state.
For isentropic area, `A*` is the critical area. The gas has constant `gamma`.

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

Every function returns the non-exhaustive [Error](src/error.rs) enum on failure:

- `InvalidInput { name, reason }`: NaN, infinity or an argument outside its input domain.
  Checks follow argument order, with `gamma` first where present; `gamma` must be finite and > 1.
  Negative Mach numbers and ratios are invalid. Normal and oblique shocks and expansion functions
  require M >= 1. Wave angles require 0 < beta <= pi/2.
- `NoValue { reason }`: valid inputs with no finite answer, including unattainable ratios,
  a requested branch outside its range, detached oblique shocks, and overflow of the result type.
  For example, an isentropic inverse ratio in [0, 1) returns `NoValue`, not `InvalidInput`.
- `NoConvergence { reason }`: an inverse solver did not meet its stopping rule within its step limit.

The [specifications](spec/) and module rustdoc give each function's complete domain and branch rules.
For oblique forward functions, M sin(beta) must be >= 1; expansion angles must remain below nu_max.
Use `Regime` or `ShockBranch` explicitly wherever a function takes a branch argument.
Both subsonic and supersonic branches meet at M = 1; weak and strong shocks meet at theta_max.

The sealed `Float` trait supports `f32` and `f64`; select the type with a suffix such as `1.4_f32`
or `1.4_f64`. All scalar arguments of one call use the same type.
For `no_std`, set `default-features = false` on the dependency. The core crate allocates nothing,
forbids unsafe code, and uses `libm` for transcendental math.

## Accuracy and validation

The [validation report](docs/validation-report.json) covers 50 functions: 6,653 f64 rows and 6,609 f32 rows, including 1,159 and 1,212 expected-error rows respectively.
Route O compares results with mpmath at 70 digits; route S independently checks the oracle (sympy for the oblique wave-angle cubic).
Route X supplies 5,390 f64 and 5,305 f32 numpy/scipy comparisons; unavailable or unsuitable float64 references are omitted.
Route P checks identities, limits, monotonicity and inverse round trips in the Rust tests; these are not separate counts in the report.
The reported `worst` is max `|y - o| / (eps * scale)`, not a relative-error guarantee; each fixture row defines its scale and bound.
No comparison with printed NACA Report 1135 tables or another gas-dynamics package has been made; see [PLAN.md](PLAN.md) for validation limits.

## Other languages

The WebAssembly module `wasm/` and the JavaScript wrapper `wasm/js/` give every function to JavaScript in
f64 and f32. The JavaScript wrapper is not published; see [docs/wasm.md](docs/wasm.md).

A pure Go port of every function is in `go/` (package `fluidcompressible`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- [C library](docs/c-api.md): [capi/](capi/) exposes the functions in f64 and f32.
- Perl bindings use FFI::Platypus with the C library in f64 and f32; see [docs/perl.md](docs/perl.md).
- MATLAB/Octave functions call the C library in double and single; see [docs/matlab.md](docs/matlab.md).
- [WebAssembly and JavaScript wrapper](docs/wasm.md): [wasm/](wasm/) supplies the module,
  JavaScript wrapper and type declarations.

## Python

The package `pyrmathfluidcompressible` in `python/` uses ctypes to call the C library
in f64 and f32; see [docs/python.md](docs/python.md).
The PyPI package is `pyrmathfluidcompressible` (`pip install pyrmathfluidcompressible`), a platform wheel with the C library inside.

## Citations and licence

The [specifications](spec/) record the perfect-gas conservation and isentropic relations and
NACA Report 1135 as `read: none`, with `locator: missing`; no source text or printed tables were read.
They also cite numpy 2.3.5 and scipy 1.16.3 (`scipy.optimize.brentq`) for route X values only,
with `read: none` and no source code read.
[PROVENANCE.md](PROVENANCE.md) records mpmath 1.3.0, sympy 1.14.0, numpy and scipy as reference-value
sources, and their licences; no upstream gas-dynamics code was ported.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE).

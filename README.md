# ricemath-fluid-compressible

One-dimensional compressible flow of a perfect gas in Rust for `f32` and `f64`: the isentropic relations,
the normal shock, the oblique shock (theta-beta-M, maximum deflection, sonic point, weak and strong wave
angles), Prandtl-Meyer expansion, Fanno flow (friction) and Rayleigh flow (heat addition), with the inverse
functions that give the Mach number of a ratio. `no_std`, no allocation, no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All 50 functions of release 0.1 are implemented and validated. Release 0.1.0 is ready for the owner
to publish. Nothing is on crates.io yet; the crate keeps `publish = false`. See the
[release checklist](docs/release-checklist-0.1.md) for the owner steps and remaining validation gaps.

Every function is checked against an mpmath oracle at 70 digits (two independent calculations that must
agree), against numpy or scipy in float64, and by properties (the values at Mach 0 and Mach 1, the gas law
between the ratios, round trips of the inverse functions). Forward tolerances are measured for the stated
method; inverse bounds account for root conditioning. The checks are tight enough that the textbook forms
fail where they cancel (gamma near 1, Mach near 1). There is no
comparison with another gas-dynamics package or with the printed tables of NACA Report 1135 yet.

```rust
use ricemath_fluid_compressible::{isentropic_area_ratio, isentropic_pressure_ratio};

let p0_p = isentropic_pressure_ratio(1.4_f64, 2.0).unwrap(); // 7.824...
let a_astar = isentropic_area_ratio(1.4_f64, 2.0).unwrap(); // 1.6875
```

A normal shock at Mach 2 with gamma 1.4 raises the static pressure by a factor of 4.5:

```rust
use ricemath_fluid_compressible::normal_shock_pressure_ratio;

let p2_p1 = normal_shock_pressure_ratio(1.4_f64, 2.0).unwrap();
assert!((p2_p1 - 4.5).abs() < 1e-12);
```

The gas is a perfect gas with a constant ratio of specific heats `gamma` (finite, greater than 1). Every
ratio has no unit; angles are in radians. Where an inverse function has two answers, the caller chooses the
branch (`Regime::Subsonic` or `Regime::Supersonic`, `ShockBranch::Weak` or `ShockBranch::Strong`).

## Functions

Ranges summarize `range_note` and descriptions summarize `summary` in [the specs](spec/).
All inputs must be finite, with `gamma > 1` wherever gamma is an argument. Invalid inputs give
`InvalidInput`. Unattainable ratio or branch values give `NoValue`; a result above the type's largest
value also gives `NoValue`.
See the specs and module docs for the full input and error rules. Angles are in radians.

The last two columns are the largest measured route O errors, copied from
[the validation report](docs/validation-report.json): `|y - o| / (eps * scale)` across the fixture rows,
with each row's scale as defined in the fixture header. These are measured errors, not tolerance bounds
or raw relative errors; the permitted factor `k` depends on the fixture row.

| Function | What it gives | Stated range (short form) | O error f64 | O error f32 |
|---|---|---|---:|---:|
| `fanno_temperature_ratio` | T/T* | M >= 0 | 1.221e0 | 1.213e0 |
| `fanno_pressure_ratio` | p/p* | M > 0 | 9.498e-1 | 1.038e0 |
| `fanno_density_ratio` | rho/rho* | M > 0 | 1.001e0 | 8.912e-1 |
| `fanno_velocity_ratio` | V/V* | M >= 0 | 1.000e0 | 8.003e-1 |
| `fanno_total_pressure_ratio` | p0/p0* | M > 0 | 8.502e-1 | 8.851e-1 |
| `fanno_friction_parameter` | 4 f L* / D (Fanning factor f) | M > 0 | 5.748e0 | 9.266e0 |
| `fanno_mach_from_friction_parameter` | Mach from 4 f L* / D (chosen branch) | input >= 0; within chosen branch range | 2.071e0 | 2.323e0 |
| `fanno_mach_from_total_pressure_ratio` | Mach from p0/p0* (chosen branch) | input >= 0; within chosen branch range | 1.342e1 | 6.124e0 |
| `fanno_mach_from_temperature_ratio` | Mach from T/T* | ratio >= 0; within forward range | 8.696e-1 | 9.995e-1 |
| `fanno_mach_from_pressure_ratio` | Mach from p/p* | ratio >= 0; within forward range | 5.307e-1 | 5.698e-1 |
| `isentropic_temperature_ratio` | T0/T | M >= 0 | 1.000e0 | 7.573e-1 |
| `isentropic_pressure_ratio` | p0/p | M >= 0 | 1.206e0 | 1.285e0 |
| `isentropic_density_ratio` | rho0/rho | M >= 0 | 8.825e-1 | 7.849e-1 |
| `isentropic_area_ratio` | A/A* | M > 0 | 8.502e-1 | 8.851e-1 |
| `isentropic_mach_from_temperature_ratio` | Mach from T0/T | ratio >= 1 | 4.000e-1 | 1.923e-1 |
| `isentropic_mach_from_pressure_ratio` | Mach from p0/p | ratio >= 1 | 1.292e1 | 4.135e0 |
| `isentropic_mach_from_density_ratio` | Mach from rho0/rho | ratio >= 1 | 3.020e0 | 5.028e0 |
| `isentropic_mach_from_area_ratio` | Mach from A/A* (chosen branch) | ratio >= 1 | 1.342e1 | 6.124e0 |
| `normal_shock_mach` | Downstream Mach M2 | M >= 1 | 9.520e-1 | 6.369e-1 |
| `normal_shock_pressure_ratio` | p2/p1 | M >= 1 | 1.594e0 | 8.920e-1 |
| `normal_shock_density_ratio` | rho2/rho1 | M >= 1 | 1.043e0 | 1.043e0 |
| `normal_shock_temperature_ratio` | T2/T1 | M >= 1 | 2.000e0 | 2.303e0 |
| `normal_shock_total_pressure_ratio` | p02/p01 | M >= 1 | 7.292e-1 | 7.493e-1 |
| `normal_shock_pitot_ratio` | p02/p1 (Pitot ratio) | M >= 1 | 1.637e0 | 1.824e0 |
| `normal_shock_mach_from_pressure_ratio` | Upstream Mach from p2/p1 | input >= 0; within forward range | 4.468e-1 | 5.084e-1 |
| `normal_shock_mach_from_density_ratio` | Upstream Mach from rho2/rho1 | input >= 0; within forward range | 6.246e-1 | 5.196e-1 |
| `normal_shock_mach_from_temperature_ratio` | Upstream Mach from T2/T1 | input >= 0; within forward range | 5.461e-1 | 6.519e-1 |
| `normal_shock_mach_from_downstream_mach` | Upstream Mach from M2 | input >= 0; within forward range | 3.957e-1 | 5.000e-1 |
| `normal_shock_mach_from_total_pressure_ratio` | Upstream Mach from p02/p01 | input >= 0; within forward range | 5.238e0 | 2.244e0 |
| `oblique_shock_deflection` | Deflection theta from beta | M >= 1; 0 < beta <= pi/2; M sin(beta) >= 1 | 1.874e1 | 1.269e1 |
| `oblique_shock_downstream_mach` | Downstream Mach from beta | M >= 1; 0 < beta <= pi/2; M sin(beta) >= 1 | 8.048e-1 | 8.114e-1 |
| `oblique_shock_max_deflection` | Maximum deflection theta | M >= 1 | 2.300e0 | 2.126e0 |
| `oblique_shock_max_deflection_wave_angle` | Wave angle at maximum deflection | M >= 1 | 8.782e-1 | 6.302e-1 |
| `oblique_shock_sonic_wave_angle` | Wave angle at M2 = 1 | M >= 1 | 9.287e-1 | 6.742e-1 |
| `oblique_shock_sonic_deflection` | Deflection at M2 = 1 | M >= 1 | 2.264e0 | 2.445e0 |
| `oblique_shock_wave_angle` | Wave angle beta from theta (weak or strong) | M >= 1; 0 <= theta <= theta_max | 1.279e2 | 5.193e1 |
| `prandtl_meyer_angle` | Prandtl-Meyer angle nu(M) | M >= 1 | 2.803e0 | 2.495e0 |
| `prandtl_meyer_max_angle` | Maximum nu as Mach tends to infinity | gamma > 1 | 7.198e-1 | 6.716e-1 |
| `prandtl_meyer_mach` | Mach from nu | 0 <= nu < nu_max | 5.585e-1 | 1.243e0 |
| `expansion_fan_mach` | Mach after an expansion turn | M >= 1; turn >= 0; nu(M) + turn < nu_max | 1.003e0 | 1.267e0 |
| `mach_angle` | Mach angle | M >= 1 | 7.812e-1 | 3.904e-1 |
| `rayleigh_pressure_ratio` | p/p* | M >= 0 | 1.163e0 | 1.392e0 |
| `rayleigh_temperature_ratio` | T/T* | M >= 0 | 3.031e0 | 2.454e0 |
| `rayleigh_density_ratio` | rho/rho* | M > 0 | 1.201e0 | 1.174e0 |
| `rayleigh_velocity_ratio` | V/V* | M >= 0 | 9.991e-1 | 9.957e-1 |
| `rayleigh_total_temperature_ratio` | T0/T0* | M >= 0 | 1.956e0 | 2.500e0 |
| `rayleigh_total_pressure_ratio` | p0/p0* | M >= 0 | 1.492e0 | 1.478e0 |
| `rayleigh_mach_from_total_temperature_ratio` | Mach from T0/T0* (chosen branch) | ratio >= 0; within chosen branch range | 1.344e0 | 1.547e0 |
| `rayleigh_mach_from_total_pressure_ratio` | Mach from p0/p0* (chosen branch) | ratio >= 0; within chosen branch range | 7.550e0 | 8.367e0 |
| `rayleigh_mach_from_pressure_ratio` | Mach from p/p* | ratio >= 0; within forward range | 8.696e-1 | 9.995e-1 |

## C library

The C library `capi/` gives every function to C with the bits of the Rust result.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

The WebAssembly module `wasm/` and the JavaScript wrapper `wasm/js/` give every function to JavaScript in
f64 and f32. The JavaScript wrapper is not published; see [docs/wasm.md](docs/wasm.md).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

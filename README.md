# ricemath-fluid-compressible

One-dimensional compressible flow of a perfect gas in Rust for `f32` and `f64`: the isentropic relations,
the normal shock, the oblique shock (theta-beta-M, maximum deflection, sonic point, weak and strong wave
angles), Prandtl-Meyer expansion, Fanno flow (friction) and Rayleigh flow (heat addition), with the inverse
functions that give the Mach number of a ratio. `no_std`, no allocation, no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the private solver of the inverse functions, the four isentropic
relations, the oracle fixtures of every planned function and the gate. The SkyBuild factory writes the
other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 70 digits (two independent calculations that must
agree), against numpy or scipy in float64, and by properties (the values at Mach 0 and Mach 1, the gas law
between the ratios, round trips of the inverse functions). Each tolerance is measured for the stated method
and is tight enough that the textbook forms fail where they cancel (gamma near 1, Mach near 1). There is no
comparison with another gas-dynamics package or with the printed tables of NACA Report 1135 yet.

```rust
use ricemath_fluid_compressible::{isentropic_area_ratio, isentropic_pressure_ratio};

let p0_p = isentropic_pressure_ratio(1.4_f64, 2.0).unwrap(); // 7.824...
let a_astar = isentropic_area_ratio(1.4_f64, 2.0).unwrap(); // 1.6875
```

The gas is a perfect gas with a constant ratio of specific heats `gamma` (finite, greater than 1). Every
ratio has no unit; angles are in radians. Where an inverse function has two answers, the caller chooses the
branch (`Regime::Subsonic` or `Regime::Supersonic`, `ShockBranch::Weak` or `ShockBranch::Strong`).

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

# Perfect-gas compressible flow how-to guide index

Find the page that computes Mach number, pressure, temperature and density ratios, shock angles,
expansion angles, friction length or heat addition for a perfect gas with this Rust crate.
Ratios and Mach numbers are dimensionless; angles are in radians.

## What you can compute

- [Compute isentropic ratios and Mach number from nozzle area](isentropic-ratios-and-mach-number.md):
  stagnation-to-static ratios, A/A* and their inverses.
- [Compute normal shock ratios and upstream Mach number](normal-shock-ratios-and-mach-number.md):
  jump ratios, downstream Mach number, pitot ratio and the inverses.
- [Compute oblique shock wave angles and deflection](oblique-shock-wave-angle-and-deflection.md):
  theta-beta-M, weak and strong solutions and shock detachment.
- [Compute Prandtl-Meyer expansion and Mach angle](prandtl-meyer-expansion-and-mach-angle.md):
  expansion fan Mach number, nu(M) and the Mach angle.
- [Compute Fanno flow ratios and friction length](fanno-flow-ratios-and-friction-length.md):
  adiabatic duct flow with friction, 4 f L* / D and the inverses.
- [Compute Rayleigh flow ratios and Mach number](rayleigh-flow-ratios-and-mach-number.md):
  frictionless duct flow with heat addition and thermal choking.

## Measured inputs

- [Compute a result from measured numbers with an uncertainty](numbers-with-an-uncertainty.md):
  an optional later step; the plain calls on the pages above do not change.

## Other languages

- [C library](../c-api.md): call the functions from C in f64 and f32.
- [WebAssembly and JavaScript wrapper](../wasm.md): call the functions from JavaScript.

## Which function do I need?

| Question or synonym | Function | Page |
|---|---|---|
| Stagnation (total) to static pressure or temperature ratio | `isentropic_pressure_ratio`, `isentropic_temperature_ratio` | [Isentropic](isentropic-ratios-and-mach-number.md) |
| Nozzle area ratio A/A*; exit Mach number of a converging-diverging (de Laval) nozzle | `isentropic_area_ratio`, `isentropic_mach_from_area_ratio` | [Isentropic](isentropic-ratios-and-mach-number.md) |
| Mach number from p0/p | `isentropic_mach_from_pressure_ratio` | [Isentropic](isentropic-ratios-and-mach-number.md) |
| Pressure jump or downstream Mach number across a normal shock | `normal_shock_pressure_ratio`, `normal_shock_mach` | [Normal shock](normal-shock-ratios-and-mach-number.md) |
| Total pressure loss across a shock | `normal_shock_total_pressure_ratio` | [Normal shock](normal-shock-ratios-and-mach-number.md) |
| Supersonic pitot tube, Rayleigh pitot ratio | `normal_shock_pitot_ratio` | [Normal shock](normal-shock-ratios-and-mach-number.md) |
| Shock wave angle on a wedge or compression corner (theta-beta-M, beta) | `oblique_shock_wave_angle` | [Oblique shock](oblique-shock-wave-angle-and-deflection.md) |
| Largest turning angle before the shock detaches | `oblique_shock_max_deflection` | [Oblique shock](oblique-shock-wave-angle-and-deflection.md) |
| Mach number after an expansion corner (expansion fan) | `expansion_fan_mach` | [Prandtl-Meyer](prandtl-meyer-expansion-and-mach-angle.md) |
| Prandtl-Meyer function nu(M) and its inverse | `prandtl_meyer_angle`, `prandtl_meyer_mach` | [Prandtl-Meyer](prandtl-meyer-expansion-and-mach-angle.md) |
| Mach cone half-angle, Mach wave angle | `mach_angle` | [Prandtl-Meyer](prandtl-meyer-expansion-and-mach-angle.md) |
| Pipe or duct flow with friction, friction choking, maximum duct length | `fanno_friction_parameter`, `fanno_mach_from_friction_parameter` | [Fanno](fanno-flow-ratios-and-friction-length.md) |
| Duct flow with heating or combustion, thermal choking | `rayleigh_total_temperature_ratio`, `rayleigh_mach_from_total_temperature_ratio` | [Rayleigh](rayleigh-flow-ratios-and-mach-number.md) |

All functions are in the [function index](../../README.md#function-index).

# X28: conical shocks, variable gamma, shock polars, reflected shocks

A name search of `src/` on 2026-12-15 found none of the four topics. `PLAN.md` lists them under
"Later, not in 0.1", which defers them and does not forbid them. All four are now in the Rust crate
only. All functions are generic over `T: Float` (`f32`, `f64`), use `libm`, allocate nothing and
return `Error`.

| Topic in the task | Status |
|---|---|
| Conical shocks (Taylor-Maccoll) | built: `conical` |
| Real gas / variable gamma | built in part: `vibrational` (thermally perfect gas); the rest left out, see below |
| Shock polars | built: `shock_polar` |
| Reflected shocks | built: `reflection` (regular reflection and end wall) |

## Public functions

The functions are reached through their modules (for example
`ricemath_fluid_compressible::conical::...`). They are not re-exported at the crate root (see below).
Angles are in radians. `gamma > 1`; ratios and Mach numbers have no unit.

```text
conical::ConeFlow<T> { cone_angle, surface_mach, surface_pressure_ratio }   // p_cone / p1
conical::conical_shock_flow_taylor_maccoll(gamma, mach, beta) -> Result<ConeFlow<T>, Error>
conical::conical_shock_max_cone_angle_taylor_maccoll(gamma, mach) -> Result<T, Error>
conical::conical_shock_wave_angle_taylor_maccoll(gamma, mach, cone_angle, branch: ShockBranch) -> Result<T, Error>

shock_polar::shock_polar_velocity(gamma, mach, beta) -> Result<(T, T), Error>   // (u/V1, v/V1)
shock_polar::shock_polar_pressure(gamma, mach, beta) -> Result<(T, T), Error>   // (deflection, p2/p1)

reflection::RegularReflection<T> { deflection, intermediate_mach, reflected_wave_angle,
                                   wall_angle, downstream_mach, pressure_ratio }   // p3 / p1
reflection::oblique_shock_regular_reflection(gamma, mach, incident_beta, branch) -> Result<RegularReflection<T>, Error>
reflection::end_wall_reflected_shock_pressure_ratio(gamma, incident_mach) -> Result<T, Error>   // p5 / p2

vibrational::vibrational_gamma(gamma, theta_v, temperature) -> Result<T, Error>
vibrational::vibrational_isentropic_mach(gamma, theta_v, total_temperature, temperature) -> Result<T, Error>
vibrational::vibrational_isentropic_pressure_ratio(gamma, theta_v, total_temperature, temperature) -> Result<T, Error>
vibrational::VibrationalShock<T> { pressure_ratio, density_ratio, temperature_ratio }
vibrational::vibrational_normal_shock(gamma, theta_v, mach, temperature) -> Result<VibrationalShock<T>, Error>
```

Notes for the other languages:

- `theta_v` is the vibration temperature; the caller gives it, in the unit of the temperatures.
- Errors name the bad input with the existing names: `theta` for `cone_angle`, `value` for
  `theta_v` and the temperatures, `beta` for `incident_beta`, `mach` for `incident_mach`.
- The conical solver takes 4000 Runge-Kutta steps for `f64` and 500 for `f32`. The inverse and the
  maximum call it about 40 to 130 times.
- Tested cone cases: Mach 1.5 to 8, wave angles 20 to 60 degrees. Very thin cones are less accurate.

## C and WebAssembly

All eleven functions, `f64` and `f32`: `capi/include/ricemath_fluid_compressible_x28.h` and
`(await load()).highSpeed` in JavaScript and TypeScript. Tests require the bits of Rust.

## MATLAB, Octave and Excel

MATLAB and Octave wrappers for all eleven functions are in `matlab/generated/`, written by
`tools/matlab/gen_mex.py`; `matlab/tests/test_x28.m` compares them with Rust.
Excel (Office.js and XLL) support for these functions is not built yet.

## Go

All eleven functions are in `go/` (`conical.go`, `polar_reflection.go`, `vibrational.go`), generic over `float32`
and `float64`, with the Go form of each Rust name (for example `ConicalShockFlowTaylorMaccoll`). `go/x28_test.go`
reads `tests/expansion_x28/refs.rs` and requires agreement with Rust to 1e-9 (cones) or 1e-10 to 1e-11 (the rest).

## Python

All eleven functions and their `_f32` twins are in `pyrmathfluidcompressible.high_speed`, over the
pyo3 module when it imports, else ctypes. `python/tests/test_x28.py` requires the status and the
bits of Rust.

## Reference values

`tools/oracle/gen_expansion_x28.py` writes `tests/expansion_x28/refs.rs`: conservation laws solved
with mpmath at 50 digits, and the conical flow integrated with scipy DOP853. The tests are in
`tests/expansion_x28.rs`. No published table was compared (none was read). No GPL or CeCILL code
was read and no data table is in the crate. Every citation in the doc comments is `read: none`.

## Left out, with the reason

- Crate-root re-exports: `tools/check_pages.py` then requires each function on the user pages of
  the other languages. This task changes the Rust crate only.
- `spec/*.yaml` files and fixture rows with the routes O, X and P: they need changes to
  `tools/oracle` formulas, the fixture manifest and `tests/common/`. The separate generator above
  takes the place of route O and route X.
- Equilibrium real gas (dissociation, ionisation): needs species data tables and an equation of
  state that nobody has selected, with clear licences.
- Dense-gas effects (van der Waals and other equations of state): no equation of state is selected.
- Conical, oblique, Prandtl-Meyer, Fanno and Rayleigh flow with variable gamma.
- Mach reflection, three-shock theory and the transition criteria.
- Shock-polar arrays: the caller takes points with `beta` from the Mach angle to pi/2.
- Cones at incidence.
- Approximate cone methods: Taylor-Maccoll solves the inviscid problem itself, so no second method
  is given.

# Compute isentropic ratios and Mach number from nozzle area

Use `isentropic_temperature_ratio`, `isentropic_pressure_ratio`, `isentropic_density_ratio` and
`isentropic_area_ratio` to get the stagnation ratios T0/T, p0/p, rho0/rho and the nozzle area ratio A/A*
of isentropic perfect-gas flow at a Mach number. The `isentropic_mach_from_*` functions invert them.
All values are dimensionless.

## Example: ratios at Mach 2 in air, then Mach from A/A*

Use this in a function returning `Result<(), Error>`.

```rust
use ricemath_fluid_compressible::{
    Error, Regime, isentropic_area_ratio, isentropic_mach_from_area_ratio,
    isentropic_pressure_ratio, isentropic_temperature_ratio,
};
let gamma = 1.4_f64;
let mach = 2.0;
let t0_over_t = isentropic_temperature_ratio(gamma, mach)?;
let p0_over_p = isentropic_pressure_ratio(gamma, mach)?;
let area_ratio = isentropic_area_ratio(gamma, mach)?;
println!("T0/T = {t0_over_t}, p0/p = {p0_over_p}, A/A* = {area_ratio}");
let back = isentropic_mach_from_area_ratio(gamma, area_ratio, Regime::Supersonic)?;
assert!((back - mach).abs() < 1e-9);
Ok::<(), Error>(())
```

Printed: `T0/T = 1.7999999999999998, p0/p = 7.824449066867264, A/A* = 1.6875`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `gamma` | 1 (ratio of specific heats) | finite, > 1 | `InvalidInput` with name `gamma` |
| `mach` | 1 | finite, >= 0 (> 0 for A/A*) | `InvalidInput` with name `mach` |
| `ratio` (inverse) | 1 | finite, >= 0; a ratio below 1 has no Mach number | `InvalidInput` for NaN or negative; `NoValue` for [0, 1) |
| `regime` (A/A* inverse) | `Regime::Subsonic` or `Supersonic` | A/A* = 1 gives Mach 1 on both | none |

## Errors

Handle `Error::InvalidInput { name, reason }` by fixing the named argument.
`Error::NoValue` means the inputs are valid but the result is above the largest value of the type.
Inverse solvers can return `Error::NoConvergence`.

```rust
use ricemath_fluid_compressible::{Error, isentropic_temperature_ratio};
let result = isentropic_temperature_ratio(1.0_f64, 2.0);
assert!(matches!(result, Err(Error::InvalidInput { name: "gamma", .. })));
```

## Accuracy

[docs/validation-report.json](../validation-report.json) compares these functions with mpmath at 70 digits.
The reported `worst` is max |y - o| / (eps * scale), not a relative-error guarantee. For `f64`:
`isentropic_temperature_ratio` 1.000, `isentropic_pressure_ratio` 1.206, `isentropic_density_ratio` 0.8825,
`isentropic_area_ratio` 0.8502, `isentropic_mach_from_area_ratio` 13.42.
For `f32`: 0.7573, 1.285, 0.7849, 0.8851 and 6.124.

## Pitfalls

- `gamma` is the ratio of specific heats (1.4 for air), not the gas constant.
- A/A* is infinite at Mach 0, so `mach` must be > 0 there.
- A/A* is >= 1; pick `Regime` explicitly, because each ratio above 1 has a subsonic and a supersonic Mach number.
- All scalar arguments of one call share one type; `f32` results carry `f32` rounding.

## Related

- [Normal shock ratios](normal-shock-ratios-and-mach-number.md)
- [Prandtl-Meyer expansion](prandtl-meyer-expansion-and-mach-angle.md)
- [Function index](../../README.md#function-index) and [spec/isentropic.yaml](../../spec/isentropic.yaml)

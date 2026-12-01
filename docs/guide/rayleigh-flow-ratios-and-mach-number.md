# Compute Rayleigh flow ratios and Mach number

Use the `rayleigh_*_ratio` functions to get p/p*, T/T*, rho/rho*, V/V*, T0/T0* and p0/p0* of frictionless
flow with heat addition (Rayleigh flow) of a perfect gas in a duct of constant area, and the
`rayleigh_mach_from_*` functions to find the Mach number, for example for thermal choking.
All values are dimensionless. `*` is the sonic state and `0` the stagnation (total) state.

## Compute the exit Mach number after heat addition

Heating multiplies T0/T0* by the stagnation temperature rise T02/T01.
Here air enters at Mach 0.3 and T02/T01 = 2.
Use this in a function returning `Result<(), Error>`.

```rust
use ricemath_fluid_compressible::{
    Error, Regime, rayleigh_mach_from_total_temperature_ratio, rayleigh_pressure_ratio,
    rayleigh_total_temperature_ratio,
};
let gamma = 1.4_f64;
let mach1 = 0.3;
let t02_over_t01 = 2.0;
let inlet = rayleigh_total_temperature_ratio(gamma, mach1)?;
let exit = inlet * t02_over_t01;
let mach2 = rayleigh_mach_from_total_temperature_ratio(gamma, exit, Regime::Subsonic)?;
let p2_over_p1 = rayleigh_pressure_ratio(gamma, mach2)? / rayleigh_pressure_ratio(gamma, mach1)?;
println!("T01/T0* = {inlet}, M2 = {mach2}, p2/p1 = {p2_over_p1}");
assert!(mach2 > mach1 && mach2 < 1.0);
Ok::<(), Error>(())
```

Printed: `T01/T0* = 0.34686041852673294, M2 = 0.5016180382447329, p2/p1 = 0.8326746140045175`.

## Inputs and valid ranges

In the table g is `gamma`. `regime` is `Regime::Subsonic` or `Regime::Supersonic`.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `gamma` | 1 | finite, > 1 | `InvalidInput` with name `gamma` |
| `mach` | 1 | finite, >= 0 (> 0 for rho/rho*) | `InvalidInput` with name `mach` |
| `ratio` = T0/T0* | 1 | subsonic: [0, 1]; supersonic: above (g^2 - 1) / g^2, up to 1 | `NoValue` |
| `ratio` = p0/p0* | 1 | >= 1; subsonic: at most its value at Mach 0 | `NoValue` |
| `ratio` = p/p* | 1 | > 0 and at most g + 1 | `NoValue` |

A negative or non-finite `ratio` is `InvalidInput`.

## Detect thermal choking and other errors

T0/T0* has its maximum 1 at Mach 1. A heat addition that needs T0/T0* above 1 has no answer:
the inverse returns `Error::NoValue`.

```rust
use ricemath_fluid_compressible::{Error, Regime, rayleigh_mach_from_total_temperature_ratio};
let result = rayleigh_mach_from_total_temperature_ratio(1.4_f64, 1.1, Regime::Subsonic);
assert!(matches!(result, Err(Error::NoValue { .. })));
```

`Error::InvalidInput { name, reason }` names the first bad argument, checked in argument order.
The inverse solvers can return `Error::NoConvergence`.

## Check the accuracy

[docs/validation-report.json](../validation-report.json) compares with mpmath at 70 digits.
The reported `worst` is max |y - o| / (eps * scale), not a relative-error guarantee.

| Function | `f64` worst | `f32` worst |
|---|---|---|
| `rayleigh_pressure_ratio` | 1.163 | 1.392 |
| `rayleigh_temperature_ratio` | 3.031 | 2.454 |
| `rayleigh_density_ratio` | 1.201 | 1.174 |
| `rayleigh_velocity_ratio` | 0.9991 | 0.9957 |
| `rayleigh_total_temperature_ratio` | 1.956 | 2.500 |
| `rayleigh_total_pressure_ratio` | 1.492 | 1.478 |
| `rayleigh_mach_from_total_temperature_ratio` | 1.344 | 1.547 |
| `rayleigh_mach_from_total_pressure_ratio` | 7.550 | 8.367 |
| `rayleigh_mach_from_pressure_ratio` | 0.8696 | 0.9995 |

## Avoid common mistakes

- Heat changes the stagnation temperature: use T0/T0*, not T/T*, for the heat added.
- T/T* has its maximum at Mach 1 / sqrt(gamma), not at Mach 1.
- Each T0/T0* or p0/p0* value can have a subsonic and a supersonic Mach number; choose `Regime`.
- Rayleigh flow has no friction. For friction without heat transfer use Fanno flow.

## Related

- [Fanno flow ratios](fanno-flow-ratios-and-friction-length.md)
- [Isentropic ratios](isentropic-ratios-and-mach-number.md)
- [Guide index](index.md)
- [Function index](../../README.md#function-index), [spec/rayleigh.yaml](../../spec/rayleigh.yaml) and
  [spec/rayleigh_inverse.yaml](../../spec/rayleigh_inverse.yaml)

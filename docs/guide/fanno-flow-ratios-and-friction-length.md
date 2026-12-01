# Compute Fanno flow ratios and friction length

Use `fanno_friction_parameter` and the `fanno_*_ratio` functions to get the Fanno parameter 4 f L* / D
and the ratios T/T*, p/p*, rho/rho*, V/V* and p0/p0* of adiabatic flow with friction (Fanno flow) of a
perfect gas in a duct of constant area. The `fanno_mach_from_*` functions find the Mach number.
All values are dimensionless. `*` is the sonic state, L* the duct length to that state, D the hydraulic
diameter and f the Fanning friction factor (the Darcy friction factor is 4 f).

## Compute the exit Mach number of a duct from its inlet Mach number and length

The friction parameter of the exit is the value at the inlet minus 4 f L / D of the duct.
Here the inlet is at Mach 2 in air and 4 f L / D = 0.1.
Use this in a function returning `Result<(), Error>`.

```rust
use ricemath_fluid_compressible::{
    Error, Regime, fanno_friction_parameter, fanno_mach_from_friction_parameter,
    fanno_pressure_ratio,
};
let gamma = 1.4_f64;
let mach1 = 2.0;
let duct = 0.1;
let inlet = fanno_friction_parameter(gamma, mach1)?;
let mach2 = fanno_mach_from_friction_parameter(gamma, inlet - duct, Regime::Supersonic)?;
let p2_over_p1 = fanno_pressure_ratio(gamma, mach2)? / fanno_pressure_ratio(gamma, mach1)?;
println!("4fL*/D = {inlet}, M2 = {mach2}, p2/p1 = {p2_over_p1}");
assert!(mach2 > 1.0 && mach2 < mach1);
Ok::<(), Error>(())
```

Printed: `4fL*/D = 0.3049965025814797, M2 = 1.6919534930013964, p2/p1 = 1.2646687677829576`.

If the duct value is larger than the inlet value, `inlet - duct` is negative and the call returns
`InvalidInput`: the duct is longer than the length to the sonic point (friction choking).

## Inputs and valid ranges

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `gamma` | 1 | finite, > 1 | `InvalidInput` with name `gamma` |
| `mach` | 1 | finite, >= 0 for T/T* and V/V*; > 0 for the other forward functions | `InvalidInput` with name `mach` |
| `value` (4 f L* / D) | 1 | finite, >= 0; supersonic: below (g + 1) / (2 g) ln((g + 1) / (g - 1)) - 1 / g | `InvalidInput` if NaN or negative; `NoValue` at or above the supersonic limit |
| `ratio` = p0/p0* | 1 | finite, >= 1; `regime` selects the branch | `NoValue` for [0, 1) |
| `ratio` = T/T* | 1 | > 0 and at most (g + 1) / 2 | `NoValue` for 0 or above that |
| `ratio` = p/p* | 1 | > 0 | `NoValue` for 0 |

In the table g is `gamma`. A negative or non-finite `ratio` is `InvalidInput`.

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument, checked in argument order.
`Error::NoValue` means the inputs are valid but have no finite answer.
The inverse solvers can return `Error::NoConvergence`.

```rust
use ricemath_fluid_compressible::{Error, Regime, fanno_mach_from_friction_parameter};
let result = fanno_mach_from_friction_parameter(1.4_f64, 1.0, Regime::Supersonic);
assert!(matches!(result, Err(Error::NoValue { .. })));
```

## Check the accuracy

[docs/validation-report.json](../validation-report.json) compares with mpmath at 70 digits.
The reported `worst` is max |y - o| / (eps * scale), not a relative-error guarantee.

| Function | `f64` worst | `f32` worst |
|---|---|---|
| `fanno_temperature_ratio` | 1.221 | 1.213 |
| `fanno_pressure_ratio` | 0.9498 | 1.038 |
| `fanno_density_ratio` | 1.001 | 0.8912 |
| `fanno_velocity_ratio` | 1.000 | 0.8003 |
| `fanno_total_pressure_ratio` | 0.8502 | 0.8851 |
| `fanno_friction_parameter` | 5.748 | 9.266 |
| `fanno_mach_from_friction_parameter` | 2.071 | 2.323 |
| `fanno_mach_from_total_pressure_ratio` | 13.42 | 6.124 |
| `fanno_mach_from_temperature_ratio` | 0.8696 | 0.9995 |
| `fanno_mach_from_pressure_ratio` | 0.5307 | 0.5698 |

## Avoid common mistakes

- A Darcy friction factor is 4 f: do not multiply it by 4 again.
- Friction moves both subsonic and supersonic flow toward Mach 1; choose `Regime` to match the inlet.
- p/p*, rho/rho* and p0/p0* are infinite at Mach 0, so `mach` must be > 0 there.
- Fanno flow is adiabatic. For heat addition without friction use Rayleigh flow.

## Related

- [Rayleigh flow ratios](rayleigh-flow-ratios-and-mach-number.md)
- [Isentropic ratios](isentropic-ratios-and-mach-number.md)
- [Guide index](index.md)
- [Function index](../../README.md#function-index), [spec/fanno.yaml](../../spec/fanno.yaml) and
  [spec/fanno_inverse.yaml](../../spec/fanno_inverse.yaml)

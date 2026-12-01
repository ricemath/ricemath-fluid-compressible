# Compute normal shock ratios and upstream Mach number

Use `normal_shock_mach`, `normal_shock_pressure_ratio`, `normal_shock_density_ratio`,
`normal_shock_temperature_ratio`, `normal_shock_total_pressure_ratio` and `normal_shock_pitot_ratio`
to get the downstream Mach number M2 and the ratios p2/p1, rho2/rho1, T2/T1, p02/p01 and p02/p1
(Rayleigh pitot) across a normal shock in a perfect gas. The `normal_shock_mach_from_*` functions find
the upstream Mach number from a measured ratio. All values are dimensionless.

## Example: Mach 2 shock in air, then upstream Mach from p2/p1

Use this in a function returning `Result<(), Error>`.

```rust
use ricemath_fluid_compressible::{
    Error, normal_shock_mach, normal_shock_mach_from_pressure_ratio,
    normal_shock_pressure_ratio, normal_shock_total_pressure_ratio,
};
let gamma = 1.4_f64;
let mach1 = 2.0;
let m2 = normal_shock_mach(gamma, mach1)?;
let p2_over_p1 = normal_shock_pressure_ratio(gamma, mach1)?;
let p02_over_p01 = normal_shock_total_pressure_ratio(gamma, mach1)?;
println!("M2 = {m2}, p2/p1 = {p2_over_p1}, p02/p01 = {p02_over_p01}");
let upstream = normal_shock_mach_from_pressure_ratio(gamma, p2_over_p1)?;
assert!((upstream - mach1).abs() < 1e-9);
Ok::<(), Error>(())
```

Printed: `M2 = 0.5773502691896257, p2/p1 = 4.5, p02/p01 = 0.7208738614847452`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `gamma` | 1 | finite, > 1 | `InvalidInput` with name `gamma` |
| `mach` (upstream) | 1 | finite, >= 1 | `InvalidInput` with name `mach` |
| `ratio`, `mach2` (inverse) | 1 | finite, >= 0, inside the range of the forward function | `InvalidInput` if NaN or negative; `NoValue` if unattainable |

At Mach 1 every ratio is 1 and M2 = 1.

## Errors

`Error::InvalidInput { name, reason }` names the first bad argument (checked in argument order).
`Error::NoValue` means no finite answer, for example a result above the largest value of the type.
Inverse functions can return `Error::NoConvergence`.

```rust
use ricemath_fluid_compressible::{Error, normal_shock_mach};
let result = normal_shock_mach(1.4_f64, 0.8);
assert!(matches!(result, Err(Error::InvalidInput { name: "mach", .. })));
```

## Accuracy

[docs/validation-report.json](../validation-report.json) compares with mpmath at 70 digits.
The reported `worst` is max |y - o| / (eps * scale), not a relative-error guarantee. For `f64`:
`normal_shock_mach` 0.9520, `normal_shock_pressure_ratio` 1.594, `normal_shock_density_ratio` 1.043,
`normal_shock_temperature_ratio` 2.000, `normal_shock_total_pressure_ratio` 0.7292,
`normal_shock_pitot_ratio` 1.637, `normal_shock_mach_from_pressure_ratio` 0.4468.
For `f32`: 0.6369, 0.8920, 1.043, 2.303, 0.7493, 1.824 and 0.5084.

## Pitfalls

- A normal shock needs a supersonic upstream flow: Mach below 1 is an error, not a rarefaction.
- p02/p01 is a total-pressure loss ratio and is below 1 above Mach 1; do not mix it with p2/p1.
- rho2/rho1 stays below (gamma + 1) / (gamma - 1) for any Mach number.
- M2 and ratios are not angles or pressures: multiply by your own p1 and T1 yourself.

## Related

- [Isentropic ratios](isentropic-ratios-and-mach-number.md)
- [Oblique shock wave angle](oblique-shock-wave-angle-and-deflection.md)
- [Function index](../../README.md#function-index) and [spec/normal_shock.yaml](../../spec/normal_shock.yaml)

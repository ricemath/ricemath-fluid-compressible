# Compute Prandtl-Meyer expansion and Mach angle

Use `prandtl_meyer_angle` for the Prandtl-Meyer function nu(M), `expansion_fan_mach` for the Mach number
after a supersonic flow turns through an expansion fan, and `mach_angle` for the Mach angle mu = asin(1/M).
Angles are in radians; Mach numbers are dimensionless.

## Example: turn Mach 2 air by 10 degrees

Use this in a function returning `Result<(), Error>`.

```rust
use ricemath_fluid_compressible::{
    Error, expansion_fan_mach, mach_angle, prandtl_meyer_angle, prandtl_meyer_mach,
};
let gamma = 1.4_f64;
let nu = prandtl_meyer_angle(gamma, 2.0)?;
let turn = 10.0_f64.to_radians();
let m2 = expansion_fan_mach(gamma, 2.0, turn)?;
let mu = mach_angle(2.0_f64)?;
println!("nu(2) = {} deg, M2 = {m2}, mu = {} deg", nu.to_degrees(), mu.to_degrees());
let back = prandtl_meyer_mach(gamma, nu + turn)?;
assert!((back - m2).abs() < 1e-9);
Ok::<(), Error>(())
```

Printed: `nu(2) = 26.379760813416457 deg, M2 = 2.3848871545930694, mu = 30.000000000000004 deg`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `gamma` | 1 | finite, > 1 | `InvalidInput` with name `gamma` |
| `mach` | 1 | finite, >= 1 | `InvalidInput` with name `mach` |
| `nu`, `turn` | rad | finite, >= 0 | `InvalidInput`; at or above nu_max `NoValue` |

`prandtl_meyer_max_angle(gamma)` gives nu_max, the limit as M goes to infinity.

## Errors

`Error::InvalidInput { name, reason }` names the bad argument. `Error::NoValue` means the total angle
reaches nu_max, so no finite Mach number exists. `prandtl_meyer_mach` can return `Error::NoConvergence`.

```rust
use ricemath_fluid_compressible::{Error, expansion_fan_mach, prandtl_meyer_max_angle};
let nu_max = prandtl_meyer_max_angle(1.4_f64).unwrap();
let result = expansion_fan_mach(1.4_f64, 2.0, nu_max);
assert!(matches!(result, Err(Error::NoValue { .. })));
```

## Accuracy

[docs/validation-report.json](../validation-report.json) compares with mpmath at 70 digits.
The reported `worst` is max |y - o| / (eps * scale), not a relative-error guarantee. For `f64`:
`prandtl_meyer_angle` 2.803, `prandtl_meyer_max_angle` 0.7198, `prandtl_meyer_mach` 0.5585,
`expansion_fan_mach` 1.003, `mach_angle` 0.7812. For `f32`: 2.495, 0.6716, 1.243, 1.267 and 0.3904.

## Pitfalls

- Pass radians, not degrees; convert with `to_radians()`.
- Expansion needs Mach >= 1; the turn adds to nu(M), so a large turn can exceed nu_max.
- `mach_angle` is the wave angle of a weak disturbance, not the Prandtl-Meyer angle.

## Related

- [Isentropic ratios](isentropic-ratios-and-mach-number.md)
- [Oblique shock wave angle](oblique-shock-wave-angle-and-deflection.md)
- [Function index](../../README.md#function-index) and [spec/prandtl_meyer.yaml](../../spec/prandtl_meyer.yaml)

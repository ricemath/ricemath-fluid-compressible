# Compute oblique shock wave angles and deflection

Use `oblique_shock_wave_angle` to find the wave angle beta of an attached oblique shock from the flow
deflection (turn) angle theta and Mach number, on the weak or strong branch (theta-beta-M relation).
`oblique_shock_deflection` and `oblique_shock_downstream_mach` work from beta. Angles are in radians.

## Example: Mach 2 air over a 10 degree wedge

Use this in a function returning `Result<(), Error>`.

```rust
use ricemath_fluid_compressible::{
    Error, ShockBranch, oblique_shock_deflection, oblique_shock_downstream_mach,
    oblique_shock_max_deflection, oblique_shock_wave_angle,
};
let gamma = 1.4_f64;
let mach = 2.0;
let theta = 10.0_f64.to_radians();
let beta = oblique_shock_wave_angle(gamma, mach, theta, ShockBranch::Weak)?;
let m2 = oblique_shock_downstream_mach(gamma, mach, beta)?;
let theta_max = oblique_shock_max_deflection(gamma, mach)?;
println!("beta = {} deg, M2 = {m2}, theta_max = {} deg", beta.to_degrees(), theta_max.to_degrees());
let theta_back = oblique_shock_deflection(gamma, mach, beta)?;
assert!((theta_back - theta).abs() < 1e-9);
assert!(theta < theta_max);
Ok::<(), Error>(())
```

Printed: `beta = 39.31393184481887 deg, M2 = 1.6405222290010812, theta_max = 22.973531760937934 deg`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `gamma` | 1 | finite, > 1 | `InvalidInput` with name `gamma` |
| `mach` | 1 | finite, >= 1 | `InvalidInput` with name `mach` |
| `theta` | rad | finite, >= 0 | `InvalidInput`; above the maximum deflection `NoValue` (detached shock) |
| `beta` | rad | finite, > 0 and <= pi/2 | `InvalidInput`; if M sin(beta) < 1 `NoValue` |
| `branch` | `ShockBranch::Weak` or `Strong` | both meet at theta_max | none |

At theta = 0 the weak branch gives the Mach angle and the strong branch gives pi/2.

## Errors

`Error::InvalidInput { name, reason }` names the bad argument. `Error::NoValue` covers a detached
shock (theta above the maximum) and M sin(beta) < 1. The solver can return `Error::NoConvergence`.

```rust
use ricemath_fluid_compressible::{Error, ShockBranch, oblique_shock_wave_angle};
let result = oblique_shock_wave_angle(1.4_f64, 2.0, 40.0_f64.to_radians(), ShockBranch::Weak);
assert!(matches!(result, Err(Error::NoValue { .. })));
```

## Accuracy

[docs/validation-report.json](../validation-report.json) compares with mpmath at 70 digits (sympy for the
wave-angle cubic). The reported `worst` is max |y - o| / (eps * scale), not a relative-error guarantee.
For `f64`: `oblique_shock_wave_angle` 127.9, `oblique_shock_deflection` 18.74,
`oblique_shock_downstream_mach` 0.8048, `oblique_shock_max_deflection` 2.300. For `f32`: 51.93, 12.69,
0.8114 and 2.126.

## Pitfalls

- Pass radians, not degrees; convert with `to_radians()`.
- Check which branch you need: the weak branch is the usual one for a wedge; the strong shock is rare.
- Downstream Mach can be above 1 (weak) or below 1 (strong).
- Near theta_max the two branches meet and the answer is sensitive to input rounding, more so in `f32`.

## Related

- [Normal shock ratios](normal-shock-ratios-and-mach-number.md)
- [Prandtl-Meyer expansion](prandtl-meyer-expansion-and-mach-angle.md)
- [Function index](../../README.md#function-index), [spec/oblique_shock.yaml](../../spec/oblique_shock.yaml) and [spec/oblique_wave_angle.yaml](../../spec/oblique_wave_angle.yaml)

# ricemath-fluid-compressible

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/vb/README.md)

This library does the arithmetic of gas flow at high speed. Think of air that rushes through a rocket nozzle, a jet engine inlet or a supersonic wind tunnel. At such speeds the air gets squeezed and heated, and simple rules do not work. The library gives you the right formulas, ready to call from your own program. Engineers, students and hobby builders use it. For example, air moves at twice the speed of sound. You call `isentropic_pressure_ratio` and learn that the pressure in the tank that feeds this flow is about 7.8 times the pressure in the flow. The library assumes a perfect gas (a gas with simple, constant properties). Each function checks its inputs and returns an error when an input makes no sense.

This crate calculates one-dimensional compressible flow of a perfect gas with constant `gamma`.
It is for engineers and scientists who write Rust.
It gives isentropic Mach relations, normal and oblique shocks (theta-beta-M), Prandtl-Meyer expansion,
Fanno flow with friction and Rayleigh flow with heat addition.
The formulas are the perfect-gas conservation and isentropic relations, as in NACA Report 1135.
Ratios have no unit, and angles are in radians.

- `no_std`: set `default-features = false`.
- No allocation.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- `f32` and `f64` for every function.
- The same result bits on every platform: all transcendental math goes through `libm`.

## Install

Run this command in your project:

```sh
cargo add ricemath-fluid-compressible
```

Or add this line to Cargo.toml:

```toml
[dependencies]
ricemath-fluid-compressible = "0.1"
```

For `no_std`, use `ricemath-fluid-compressible = { version = "0.1", default-features = false }`.

Supported versions and platforms:

- The crate needs Rust 1.85 or later (edition 2024).
- It works on every platform that Rust supports. It gives the same result bits on each one.
- It works without the standard library (`no_std`) and allocates nothing.

Import a function with a line like this one:

```rust
use ricemath_fluid_compressible::isentropic_pressure_ratio;
```

### Use the library from another language

The repository of this crate also has ports and bindings for other languages. Each page has its own README or guide.

- Python: `pip install pyrmathfluidcompressible`. This is a platform wheel with the C library inside. See [Python guide](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/python.md).
- JavaScript and TypeScript: `npm install @ricemath/fluid-compressible`. Use Node 22 or later. This is a WebAssembly module with types, in `f64` and `f32`. See [WebAssembly guide](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/wasm.md).
- Go: package `fluidcompressible`, standard library only. Install it with `go get ricemath.com/fluid-compressible@v0.1.2`. You can also build it from a checkout of the repository, as the [Go guide](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/go.md) shows.
- C: a static and a shared library with `f64` and `f32` entry points. In a checkout, run `cargo build --release -p ricemath-fluid-compressible-capi`. See the [C guide](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md).
- Perl (FFI::Platypus, `f64` and `f32`): install with `cpanm Math::RiceMath::FluidCompressible`. If the registry does not have this version, build from source using the [Perl guide](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md).
- MATLAB and Octave (double and single): build from a checkout. See the [MATLAB guide](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md).
- Excel: an Office.js add-in over the WebAssembly module, and an XLL add-in for 64-bit Excel for Windows. Build from a checkout. See the [Excel add-in guide](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) and the [XLL guide](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel-xll.md).

## Quick start

This program gets a result. It calculates the stagnation-to-static pressure ratio at Mach 2 for air (`gamma` is 1.4).
Put it in `src/main.rs`.

```rust
use ricemath_fluid_compressible::{Error, isentropic_pressure_ratio};

fn main() -> Result<(), Error> {
    let pressure_ratio = isentropic_pressure_ratio(1.4_f64, 2.0)?;
    println!("p0/p = {pressure_ratio:.4}");
    Ok(())
}
```

```text
p0/p = 7.8244
```

This program shows an error. A `gamma` of 1 is outside the limit (`gamma` must be greater than 1), so the function returns `Error::InvalidInput`.

```rust
use ricemath_fluid_compressible::isentropic_pressure_ratio;

fn main() {
    match isentropic_pressure_ratio(1.0_f64, 2.0) {
        Ok(ratio) => println!("p0/p = {ratio}"),
        Err(error) => println!("error: {error}"),
    }
}
```

```text
error: invalid input gamma: must be finite and greater than 1
```

## Functions

The crate root re-exports all 50 functions below, in [src/lib.rs](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/src/lib.rs).
Each function returns `Result<T, Error>`, where `T` is `f32` or `f64`.
The unit `(1)` means no unit. Mach number `M`, the specific-heat ratio `g` (`gamma`) and all ratios have no unit.
`beta`, `theta`, `nu` and `turn` are angles in radians (`rad`). The inputs are in argument order.
`regime` is `Regime::Subsonic` or `Regime::Supersonic`. `branch` is `ShockBranch::Weak` or `Strong`.
Subscript `0` is stagnation, `1` is upstream, `2` is downstream, and `*` is the sonic reference state.
For isentropic area, `A*` is the critical area. The gas has a constant `gamma`.

### Words to know

- **Mach number:** the speed of the flow divided by the speed of sound in the same gas. Mach 1 is the speed of sound. Below Mach 1 the flow is subsonic. Above Mach 1 it is supersonic.
- **Ratio of specific heats (`gamma`):** a number that tells how the gas stores heat. It is about 1.4 for air. It must be greater than 1.
- **Perfect gas:** a gas with simple properties that do not change with temperature.
- **Stagnation state:** the state of the gas when it is brought to rest without loss. Its values have a zero in the name, for example `p0` and `T0`.
- **Isentropic flow:** flow with no friction, no heat exchange and no shock.
- **Throat:** the narrowest part of a nozzle. The Mach number is 1 there in a choked nozzle.
- **Normal shock:** a thin front that stands square to a supersonic flow. The flow slows down across it.
- **Oblique shock:** a slanted shock front. It forms when supersonic flow meets a wedge or a corner.
- **Wave angle (`beta`):** the angle between a shock and the flow direction.
- **Turning angle (`theta`):** the angle by which a shock turns the flow.
- **Weak and strong shock:** the two shock angles that fit one turn. The weak shock is the usual one.
- **Prandtl-Meyer expansion:** a fan of waves that speeds up a supersonic flow around a convex corner.
- **Mach angle:** the angle of the faint wave that a supersonic flow makes.
- **Fanno flow:** flow in a constant-area duct with friction and no heat exchange.
- **Rayleigh flow:** flow in a constant-area duct with heat exchange and no friction.
- **Subsonic and supersonic branch:** the two possible answers of an inverse function. You choose one with `Regime`.
- **Radian:** a unit of angle. 180 degrees are pi radians.
- **Pitot tube:** a probe that faces the flow and measures its stagnation pressure.
- **Error:** the type that a function returns when it has no answer. `Error::InvalidInput` means that an input is out of range. `Error::NoValue` means that no answer exists. `Error::NoConvergence` means that the solver did not finish.

### Guides

Worked examples from daily work are in [docs/pages/examples.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/examples.md).

The [guide index](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/index.md) connects usual questions to these pages.

The [guide index](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/index.md) connects usual questions to these pages.

- [Isentropic ratios and Mach number from nozzle area](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/isentropic-ratios-and-mach-number.md).
- [Normal shock ratios and upstream Mach number](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/normal-shock-ratios-and-mach-number.md).
- [Oblique shock wave angles and deflection](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/oblique-shock-wave-angle-and-deflection.md).
- [Prandtl-Meyer expansion and Mach angle](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/prandtl-meyer-expansion-and-mach-angle.md).
- [Fanno flow ratios and friction length](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/fanno-flow-ratios-and-friction-length.md).
- [Rayleigh flow ratios and Mach number](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/rayleigh-flow-ratios-and-mach-number.md).

### Function index

Click a name to go to its section.

- [`ExactNumber`](#exactnumber): the input types of the `_ratio` forms: integers of 32 and 64 bits, `Fraction` and a pair of `i64`. Refused, not rounded, when `f64` cannot hold the number.
- [`Fraction`](#fraction): an exact ratio of two `i128` numbers, the exact input of the `_ratio` forms.
- [`isentropic_temperature_ratio_batch`](#isentropic_temperature_ratio_batch): returns Per-lane scalar results; inputs gamma and Mach slices, output slice. Equal lengths; scalar input ranges.
- [`normal_shock_pressure_ratio_batch`](#normal_shock_pressure_ratio_batch): returns Per-lane scalar results; inputs gamma and Mach slices, output slice. Equal lengths; scalar input ranges.
- [`batch_kernel`](#batch_kernel): returns Kernel name; inputs None. Scalar, AVX2 or NEON.
- [`fanno_density_ratio`](#fanno_density_ratio): returns rho/rho* (1); inputs g (1), M (1). M > 0.
- [`fanno_friction_parameter`](#fanno_friction_parameter): returns 4 f L* / D (Fanning factor f) (1); inputs g (1), M (1). M > 0.
- [`fanno_pressure_ratio`](#fanno_pressure_ratio): returns p/p* (1); inputs g (1), M (1). M > 0.
- [`fanno_temperature_ratio`](#fanno_temperature_ratio): returns T/T* (1); inputs g (1), M (1). M >= 0.
- [`fanno_total_pressure_ratio`](#fanno_total_pressure_ratio): returns p0/p0* (1); inputs g (1), M (1). M > 0.
- [`fanno_velocity_ratio`](#fanno_velocity_ratio): returns V/V* (1); inputs g (1), M (1). M >= 0.
- [`fanno_mach_from_friction_parameter`](#fanno_mach_from_friction_parameter): returns Mach from 4 f L* / D (1); inputs g (1), 4 f L* / D (1), regime. Input >= 0; within chosen branch range.
- [`fanno_mach_from_pressure_ratio`](#fanno_mach_from_pressure_ratio): returns Mach from p/p* (1); inputs g (1), p/p* (1). Ratio >= 0; within forward range.
- [`fanno_mach_from_temperature_ratio`](#fanno_mach_from_temperature_ratio): returns Mach from T/T* (1); inputs g (1), T/T* (1). Ratio >= 0; within forward range.
- [`fanno_mach_from_total_pressure_ratio`](#fanno_mach_from_total_pressure_ratio): returns Mach from p0/p0* (1); inputs g (1), p0/p0* (1), regime. Input >= 0; within chosen branch range.
- [`isentropic_area_ratio`](#isentropic_area_ratio): returns A/A* (1); inputs g (1), M (1). M > 0.
- [`isentropic_density_ratio`](#isentropic_density_ratio): returns rho0/rho (1); inputs g (1), M (1). M >= 0.
- [`isentropic_pressure_ratio`](#isentropic_pressure_ratio): returns p0/p (1); inputs g (1), M (1). M >= 0.
- [`isentropic_temperature_ratio`](#isentropic_temperature_ratio): returns T0/T (1); inputs g (1), M (1). M >= 0.
- [`isentropic_mach_from_area_ratio`](#isentropic_mach_from_area_ratio): returns Mach from A/A* (1); inputs g (1), A/A* (1), regime. Ratio >= 1.
- [`isentropic_mach_from_density_ratio`](#isentropic_mach_from_density_ratio): returns Mach from rho0/rho (1); inputs g (1), rho0/rho (1). Ratio >= 1.
- [`isentropic_mach_from_pressure_ratio`](#isentropic_mach_from_pressure_ratio): returns Mach from p0/p (1); inputs g (1), p0/p (1). Ratio >= 1.
- [`isentropic_mach_from_temperature_ratio`](#isentropic_mach_from_temperature_ratio): returns Mach from T0/T (1); inputs g (1), T0/T (1). Ratio >= 1.
- [`normal_shock_density_ratio`](#normal_shock_density_ratio): returns rho2/rho1 (1); inputs g (1), M (1). M >= 1.
- [`normal_shock_mach`](#normal_shock_mach): returns Downstream Mach M2 (1); inputs g (1), M (1). M >= 1.
- [`normal_shock_pitot_ratio`](#normal_shock_pitot_ratio): returns p02/p1 (Pitot ratio) (1); inputs g (1), M (1). M >= 1.
- [`normal_shock_pressure_ratio`](#normal_shock_pressure_ratio): returns p2/p1 (1); inputs g (1), M (1). M >= 1.
- [`normal_shock_temperature_ratio`](#normal_shock_temperature_ratio): returns T2/T1 (1); inputs g (1), M (1). M >= 1.
- [`normal_shock_total_pressure_ratio`](#normal_shock_total_pressure_ratio): returns p02/p01 (1); inputs g (1), M (1). M >= 1.
- [`normal_shock_mach_from_density_ratio`](#normal_shock_mach_from_density_ratio): returns Upstream Mach from rho2/rho1 (1); inputs g (1), rho2/rho1 (1). Input >= 0; within forward range.
- [`normal_shock_mach_from_downstream_mach`](#normal_shock_mach_from_downstream_mach): returns Upstream Mach from M2 (1); inputs g (1), M2 (1). Input >= 0; within forward range.
- [`normal_shock_mach_from_pressure_ratio`](#normal_shock_mach_from_pressure_ratio): returns Upstream Mach from p2/p1 (1); inputs g (1), p2/p1 (1). Input >= 0; within forward range.
- [`normal_shock_mach_from_temperature_ratio`](#normal_shock_mach_from_temperature_ratio): returns Upstream Mach from T2/T1 (1); inputs g (1), T2/T1 (1). Input >= 0; within forward range.
- [`normal_shock_mach_from_total_pressure_ratio`](#normal_shock_mach_from_total_pressure_ratio): returns Upstream Mach from p02/p01 (1); inputs g (1), p02/p01 (1). Input >= 0; within forward range.
- [`oblique_shock_deflection`](#oblique_shock_deflection): returns Deflection theta from beta (rad); inputs g (1), M (1), beta (rad). M >= 1; 0 < beta <= pi/2; M sin(beta) >= 1.
- [`oblique_shock_downstream_mach`](#oblique_shock_downstream_mach): returns Downstream Mach from beta (1); inputs g (1), M (1), beta (rad). M >= 1; 0 < beta <= pi/2; M sin(beta) >= 1.
- [`oblique_shock_max_deflection`](#oblique_shock_max_deflection): returns Maximum deflection theta (rad); inputs g (1), M (1). M >= 1.
- [`oblique_shock_max_deflection_wave_angle`](#oblique_shock_max_deflection_wave_angle): returns Wave angle at maximum deflection (rad); inputs g (1), M (1). M >= 1.
- [`oblique_shock_sonic_deflection`](#oblique_shock_sonic_deflection): returns Deflection at M2 = 1 (rad); inputs g (1), M (1). M >= 1.
- [`oblique_shock_sonic_wave_angle`](#oblique_shock_sonic_wave_angle): returns Wave angle at M2 = 1 (rad); inputs g (1), M (1). M >= 1.
- [`oblique_shock_wave_angle`](#oblique_shock_wave_angle): returns Wave angle beta from theta (weak or strong) (rad); inputs g (1), M (1), theta (rad), branch. M >= 1; 0 <= theta <= theta_max.
- [`expansion_fan_mach`](#expansion_fan_mach): returns Mach after an expansion turn (1); inputs g (1), M (1), turn (rad). M >= 1; turn >= 0; nu(M) + turn < nu_max.
- [`mach_angle`](#mach_angle): returns Mach angle (rad); inputs M (1). M >= 1.
- [`prandtl_meyer_angle`](#prandtl_meyer_angle): returns Prandtl-Meyer angle nu(M) (rad); inputs g (1), M (1). M >= 1.
- [`prandtl_meyer_mach`](#prandtl_meyer_mach): returns Mach from nu (1); inputs g (1), nu (rad). 0 <= nu < nu_max.
- [`prandtl_meyer_max_angle`](#prandtl_meyer_max_angle): returns Maximum nu as Mach tends to infinity (rad); inputs g (1). gamma > 1.
- [`rayleigh_density_ratio`](#rayleigh_density_ratio): returns rho/rho* (1); inputs g (1), M (1). M > 0.
- [`rayleigh_pressure_ratio`](#rayleigh_pressure_ratio): returns p/p* (1); inputs g (1), M (1). M >= 0.
- [`rayleigh_temperature_ratio`](#rayleigh_temperature_ratio): returns T/T* (1); inputs g (1), M (1). M >= 0.
- [`rayleigh_total_pressure_ratio`](#rayleigh_total_pressure_ratio): returns p0/p0* (1); inputs g (1), M (1). M >= 0.
- [`rayleigh_total_temperature_ratio`](#rayleigh_total_temperature_ratio): returns T0/T0* (1); inputs g (1), M (1). M >= 0.
- [`rayleigh_velocity_ratio`](#rayleigh_velocity_ratio): returns V/V* (1); inputs g (1), M (1). M >= 0.
- [`rayleigh_mach_from_pressure_ratio`](#rayleigh_mach_from_pressure_ratio): returns Mach from p/p* (1); inputs g (1), p/p* (1). Ratio >= 0; within forward range.
- [`isothermal_choke_pressure_ratio`](#isothermal_choke_pressure_ratio): returns p1 / p2* at the choke (1); inputs f L / D (1). f L / D >= 0.
- [`isothermal_mass_flux`](#isothermal_mass_flux): returns IsothermalFlow with mass flux (kg/(m^2 s)), outlet pressure (Pa), choked flag; inputs p1 (Pa), p2 (Pa), T (K), R (J/(kg K)), f (Darcy, 1), L (m), D (m). 0 < p2 <= p1.
- [`isothermal_outlet_pressure`](#isothermal_outlet_pressure): returns p2 (Pa); inputs p1 (Pa), G (kg/(m^2 s)), T (K), R (J/(kg K)), f (Darcy, 1), L (m), D (m). G >= 0.
- [`isothermal_inlet_pressure`](#isothermal_inlet_pressure): returns p1 (Pa); inputs p2 (Pa), G (kg/(m^2 s)), T (K), R (J/(kg K)), f (Darcy, 1), L (m), D (m). G >= 0.
- [`adiabatic_mass_flux`](#adiabatic_mass_flux): returns AdiabaticFlow with mass flux (kg/(m^2 s)), Mach numbers, outlet temperature (K), outlet pressure (Pa), choked flag; inputs k (1), p1 (Pa), T1 (K), p2 (Pa), R (J/(kg K)), f L / D (1).
- [`volumetric_flow_at_reference`](#volumetric_flow_at_reference): returns volume flow (m^3/s); inputs mass flow (kg/s), R (J/(kg K)), reference pressure (Pa), reference temperature (K).
- [`rayleigh_mach_from_total_pressure_ratio`](#rayleigh_mach_from_total_pressure_ratio): returns Mach from p0/p0* (1); inputs g (1), p0/p0* (1), regime. Ratio >= 0; within chosen branch range.
- [`rayleigh_mach_from_total_temperature_ratio`](#rayleigh_mach_from_total_temperature_ratio): returns Mach from T0/T0* (1); inputs g (1), T0/T0* (1), regime. Ratio >= 0; within chosen branch range.

### `isentropic_temperature_ratio`

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

**Call:**

```rust
pub fn isentropic_temperature_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** `Ok(T)`: The ratio T0/T, the stagnation temperature over the local temperature (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{isentropic_temperature_ratio};

let result = isentropic_temperature_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(1.7999999999999998)
```

**Method:** Closed formula of the Mach number and gamma.

### `isentropic_pressure_ratio`

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

**Call:**

```rust
pub fn isentropic_pressure_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** `Ok(T)`: The ratio p0/p, the stagnation pressure over the local pressure (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{isentropic_pressure_ratio};

let result = isentropic_pressure_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(7.824449066867264)
```

**Method:** Closed formula of the Mach number and gamma.

### `isentropic_density_ratio`

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

**Call:**

```rust
pub fn isentropic_density_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** `Ok(T)`: The ratio rho0/rho, the stagnation density over the local density (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{isentropic_density_ratio};

let result = isentropic_density_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(4.3469161482595915)
```

**Method:** Closed formula of the Mach number and gamma.

### `isentropic_area_ratio`

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

**Call:**

```rust
pub fn isentropic_area_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** `Ok(T)`: The ratio A/A*, the flow area over the throat area (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{isentropic_area_ratio};

let result = isentropic_area_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(1.6875)
```

**Method:** Closed formula of the Mach number and gamma.

### `isentropic_temperature_ratio_u`

**In plain words:** Gives the same temperature ratio as [isentropic_temperature_ratio](#isentropic_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Call:**

```rust
pub fn isentropic_temperature_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### `isentropic_temperature_ratio_propagate`

**In plain words:** Gives the same temperature ratio as [isentropic_temperature_ratio](#isentropic_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn isentropic_temperature_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### `isentropic_pressure_ratio_u`

**In plain words:** Gives the same pressure ratio as [isentropic_pressure_ratio](#isentropic_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Call:**

```rust
pub fn isentropic_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### `isentropic_pressure_ratio_propagate`

**In plain words:** Gives the same pressure ratio as [isentropic_pressure_ratio](#isentropic_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn isentropic_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### `isentropic_density_ratio_u`

**In plain words:** Gives the same density ratio as [isentropic_density_ratio](#isentropic_density_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Call:**

```rust
pub fn isentropic_density_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### `isentropic_density_ratio_propagate`

**In plain words:** Gives the same density ratio as [isentropic_density_ratio](#isentropic_density_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn isentropic_density_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### `isentropic_area_ratio_u`

**In plain words:** Gives the same area ratio as [isentropic_area_ratio](#isentropic_area_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Call:**

```rust
pub fn isentropic_area_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### `isentropic_area_ratio_propagate`

**In plain words:** Gives the same area ratio as [isentropic_area_ratio](#isentropic_area_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn isentropic_area_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: the area ratio has slope 0 at Mach 1, and every output is available.

### `fanno_temperature_ratio_u`

**In plain words:** Gives the same temperature ratio as [fanno_temperature_ratio](#fanno_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Call:**

```rust
pub fn fanno_temperature_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### `fanno_temperature_ratio_propagate`

**In plain words:** Gives the same temperature ratio as [fanno_temperature_ratio](#fanno_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn fanno_temperature_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### `fanno_pressure_ratio_u`

**In plain words:** Gives the same pressure ratio as [fanno_pressure_ratio](#fanno_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Call:**

```rust
pub fn fanno_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### `fanno_pressure_ratio_propagate`

**In plain words:** Gives the same pressure ratio as [fanno_pressure_ratio](#fanno_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn fanno_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### `fanno_density_ratio_u`

**In plain words:** Gives the same density ratio as [fanno_density_ratio](#fanno_density_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Call:**

```rust
pub fn fanno_density_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### `fanno_density_ratio_propagate`

**In plain words:** Gives the same density ratio as [fanno_density_ratio](#fanno_density_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn fanno_density_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### `fanno_velocity_ratio_u`

**In plain words:** Gives the same velocity ratio as [fanno_velocity_ratio](#fanno_velocity_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Call:**

```rust
pub fn fanno_velocity_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### `fanno_velocity_ratio_propagate`

**In plain words:** Gives the same velocity ratio as [fanno_velocity_ratio](#fanno_velocity_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn fanno_velocity_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### `fanno_total_pressure_ratio_u`

**In plain words:** Gives the same total pressure ratio as [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Call:**

```rust
pub fn fanno_total_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### `fanno_total_pressure_ratio_propagate`

**In plain words:** Gives the same total pressure ratio as [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn fanno_total_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### `fanno_friction_parameter_u`

**In plain words:** Gives the same friction parameter as [fanno_friction_parameter](#fanno_friction_parameter) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

**Call:**

```rust
pub fn fanno_friction_parameter_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### `fanno_friction_parameter_propagate`

**In plain words:** Gives the same friction parameter as [fanno_friction_parameter](#fanno_friction_parameter) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn fanno_friction_parameter_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or `mach` plus or minus 2 standard deviations leaves its range. There is no corner and no jump: every output is available (the slope is 0 at Mach 1 for the total pressure ratio and the friction parameter).

### `isentropic_mach_from_temperature_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

**Call:**

```rust
pub fn isentropic_mach_from_temperature_ratio<T: Float>(
    gamma: T,
    ratio: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): T0/T, the stagnation temperature over the local temperature. It is finite and at least 1.

**Result:** `Ok(T)`: The Mach number (no unit), at least 0. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{
    isentropic_mach_from_temperature_ratio,
};

let result = isentropic_mach_from_temperature_ratio(1.4_f64, 1.8);
println!("{result:?}");
```

```text
Ok(2.0)
```

**Method:** Inverts the closed formula of the temperature ratio.

### `isentropic_mach_from_temperature_ratio_u`

**In plain words:** Gives the same Mach number as [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the stagnation temperature ratio is a measured number.

**Call:**

```rust
pub fn isentropic_mach_from_temperature_ratio_u<T: Float>(
    gamma: Measured<T>,
    value: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or the the temperature ratio plus or minus 2 standard deviations leaves its range. A corner gives the result with the warning; a jump or a point without a finite slope gives the output as unavailable with a reason. See docs/uncertainty-scope.md.

### `isentropic_mach_from_temperature_ratio_propagate`

**In plain words:** Gives the same Mach number as [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn isentropic_mach_from_temperature_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or the the temperature ratio plus or minus 2 standard deviations leaves its range. A corner gives the result with the warning; a jump or a point without a finite slope gives the output as unavailable with a reason. See docs/uncertainty-scope.md.

### `isentropic_mach_from_area_ratio_propagate`

**In plain words:** Gives the same result as [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) (isentropic mach from area ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn isentropic_mach_from_area_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    regime: Regime,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `isentropic_mach_from_area_ratio_u`

**In plain words:** Gives the same result as [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) (isentropic mach from area ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Call:**

```rust
pub fn isentropic_mach_from_area_ratio_u<T: Float>(
    gamma: Measured<T>,
    ratio: Measured<T>,
    regime: Regime,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `isentropic_mach_from_density_ratio_propagate`

**In plain words:** Gives the same result as [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio) (isentropic mach from density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn isentropic_mach_from_density_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `isentropic_mach_from_density_ratio_u`

**In plain words:** Gives the same result as [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio) (isentropic mach from density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Call:**

```rust
pub fn isentropic_mach_from_density_ratio_u<T: Float>(
    gamma: Measured<T>,
    ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_density_ratio_propagate`

**In plain words:** Gives the same result as [normal_shock_density_ratio](#normal_shock_density_ratio) (density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn normal_shock_density_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_density_ratio_u`

**In plain words:** Gives the same result as [normal_shock_density_ratio](#normal_shock_density_ratio) (density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn normal_shock_density_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_mach_from_density_ratio_propagate`

**In plain words:** Gives the same result as [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) (normal shock mach from density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn normal_shock_mach_from_density_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_mach_from_density_ratio_u`

**In plain words:** Gives the same result as [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) (normal shock mach from density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Call:**

```rust
pub fn normal_shock_mach_from_density_ratio_u<T: Float>(
    gamma: Measured<T>,
    ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_mach_from_downstream_mach_propagate`

**In plain words:** Gives the same result as [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) (normal shock mach from downstream mach) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn normal_shock_mach_from_downstream_mach_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_mach_from_downstream_mach_u`

**In plain words:** Gives the same result as [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) (normal shock mach from downstream mach) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach2 are measured numbers.

**Call:**

```rust
pub fn normal_shock_mach_from_downstream_mach_u<T: Float>(
    gamma: Measured<T>,
    mach2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_mach_from_pressure_ratio_propagate`

**In plain words:** Gives the same result as [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) (normal shock mach from pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn normal_shock_mach_from_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `isentropic_mach_from_pressure_ratio_u`

**In plain words:** Gives the same Mach number as [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) (isentropic mach from pressure ratio) and also the standard deviation from the standard deviations of gamma and of the pressure ratio p0/p. The slope is exact and is not finite at ratio = 1, where the call gives an error.

**Call:**

```rust
pub fn isentropic_mach_from_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or the ratio plus or minus 2 standard deviations leaves its range. A corner gives the result with the warning; a jump or a point without a finite slope gives the output as unavailable with a reason. See docs/uncertainty-scope.md.

### `isentropic_mach_from_pressure_ratio_propagate`

**In plain words:** Gives the same Mach number as [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) (isentropic mach from pressure ratio) from arrays of values and standard deviations of gamma and of the pressure ratio p0/p, with an optional correlation. The slope is not finite at ratio = 1, where the call gives an error.

**Call:**

```rust
pub fn isentropic_mach_from_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

### `normal_shock_mach_from_pressure_ratio_u`

**In plain words:** Gives the same result as [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) (normal shock mach from pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Call:**

```rust
pub fn normal_shock_mach_from_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_mach_from_temperature_ratio_propagate`

**In plain words:** Gives the same result as [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) (normal shock mach from temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn normal_shock_mach_from_temperature_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_mach_from_temperature_ratio_u`

**In plain words:** Gives the same result as [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) (normal shock mach from temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Call:**

```rust
pub fn normal_shock_mach_from_temperature_ratio_u<T: Float>(
    gamma: Measured<T>,
    ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_mach_from_total_pressure_ratio_propagate`

**In plain words:** Gives the same result as [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) (normal shock mach from total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn normal_shock_mach_from_total_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At ratio 1 the slope is infinite: `_u` gives the plain value with std_dev 0 when the ratio is exact and an error otherwise; `_propagate` gives an error.

### `normal_shock_mach_from_total_pressure_ratio_u`

**In plain words:** Gives the same result as [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) (normal shock mach from total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Call:**

```rust
pub fn normal_shock_mach_from_total_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At ratio 1 the slope is infinite: `_u` gives the plain value with std_dev 0 when the ratio is exact and an error otherwise; `_propagate` gives an error.

### `normal_shock_mach_propagate`

**In plain words:** Gives the same result as [normal_shock_mach](#normal_shock_mach) (downstream Mach number) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn normal_shock_mach_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_mach_u`

**In plain words:** Gives the same result as [normal_shock_mach](#normal_shock_mach) (downstream Mach number) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn normal_shock_mach_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_pitot_ratio_propagate`

**In plain words:** Gives the same result as [normal_shock_pitot_ratio](#normal_shock_pitot_ratio) (Pitot pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn normal_shock_pitot_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_pitot_ratio_u`

**In plain words:** Gives the same result as [normal_shock_pitot_ratio](#normal_shock_pitot_ratio) (Pitot pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn normal_shock_pitot_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_pressure_ratio_propagate`

**In plain words:** Gives the same result as [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) (static pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn normal_shock_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_pressure_ratio_u`

**In plain words:** Gives the same result as [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) (static pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn normal_shock_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_temperature_ratio_propagate`

**In plain words:** Gives the same result as [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) (temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn normal_shock_temperature_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_temperature_ratio_u`

**In plain words:** Gives the same result as [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) (temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn normal_shock_temperature_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `normal_shock_total_pressure_ratio_propagate`

**In plain words:** Gives the same result as [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) (total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn normal_shock_total_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The plain function changes its expression at Mach 1e6 and at gamma 1.01; within 2 standard deviations of such a seam a small step gives the result with the warning and a raised std_dev, and a large step makes the output unavailable with a reason (a function with one output gives an error).

### `normal_shock_total_pressure_ratio_u`

**In plain words:** Gives the same result as [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) (total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn normal_shock_total_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The plain function changes its expression at Mach 1e6 and at gamma 1.01; within 2 standard deviations of such a seam a small step gives the result with the warning and a raised std_dev, and a large step makes the output unavailable with a reason (a function with one output gives an error).

### `oblique_shock_deflection_propagate`

**In plain words:** Gives the same result as [oblique_shock_deflection](#oblique_shock_deflection) (deflection) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn oblique_shock_deflection_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `oblique_shock_deflection_u`

**In plain words:** Gives the same result as [oblique_shock_deflection](#oblique_shock_deflection) (deflection) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

**Call:**

```rust
pub fn oblique_shock_deflection_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    beta: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `oblique_shock_downstream_mach_propagate`

**In plain words:** Gives the same result as [oblique_shock_downstream_mach](#oblique_shock_downstream_mach) (downstream mach) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn oblique_shock_downstream_mach_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `oblique_shock_downstream_mach_u`

**In plain words:** Gives the same result as [oblique_shock_downstream_mach](#oblique_shock_downstream_mach) (downstream mach) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

**Call:**

```rust
pub fn oblique_shock_downstream_mach_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    beta: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `oblique_shock_max_deflection_propagate`

**In plain words:** Gives the same result as [oblique_shock_max_deflection](#oblique_shock_max_deflection) (largest attached deflection (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn oblique_shock_max_deflection_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `oblique_shock_max_deflection_u`

**In plain words:** Gives the same result as [oblique_shock_max_deflection](#oblique_shock_max_deflection) (largest attached deflection (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn oblique_shock_max_deflection_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `rayleigh_pressure_ratio_propagate`

**In plain words:** Gives the same result as [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) (the pressure ratio p/p*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn rayleigh_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `rayleigh_pressure_ratio_u`

**In plain words:** Gives the same result as [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) (the pressure ratio p/p*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn rayleigh_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `rayleigh_temperature_ratio_propagate`

**In plain words:** Gives the same result as [rayleigh_temperature_ratio](#rayleigh_temperature_ratio) (the temperature ratio T/T*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn rayleigh_temperature_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `rayleigh_temperature_ratio_u`

**In plain words:** Gives the same result as [rayleigh_temperature_ratio](#rayleigh_temperature_ratio) (the temperature ratio T/T*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn rayleigh_temperature_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `rayleigh_density_ratio_propagate`

**In plain words:** Gives the same result as [rayleigh_density_ratio](#rayleigh_density_ratio) (the density ratio rho/rho*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn rayleigh_density_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `rayleigh_density_ratio_u`

**In plain words:** Gives the same result as [rayleigh_density_ratio](#rayleigh_density_ratio) (the density ratio rho/rho*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn rayleigh_density_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `rayleigh_velocity_ratio_propagate`

**In plain words:** Gives the same result as [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) (the velocity ratio V/V*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn rayleigh_velocity_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `rayleigh_velocity_ratio_u`

**In plain words:** Gives the same result as [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) (the velocity ratio V/V*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn rayleigh_velocity_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `conical_shock_flow_taylor_maccoll_propagate`

**In plain words:** Gives the same result as [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll) (the cone angle, surface Mach number and surface pressure ratio of a conical shock) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn conical_shock_flow_taylor_maccoll_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<ConeFlowPropagated<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The surface of the cone is a root of the velocity component Vt, so the slope is the implicit derivative. Each output has its own standard deviation; an output whose slope is not finite is unavailable with a reason, and the others stay. There is no corner and no jump.

### `conical_shock_flow_taylor_maccoll_u`

**In plain words:** Gives the same result as [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll) (the cone angle, surface Mach number and surface pressure ratio of a conical shock) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

**Call:**

```rust
pub fn conical_shock_flow_taylor_maccoll_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    beta: Measured<T>,
) -> Result<ConeFlowUncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The surface of the cone is a root of the velocity component Vt, so the slope is the implicit derivative. Each output has its own standard deviation; an output whose slope is not finite is unavailable with a reason, and the others stay. There is no corner and no jump.

### `conical_shock_max_cone_angle_taylor_maccoll_propagate`

**In plain words:** Gives the same result as [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll) (the largest attached cone half angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn conical_shock_max_cone_angle_taylor_maccoll_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the partial derivative at the wave angle of the largest cone. The search for the peak is not a seam. There is no corner and no jump.

### `conical_shock_max_cone_angle_taylor_maccoll_u`

**In plain words:** Gives the same result as [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll) (the largest attached cone half angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

**Call:**

```rust
pub fn conical_shock_max_cone_angle_taylor_maccoll_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the partial derivative at the wave angle of the largest cone. The search for the peak is not a seam. There is no corner and no jump.

### `conical_shock_wave_angle_taylor_maccoll_propagate`

**In plain words:** Gives the same result as [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll) (the wave angle of a conical shock (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn conical_shock_wave_angle_taylor_maccoll_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    branch: ShockBranch,
) -> Result<Propagated<T, 3>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that is solved. At the largest attached cone the slope is infinite and the output is unavailable. There is no corner and no jump.

### `conical_shock_wave_angle_taylor_maccoll_u`

**In plain words:** Gives the same result as [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll) (the wave angle of a conical shock (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

**Call:**

```rust
pub fn conical_shock_wave_angle_taylor_maccoll_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    cone_angle: Measured<T>,
    branch: ShockBranch,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that is solved. At the largest attached cone the slope is infinite and the output is unavailable. There is no corner and no jump.

### `rayleigh_total_temperature_ratio_propagate`

**In plain words:** Gives the same result as [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) (the total temperature ratio T0/T0*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn rayleigh_total_temperature_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The formula changes its expression at Mach 1. The value does not step there and both slopes are 0, so the standard deviation is the linear one; within 2 standard deviations of Mach 1 the result has the warning `near_limit` (a corner with step 0). There is no jump.

### `rayleigh_total_temperature_ratio_u`

**In plain words:** Gives the same result as [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) (the total temperature ratio T0/T0*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn rayleigh_total_temperature_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The formula changes its expression at Mach 1. The value does not step there and both slopes are 0, so the standard deviation is the linear one; within 2 standard deviations of Mach 1 the result has the warning `near_limit` (a corner with step 0). There is no jump.

### `rayleigh_total_pressure_ratio_propagate`

**In plain words:** Gives the same result as [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) (the total pressure ratio p0/p0*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn rayleigh_total_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `rayleigh_total_pressure_ratio_u`

**In plain words:** Gives the same result as [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) (the total pressure ratio p0/p0*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn rayleigh_total_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `rayleigh_mach_from_total_temperature_ratio_propagate`

**In plain words:** Gives the same result as [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) (the Mach number from the total temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn rayleigh_mach_from_total_temperature_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    regime: Regime,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At ratio 1 (and at ratio 0 on the subsonic branch) the slope is infinite: with an exact ratio the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names `ratio`. There is no corner and no jump.

### `rayleigh_mach_from_total_temperature_ratio_u`

**In plain words:** Gives the same result as [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) (the Mach number from the total temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Call:**

```rust
pub fn rayleigh_mach_from_total_temperature_ratio_u<T: Float>(
    gamma: Measured<T>,
    ratio: Measured<T>,
    regime: Regime,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At ratio 1 (and at ratio 0 on the subsonic branch) the slope is infinite: with an exact ratio the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names `ratio`. There is no corner and no jump.

### `rayleigh_mach_from_total_pressure_ratio_propagate`

**In plain words:** Gives the same result as [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) (the Mach number from the total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn rayleigh_mach_from_total_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    regime: Regime,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At ratio 1 and at the subsonic maximum ratio the slope is infinite: with an exact ratio the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. There is no corner and no jump.

### `rayleigh_mach_from_total_pressure_ratio_u`

**In plain words:** Gives the same result as [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) (the Mach number from the total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Call:**

```rust
pub fn rayleigh_mach_from_total_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    ratio: Measured<T>,
    regime: Regime,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At ratio 1 and at the subsonic maximum ratio the slope is infinite: with an exact ratio the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. There is no corner and no jump.

### `rayleigh_mach_from_pressure_ratio_propagate`

**In plain words:** Gives the same result as [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) (the Mach number from the pressure ratio p/p*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn rayleigh_mach_from_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At the largest ratio (Mach 0) the slope is infinite: with exact inputs the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. There is no corner and no jump.

### `rayleigh_mach_from_pressure_ratio_u`

**In plain words:** Gives the same result as [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) (the Mach number from the pressure ratio p/p*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

**Call:**

```rust
pub fn rayleigh_mach_from_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the equation that the plain call solves. At the largest ratio (Mach 0) the slope is infinite: with exact inputs the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. There is no corner and no jump.

### `end_wall_reflected_shock_pressure_ratio_propagate`

**In plain words:** Gives the same result as [end_wall_reflected_shock_pressure_ratio](#end_wall_reflected_shock_pressure_ratio) (the pressure ratio at the closed end of a tube) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn end_wall_reflected_shock_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `end_wall_reflected_shock_pressure_ratio_u`

**In plain words:** Gives the same result as [end_wall_reflected_shock_pressure_ratio](#end_wall_reflected_shock_pressure_ratio) (the pressure ratio at the closed end of a tube) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, incident_mach are measured numbers.

**Call:**

```rust
pub fn end_wall_reflected_shock_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    incident_mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `shock_polar_velocity_propagate`

**In plain words:** Gives the same result as [shock_polar_velocity](#shock_polar_velocity) (the two velocity values of the shock polar) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn shock_polar_velocity_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<ShockPolarVelocityPropagated<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Each output has its own standard deviation, or is unavailable with a reason. There is no corner and no jump.

### `shock_polar_velocity_u`

**In plain words:** Gives the same result as [shock_polar_velocity](#shock_polar_velocity) (the two velocity values of the shock polar) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

**Call:**

```rust
pub fn shock_polar_velocity_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    beta: Measured<T>,
) -> Result<ShockPolarVelocityUncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Each output has its own standard deviation, or is unavailable with a reason. There is no corner and no jump.

### `shock_polar_pressure_propagate`

**In plain words:** Gives the same result as [shock_polar_pressure](#shock_polar_pressure) (the deflection and the pressure ratio of the shock polar) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn shock_polar_pressure_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<ShockPolarPressurePropagated<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Each output has its own standard deviation, or is unavailable with a reason. There is no corner and no jump.

### `shock_polar_pressure_u`

**In plain words:** Gives the same result as [shock_polar_pressure](#shock_polar_pressure) (the deflection and the pressure ratio of the shock polar) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

**Call:**

```rust
pub fn shock_polar_pressure_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    beta: Measured<T>,
) -> Result<ShockPolarPressureUncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Each output has its own standard deviation, or is unavailable with a reason. There is no corner and no jump.

### `oblique_shock_regular_reflection_propagate`

**In plain words:** Gives the same result as [oblique_shock_regular_reflection](#oblique_shock_regular_reflection) (the state after a regular reflection of an oblique shock) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn oblique_shock_regular_reflection_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    branch: ShockBranch,
) -> Result<RegularReflectionPropagated<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The reflected wave angle is the implicit derivative of the deflection equation. At the largest attached turn of the second shock the slope is infinite and the outputs that depend on it are unavailable with a reason; the other outputs stay. The result has the warning `near_limit` naming `mach` when the Mach number between the shocks comes within 2 standard deviations of 1. There is no corner and no jump.

### `oblique_shock_regular_reflection_u`

**In plain words:** Gives the same result as [oblique_shock_regular_reflection](#oblique_shock_regular_reflection) (the state after a regular reflection of an oblique shock) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, incident_beta are measured numbers.

**Call:**

```rust
pub fn oblique_shock_regular_reflection_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    incident_beta: Measured<T>,
    branch: ShockBranch,
) -> Result<RegularReflectionUncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The reflected wave angle is the implicit derivative of the deflection equation. At the largest attached turn of the second shock the slope is infinite and the outputs that depend on it are unavailable with a reason; the other outputs stay. The result has the warning `near_limit` naming `mach` when the Mach number between the shocks comes within 2 standard deviations of 1. There is no corner and no jump.

### `vibrational_gamma_propagate`

**In plain words:** Gives the same result as [vibrational_gamma](#vibrational_gamma) (the ratio of specific heats of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn vibrational_gamma_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `vibrational_gamma_u`

**In plain words:** Gives the same result as [vibrational_gamma](#vibrational_gamma) (the ratio of specific heats of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, temperature are measured numbers.

**Call:**

```rust
pub fn vibrational_gamma_u<T: Float>(
    gamma: Measured<T>,
    theta_v: Measured<T>,
    temperature: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `vibrational_isentropic_mach_propagate`

**In plain words:** Gives the same result as [vibrational_isentropic_mach](#vibrational_isentropic_mach) (the Mach number from the static and the total temperature of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn vibrational_isentropic_mach_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At equal temperatures the Mach number is 0 and its slope is infinite: with exact inputs the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. The result has the warning `near_limit` when the temperature comes within 2 standard deviations of the total temperature. There is no corner and no jump.

### `vibrational_isentropic_mach_u`

**In plain words:** Gives the same result as [vibrational_isentropic_mach](#vibrational_isentropic_mach) (the Mach number from the static and the total temperature of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, total_temperature, temperature are measured numbers.

**Call:**

```rust
pub fn vibrational_isentropic_mach_u<T: Float>(
    gamma: Measured<T>,
    theta_v: Measured<T>,
    total_temperature: Measured<T>,
    temperature: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At equal temperatures the Mach number is 0 and its slope is infinite: with exact inputs the plain value with standard deviation 0 comes back, otherwise the output is unavailable and the reason names the input. The result has the warning `near_limit` when the temperature comes within 2 standard deviations of the total temperature. There is no corner and no jump.

### `vibrational_isentropic_pressure_ratio_propagate`

**In plain words:** Gives the same result as [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio) (the isentropic pressure ratio of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn vibrational_isentropic_pressure_ratio_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The result has the warning `near_limit` when the temperature comes within 2 standard deviations of the total temperature. There is no corner and no jump.

### `vibrational_isentropic_pressure_ratio_u`

**In plain words:** Gives the same result as [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio) (the isentropic pressure ratio of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, total_temperature, temperature are measured numbers.

**Call:**

```rust
pub fn vibrational_isentropic_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    theta_v: Measured<T>,
    total_temperature: Measured<T>,
    temperature: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The result has the warning `near_limit` when the temperature comes within 2 standard deviations of the total temperature. There is no corner and no jump.

### `vibrational_normal_shock_propagate`

**In plain words:** Gives the same result as [vibrational_normal_shock](#vibrational_normal_shock) (the three ratios across a normal shock in the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn vibrational_normal_shock_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<VibrationalShockPropagated<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the energy equation. At Mach 1 the slope is the physical right derivative. There is no corner and no jump.

### `vibrational_normal_shock_u`

**In plain words:** Gives the same result as [vibrational_normal_shock](#vibrational_normal_shock) (the three ratios across a normal shock in the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, mach, temperature are measured numbers.

**Call:**

```rust
pub fn vibrational_normal_shock_u<T: Float>(
    gamma: Measured<T>,
    theta_v: Measured<T>,
    mach: Measured<T>,
    temperature: Measured<T>,
) -> Result<VibrationalShockUncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The slope is the implicit derivative of the energy equation. At Mach 1 the slope is the physical right derivative. There is no corner and no jump.

### `prandtl_meyer_angle_propagate`

**In plain words:** Gives the same result as [prandtl_meyer_angle](#prandtl_meyer_angle) (the Prandtl-Meyer angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn prandtl_meyer_angle_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The plain function changes its expression at Mach sqrt(5)/2. Within 2 standard deviations of that Mach number the result has the warning `near_limit` and its standard deviation grows by the step of the value (a corner); when the step is larger than 0.01 times the standard deviation the output is unavailable (a jump).

### `prandtl_meyer_angle_u`

**In plain words:** Gives the same result as [prandtl_meyer_angle](#prandtl_meyer_angle) (the Prandtl-Meyer angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn prandtl_meyer_angle_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The plain function changes its expression at Mach sqrt(5)/2. Within 2 standard deviations of that Mach number the result has the warning `near_limit` and its standard deviation grows by the step of the value (a corner); when the step is larger than 0.01 times the standard deviation the output is unavailable (a jump).

### `prandtl_meyer_max_angle_propagate`

**In plain words:** Gives the same result as [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) (the largest Prandtl-Meyer angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn prandtl_meyer_max_angle_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `prandtl_meyer_max_angle_u`

**In plain words:** Gives the same result as [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) (the largest Prandtl-Meyer angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma are measured numbers.

**Call:**

```rust
pub fn prandtl_meyer_max_angle_u<T: Float>(
    gamma: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. Every output is available; there is no corner and no jump.

### `prandtl_meyer_mach_propagate`

**In plain words:** Gives the same result as [prandtl_meyer_mach](#prandtl_meyer_mach) (the Mach number for a Prandtl-Meyer angle) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn prandtl_meyer_mach_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At nu = 0 the slope in nu is infinite, so an uncertain nu there gives no result. The angle formula has a seam at Mach sqrt(5)/2: near it the result is a corner or a jump as for the angle.

### `prandtl_meyer_mach_u`

**In plain words:** Gives the same result as [prandtl_meyer_mach](#prandtl_meyer_mach) (the Mach number for a Prandtl-Meyer angle) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, nu are measured numbers.

**Call:**

```rust
pub fn prandtl_meyer_mach_u<T: Float>(
    gamma: Measured<T>,
    nu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At nu = 0 the slope in nu is infinite, so an uncertain nu there gives no result. The angle formula has a seam at Mach sqrt(5)/2: near it the result is a corner or a jump as for the angle.

### `expansion_fan_mach_propagate`

**In plain words:** Gives the same result as [expansion_fan_mach](#expansion_fan_mach) (the Mach number after an expansion turn) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn expansion_fan_mach_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The angle formula has a seam at Mach sqrt(5)/2, for the input and for the output Mach number: near it the result is a corner or a jump as for the angle. At Mach 1 with no turn the slope in turn is infinite.

### `expansion_fan_mach_u`

**In plain words:** Gives the same result as [expansion_fan_mach](#expansion_fan_mach) (the Mach number after an expansion turn) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, turn are measured numbers.

**Call:**

```rust
pub fn expansion_fan_mach_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    turn: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The angle formula has a seam at Mach sqrt(5)/2, for the input and for the output Mach number: near it the result is a corner or a jump as for the angle. At Mach 1 with no turn the slope in turn is infinite.

### `mach_angle_propagate`

**In plain words:** Gives the same result as [mach_angle](#mach_angle) (the Mach angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn mach_angle_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope is infinite: an uncertain Mach number there gives no result.

### `mach_angle_u`

**In plain words:** Gives the same result as [mach_angle](#mach_angle) (the Mach angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when mach are measured numbers.

**Call:**

```rust
pub fn mach_angle_u<T: Float>(
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope is infinite: an uncertain Mach number there gives no result.

### `oblique_shock_max_deflection_wave_angle_propagate`

**In plain words:** Gives the same result as [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) (the wave angle of the largest attached deflection (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn oblique_shock_max_deflection_wave_angle_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope in Mach is infinite: an uncertain Mach number there gives no result. The formula has no seam.

### `oblique_shock_max_deflection_wave_angle_u`

**In plain words:** Gives the same result as [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) (the wave angle of the largest attached deflection (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn oblique_shock_max_deflection_wave_angle_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope in Mach is infinite: an uncertain Mach number there gives no result. The formula has no seam.

### `oblique_shock_sonic_wave_angle_propagate`

**In plain words:** Gives the same result as [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) (the wave angle at which the flow behind the shock is at Mach 1 (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn oblique_shock_sonic_wave_angle_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope in Mach is infinite: an uncertain Mach number there gives no result. The formula has no seam.

### `oblique_shock_sonic_wave_angle_u`

**In plain words:** Gives the same result as [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) (the wave angle at which the flow behind the shock is at Mach 1 (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn oblique_shock_sonic_wave_angle_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. At Mach 1 the slope in Mach is infinite: an uncertain Mach number there gives no result. The formula has no seam.

### `oblique_shock_sonic_deflection_propagate`

**In plain words:** Gives the same result as [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) (the deflection at which the flow behind the shock is at Mach 1 (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn oblique_shock_sonic_deflection_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The formula has no seam; at Mach 1 the slope is 0. Every output is available; there is no corner and no jump.

### `oblique_shock_sonic_deflection_u`

**In plain words:** Gives the same result as [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) (the deflection at which the flow behind the shock is at Mach 1 (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

**Call:**

```rust
pub fn oblique_shock_sonic_deflection_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The formula has no seam; at Mach 1 the slope is 0. Every output is available; there is no corner and no jump.

### `oblique_shock_wave_angle_propagate`

**In plain words:** Gives the same result as [oblique_shock_wave_angle](#oblique_shock_wave_angle) (the wave angle (radians) for a deflection) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn oblique_shock_wave_angle_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    branch: ShockBranch,
) -> Result<Propagated<T, 3>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The derivative is the implicit derivative of the equation that is solved. The range of theta ends at the largest attached deflection; nearer than 2 standard deviations gives the warning. The formula has no seam; the branch stays a plain argument.

### `oblique_shock_wave_angle_u`

**In plain words:** Gives the same result as [oblique_shock_wave_angle](#oblique_shock_wave_angle) (the wave angle (radians) for a deflection) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, theta are measured numbers.

**Call:**

```rust
pub fn oblique_shock_wave_angle_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
    theta: Measured<T>,
    branch: ShockBranch,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when an input plus or minus 2 standard deviations leaves its range. The derivative is the implicit derivative of the equation that is solved. The range of theta ends at the largest attached deflection; nearer than 2 standard deviations gives the warning. The formula has no seam; the branch stays a plain argument.

### `isentropic_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

**Call:**

```rust
pub fn isentropic_mach_from_pressure_ratio<T: Float>(
    gamma: T,
    ratio: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): p0/p, the stagnation pressure over the local pressure. It is finite and at least 1.

**Result:** `Ok(T)`: The Mach number (no unit), at least 0. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{isentropic_mach_from_pressure_ratio};

let result = isentropic_mach_from_pressure_ratio(1.4_f64, 7.8);
println!("{result:?}");
```

```text
Ok(1.9979880056720705)
```

**Method:** Inverts the closed formula of the pressure ratio.

### `isentropic_mach_from_density_ratio`

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

**Call:**

```rust
pub fn isentropic_mach_from_density_ratio<T: Float>(
    gamma: T,
    ratio: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): rho0/rho, the stagnation density over the local density. It is finite and at least 1.

**Result:** `Ok(T)`: The Mach number (no unit), at least 0. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{isentropic_mach_from_density_ratio};

let result = isentropic_mach_from_density_ratio(1.4_f64, 4.3);
println!("{result:?}");
```

```text
Ok(1.9902308310533225)
```

**Method:** Inverts the closed formula of the density ratio.

### `isentropic_mach_from_area_ratio`

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

**Call:**

```rust
pub fn isentropic_mach_from_area_ratio<T: Float>(
    gamma: T,
    ratio: T,
    regime: Regime,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): A/A*, the flow area over the throat area. It is finite and at least 1.
- `regime` (`Regime`, choice): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. Limits: none.

**Result:** `Ok(T)`: The Mach number (no unit) on the branch that you chose. On failure the result is `Err(Error)`.

**Types used:** `Regime` is a public enum with two variants. `Regime::Subsonic` selects the answer below Mach 1. `Regime::Supersonic` selects the answer above Mach 1. The two answers meet at Mach 1.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.
- The solver does not finish (`Error::NoConvergence`). What to correct: report the inputs in an issue, because this error should be rare.

**Example:**

```rust
use ricemath_fluid_compressible::{
    isentropic_mach_from_area_ratio, Regime,
};

let result =
    isentropic_mach_from_area_ratio(1.4_f64, 2.0, Regime::Supersonic);
println!("{result:?}");
```

```text
Ok(2.1971981216521863)
```

**Method:** Finds the root of the area ratio formula with a bracketing solver on the chosen branch.

### `normal_shock_mach`

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

**Call:**

```rust
pub fn normal_shock_mach<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** `Ok(T)`: The ratio the Mach number after the shock (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{normal_shock_mach};

let result = normal_shock_mach(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.5773502691896257)
```

**Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_pressure_ratio`

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

**Call:**

```rust
pub fn normal_shock_pressure_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** `Ok(T)`: The ratio p2/p1, the pressure after the shock over the pressure before it (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{normal_shock_pressure_ratio};

let result = normal_shock_pressure_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(4.5)
```

**Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_density_ratio`

**In plain words:** Tells you how much denser the gas gets across a straight shock.

**Call:**

```rust
pub fn normal_shock_density_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** `Ok(T)`: The ratio rho2/rho1, the density after the shock over the density before it (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{normal_shock_density_ratio};

let result = normal_shock_density_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(2.666666666666667)
```

**Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_temperature_ratio`

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

**Call:**

```rust
pub fn normal_shock_temperature_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** `Ok(T)`: The ratio T2/T1, the temperature after the shock over the temperature before it (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{normal_shock_temperature_ratio};

let result = normal_shock_temperature_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(1.6874999999999998)
```

**Method:** Closed formula, the pressure ratio divided by the density ratio.

### `normal_shock_total_pressure_ratio`

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

**Call:**

```rust
pub fn normal_shock_total_pressure_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** `Ok(T)`: The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{normal_shock_total_pressure_ratio};

let result = normal_shock_total_pressure_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.7208738614847452)
```

**Method:** Closed formula of the Mach number before the shock and gamma. A very small result becomes zero.

### `normal_shock_pitot_ratio`

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

**Call:**

```rust
pub fn normal_shock_pitot_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** `Ok(T)`: The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{normal_shock_pitot_ratio};

let result = normal_shock_pitot_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(5.640440812823318)
```

**Method:** Closed formula of the Mach number before the shock and gamma.

### `normal_shock_mach_from_pressure_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

**Call:**

```rust
pub fn normal_shock_mach_from_pressure_ratio<T: Float>(
    gamma: T,
    ratio: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): p2/p1, the pressure after the shock over that before it. It is finite and at least 1.

**Result:** `Ok(T)`: The Mach number before the shock (no unit), at least 1. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{
    normal_shock_mach_from_pressure_ratio,
};

let result = normal_shock_mach_from_pressure_ratio(1.4_f64, 4.5);
println!("{result:?}");
```

```text
Ok(2.0)
```

**Method:** Inverts the closed formula of the pressure ratio.

### `normal_shock_mach_from_density_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

**Call:**

```rust
pub fn normal_shock_mach_from_density_ratio<T: Float>(
    gamma: T,
    ratio: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): rho2/rho1, the density after the shock over that before it. It is finite, at least 1 and below (gamma + 1) / (gamma - 1).

**Result:** `Ok(T)`: The Mach number before the shock (no unit), at least 1. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio outside the range gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{normal_shock_mach_from_density_ratio};

let result = normal_shock_mach_from_density_ratio(1.4_f64, 2.5);
println!("{result:?}");
```

```text
Ok(1.889822365046136)
```

**Method:** Inverts the closed formula of the density ratio.

### `normal_shock_mach_from_temperature_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

**Call:**

```rust
pub fn normal_shock_mach_from_temperature_ratio<T: Float>(
    gamma: T,
    ratio: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): T2/T1, the temperature after the shock over that before it (absolute temperatures). It is finite and at least 1.

**Result:** `Ok(T)`: The Mach number before the shock (no unit), at least 1. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{
    normal_shock_mach_from_temperature_ratio,
};

let result = normal_shock_mach_from_temperature_ratio(1.4_f64, 1.7);
println!("{result:?}");
```

```text
Ok(2.0153357931184264)
```

**Method:** Inverts the closed formula of the temperature ratio.

### `normal_shock_mach_from_downstream_mach`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

**Call:**

```rust
pub fn normal_shock_mach_from_downstream_mach<T: Float>(
    gamma: T,
    mach2: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach2` (`f32` or `f64`, no unit): the Mach number after the shock. It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1.

**Result:** `Ok(T)`: The Mach number before the shock (no unit), at least 1. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach2` is outside its allowed range (`Error::InvalidInput`). A `mach2` outside the interval gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{
    normal_shock_mach_from_downstream_mach,
};

let result = normal_shock_mach_from_downstream_mach(1.4_f64, 0.6);
println!("{result:?}");
```

```text
Ok(1.877848713148555)
```

**Method:** Inverts the closed formula of the downstream Mach number.

### `normal_shock_mach_from_total_pressure_ratio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

**Call:**

```rust
pub fn normal_shock_mach_from_total_pressure_ratio<T: Float>(
    gamma: T,
    ratio: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): p02/p01, the stagnation pressure after the shock over that before it. It is finite, above 0 and at most 1.

**Result:** `Ok(T)`: The Mach number before the shock (no unit), at least 1. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio of 0 or above 1 gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.
- The solver does not finish (`Error::NoConvergence`). What to correct: report the inputs in an issue, because this error should be rare.

**Example:**

```rust
use ricemath_fluid_compressible::{
    normal_shock_mach_from_total_pressure_ratio,
};

let result = normal_shock_mach_from_total_pressure_ratio(1.4_f64, 0.72);
println!("{result:?}");
```

```text
Ok(2.001870227637117)
```

**Method:** Finds the root of the total pressure ratio formula with a bracketing solver.

### `oblique_shock_deflection`

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

**Call:**

```rust
pub fn oblique_shock_deflection<T: Float>(
    gamma: T,
    mach: T,
    beta: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (`f32` or `f64`, radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** `Ok(T)`: The flow turning angle (radian). On failure the result is `Err(Error)`.

**Errors:**

- An input is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The shock angle is below the Mach angle, so no shock exists (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{oblique_shock_deflection};

let result = oblique_shock_deflection(1.4_f64, 2.0, 0.6);
println!("{result:?}");
```

```text
Ok(0.08869651149690076)
```

**Method:** Closed formula that links the shock angle, the Mach number and the turning angle.

### `oblique_shock_downstream_mach`

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

**Call:**

```rust
pub fn oblique_shock_downstream_mach<T: Float>(
    gamma: T,
    mach: T,
    beta: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (`f32` or `f64`, radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** `Ok(T)`: The Mach number after the shock (no unit). On failure the result is `Err(Error)`.

**Errors:**

- An input is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The shock angle is below the Mach angle, so no shock exists (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{oblique_shock_downstream_mach};

let result = oblique_shock_downstream_mach(1.4_f64, 2.0, 0.6);
println!("{result:?}");
```

```text
Ok(1.818337431884434)
```

**Method:** Closed formula from the part of the Mach number normal to the shock and the turning angle.

### `oblique_shock_max_deflection`

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

**Call:**

```rust
pub fn oblique_shock_max_deflection<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** `Ok(T)`: The largest turning angle (radian). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{oblique_shock_max_deflection};

let result = oblique_shock_max_deflection(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.4009637700398578)
```

**Method:** Closed formula for the maximum of the turning angle.

### `oblique_shock_max_deflection_wave_angle`

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

**Call:**

```rust
pub fn oblique_shock_max_deflection_wave_angle<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** `Ok(T)`: The shock angle (radian) at the largest turn. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{
    oblique_shock_max_deflection_wave_angle,
};

let result = oblique_shock_max_deflection_wave_angle(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(1.1286866219494172)
```

**Method:** Closed formula for the shock angle at the maximum turn.

### `oblique_shock_sonic_wave_angle`

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

**Call:**

```rust
pub fn oblique_shock_sonic_wave_angle<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** `Ok(T)`: The shock angle (radian) at which the Mach number after the shock is 1. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{oblique_shock_sonic_wave_angle};

let result = oblique_shock_sonic_wave_angle(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(1.0731221769839805)
```

**Method:** Closed formula for the shock angle where the Mach number after the shock is 1.

### `oblique_shock_sonic_deflection`

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

**Call:**

```rust
pub fn oblique_shock_sonic_deflection<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** `Ok(T)`: The turning angle (radian) at which the Mach number after the shock is 1. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{oblique_shock_sonic_deflection};

let result = oblique_shock_sonic_deflection(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.39629422874683873)
```

**Method:** Closed formula for the turning angle where the Mach number after the shock is 1.

### `oblique_shock_wave_angle`

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

**Call:**

```rust
pub fn oblique_shock_wave_angle<T: Float>(
    gamma: T,
    mach: T,
    theta: T,
    branch: ShockBranch,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `theta` (`f32` or `f64`, radian): the angle by which the flow turns. It is finite and at least 0.
- `branch` (`ShockBranch`, choice): which of the two possible shocks you want. The weak shock is the usual one. Limits: none.

**Result:** `Ok(T)`: The shock angle (radian) of the branch that you chose. On failure the result is `Err(Error)`.

**Types used:** `ShockBranch` is a public enum with two variants. `ShockBranch::Weak` selects the weak shock, the usual one. `ShockBranch::Strong` selects the strong shock. The two shocks meet at the largest turn.

**Errors:**

- `gamma`, `mach` or `theta` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- `theta` is above the largest turn, so the shock is detached (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.
- The solver does not finish (`Error::NoConvergence`). What to correct: report the inputs in an issue, because this error should be rare.

**Example:**

```rust
use ricemath_fluid_compressible::{
    oblique_shock_wave_angle, ShockBranch,
};

let result =
    oblique_shock_wave_angle(1.4_f64, 2.0, 0.2, ShockBranch::Weak);
println!("{result:?}");
```

```text
Ok(0.7146508785260833)
```

**Method:** Finds the root of the turn formula with a bracketing solver on the chosen branch.

### `prandtl_meyer_angle`

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

**Call:**

```rust
pub fn prandtl_meyer_angle<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** `Ok(T)`: The Prandtl-Meyer angle (radian). It is 0 at Mach 1. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{prandtl_meyer_angle};

let result = prandtl_meyer_angle(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.46041368208269473)
```

**Method:** Closed formula of the Mach number and gamma.

### `prandtl_meyer_max_angle`

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

**Call:**

```rust
pub fn prandtl_meyer_max_angle<T: Float>(gamma: T) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.

**Result:** `Ok(T)`: The limit angle (radian). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is not finite (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{prandtl_meyer_max_angle};

let result = prandtl_meyer_max_angle(1.4_f64);
println!("{result:?}");
```

```text
Ok(2.276853163690696)
```

**Method:** Closed formula of gamma: the angle at infinite Mach number.

### `prandtl_meyer_mach`

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

**Call:**

```rust
pub fn prandtl_meyer_mach<T: Float>(gamma: T, nu: T) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `nu` (`f32` or `f64`, radian): the Prandtl-Meyer angle. It is finite, at least 0 and below the limit angle.

**Result:** `Ok(T)`: The Mach number (no unit), at least 1. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `nu` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- `nu` is at or above the limit angle (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.
- The solver does not finish (`Error::NoConvergence`). What to correct: report the inputs in an issue, because this error should be rare.

**Example:**

```rust
use ricemath_fluid_compressible::{prandtl_meyer_mach};

let result = prandtl_meyer_mach(1.4_f64, 0.4);
println!("{result:?}");
```

```text
Ok(1.8764605003493822)
```

**Method:** Finds the root of the Prandtl-Meyer formula with a bracketing solver.

### `expansion_fan_mach`

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

**Call:**

```rust
pub fn expansion_fan_mach<T: Float>(
    gamma: T,
    mach: T,
    turn: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the Mach number before the corner. It is finite and at least 1.
- `turn` (`f32` or `f64`, radian): the angle of the corner. It is finite and at least 0.

**Result:** `Ok(T)`: The Mach number after the corner (no unit). On failure the result is `Err(Error)`.

**Errors:**

- An input is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The sum of the Prandtl-Meyer angle and the turn reaches the limit angle (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.
- The solver does not finish (`Error::NoConvergence`). What to correct: report the inputs in an issue, because this error should be rare.

**Example:**

```rust
use ricemath_fluid_compressible::{expansion_fan_mach};

let result = expansion_fan_mach(1.4_f64, 2.0, 0.2);
println!("{result:?}");
```

```text
Ok(2.445504852387663)
```

**Method:** Adds the turn to the Prandtl-Meyer angle, then inverts the formula.

### `mach_angle`

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

**Call:**

```rust
pub fn mach_angle<T: Float>(mach: T) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** `Ok(T)`: The Mach angle (radian). It is pi / 2 at Mach 1. On failure the result is `Err(Error)`.

**Errors:**

- `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is not finite (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{mach_angle};

let result = mach_angle(2.0_f64);
println!("{result:?}");
```

```text
Ok(0.5235987755982989)
```

**Method:** The arcsine of one over the Mach number.

### `fanno_temperature_ratio`

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

**Call:**

```rust
pub fn fanno_temperature_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** `Ok(T)`: The ratio T/T*, the temperature over the temperature at Mach 1 (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{fanno_temperature_ratio};

let result = fanno_temperature_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.6666666666666667)
```

**Method:** Closed formula of the Mach number and gamma.

### `fanno_pressure_ratio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

**Call:**

```rust
pub fn fanno_pressure_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** `Ok(T)`: The ratio p/p*, the pressure over the pressure at Mach 1 (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{fanno_pressure_ratio};

let result = fanno_pressure_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.408248290463863)
```

**Method:** Closed formula of the Mach number and gamma.

### `fanno_density_ratio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

**Call:**

```rust
pub fn fanno_density_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** `Ok(T)`: The ratio rho/rho*, the density over the density at Mach 1 (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{fanno_density_ratio};

let result = fanno_density_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.6123724356957945)
```

**Method:** Closed formula of the Mach number and gamma.

### `fanno_velocity_ratio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

**Call:**

```rust
pub fn fanno_velocity_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** `Ok(T)`: The ratio u/u*, the speed over the speed at Mach 1 (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{fanno_velocity_ratio};

let result = fanno_velocity_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(1.632993161855452)
```

**Method:** Closed formula of the Mach number and gamma.

### `fanno_total_pressure_ratio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

**Call:**

```rust
pub fn fanno_total_pressure_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** `Ok(T)`: The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{fanno_total_pressure_ratio};

let result = fanno_total_pressure_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(1.6875)
```

**Method:** Closed formula of the Mach number and gamma.

### `fanno_friction_parameter`

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

**Call:**

```rust
pub fn fanno_friction_parameter<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** `Ok(T)`: The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{fanno_friction_parameter};

let result = fanno_friction_parameter(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.3049965025814797)
```

**Method:** Closed formula of the Mach number and gamma.

### `fanno_mach_from_friction_parameter`

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

**Call:**

```rust
pub fn fanno_mach_from_friction_parameter<T: Float>(
    gamma: T,
    value: T,
    regime: Regime,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `value` (`f32` or `f64`, no unit): the friction parameter. It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma.
- `regime` (`Regime`, choice): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. Limits: none.

**Result:** `Ok(T)`: The Mach number (no unit) on the branch that you chose. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or the input value is outside its allowed range (`Error::InvalidInput`). A supersonic value at or above the limit gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.
- The solver does not finish (`Error::NoConvergence`). What to correct: report the inputs in an issue, because this error should be rare.

**Example:**

```rust
use ricemath_fluid_compressible::{
    fanno_mach_from_friction_parameter, Regime,
};

let result =
    fanno_mach_from_friction_parameter(1.4_f64, 0.3, Regime::Subsonic);
println!("{result:?}");
```

```text
Ok(0.6591702989282362)
```

**Method:** Finds the root of the friction parameter formula with a bracketing solver.

### `fanno_mach_from_friction_parameter_u`

**In plain words:** Gives the same Mach number as [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the friction parameter is a measured number.

**Call:**

```rust
pub fn fanno_mach_from_friction_parameter_u<T: Float>(
    gamma: Measured<T>,
    value: Measured<T>,
    regime: Regime,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or the the friction parameter plus or minus 2 standard deviations leaves its range. A corner gives the result with the warning; a jump or a point without a finite slope gives the output as unavailable with a reason. See docs/uncertainty-scope.md.

### `fanno_mach_from_friction_parameter_propagate`

**In plain words:** Gives the same Mach number as [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn fanno_mach_from_friction_parameter_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    regime: Regime,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or the the friction parameter plus or minus 2 standard deviations leaves its range. A corner gives the result with the warning; a jump or a point without a finite slope gives the output as unavailable with a reason. See docs/uncertainty-scope.md.

### `fanno_mach_from_total_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Call:**

```rust
pub fn fanno_mach_from_total_pressure_ratio<T: Float>(
    gamma: T,
    ratio: T,
    regime: Regime,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 1.
- `regime` (`Regime`, choice): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. Limits: none.

**Result:** `Ok(T)`: The Mach number (no unit) on the branch that you chose. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio below 1 gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.
- The solver does not finish (`Error::NoConvergence`). What to correct: report the inputs in an issue, because this error should be rare.

**Example:**

```rust
use ricemath_fluid_compressible::{
    fanno_mach_from_total_pressure_ratio, Regime,
};

let result = fanno_mach_from_total_pressure_ratio(
    1.4_f64,
    1.5,
    Regime::Supersonic,
);
println!("{result:?}");
```

```text
Ok(1.8541235267373255)
```

**Method:** Finds the root of the total pressure formula with a bracketing solver.

### `fanno_mach_from_total_pressure_ratio_u`

**In plain words:** Gives the same Mach number as [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the total pressure ratio is a measured number.

**Call:**

```rust
pub fn fanno_mach_from_total_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    value: Measured<T>,
    regime: Regime,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or the the total pressure ratio plus or minus 2 standard deviations leaves its range. A corner gives the result with the warning; a jump or a point without a finite slope gives the output as unavailable with a reason. See docs/uncertainty-scope.md.

### `fanno_mach_from_total_pressure_ratio_propagate`

**In plain words:** Gives the same Mach number as [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn fanno_mach_from_total_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    regime: Regime,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or the the total pressure ratio plus or minus 2 standard deviations leaves its range. A corner gives the result with the warning; a jump or a point without a finite slope gives the output as unavailable with a reason. See docs/uncertainty-scope.md.

### `fanno_mach_from_temperature_ratio`

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

**Call:**

```rust
pub fn fanno_mach_from_temperature_ratio<T: Float>(
    gamma: T,
    ratio: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): T/T*, the temperature over that at Mach 1. It is finite, above 0 and below (gamma + 1) / 2.

**Result:** `Ok(T)`: The Mach number (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio of 0 or above (gamma + 1) / 2 gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{fanno_mach_from_temperature_ratio};

let result = fanno_mach_from_temperature_ratio(1.4_f64, 0.9);
println!("{result:?}");
```

```text
Ok(1.2909944487358056)
```

**Method:** Inverts the closed formula of the temperature ratio.

### `fanno_mach_from_temperature_ratio_u`

**In plain words:** Gives the same Mach number as [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the temperature ratio is a measured number.

**Call:**

```rust
pub fn fanno_mach_from_temperature_ratio_u<T: Float>(
    gamma: Measured<T>,
    value: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or the the temperature ratio plus or minus 2 standard deviations leaves its range. A corner gives the result with the warning; a jump or a point without a finite slope gives the output as unavailable with a reason. See docs/uncertainty-scope.md.

### `fanno_mach_from_temperature_ratio_propagate`

**In plain words:** Gives the same Mach number as [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn fanno_mach_from_temperature_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or the the temperature ratio plus or minus 2 standard deviations leaves its range. A corner gives the result with the warning; a jump or a point without a finite slope gives the output as unavailable with a reason. See docs/uncertainty-scope.md.

### `fanno_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**Call:**

```rust
pub fn fanno_mach_from_pressure_ratio<T: Float>(
    gamma: T,
    ratio: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): p/p*, the pressure over that at Mach 1. It is finite and above 0.

**Result:** `Ok(T)`: The Mach number (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio of 0 gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{fanno_mach_from_pressure_ratio};

let result = fanno_mach_from_pressure_ratio(1.4_f64, 0.5);
println!("{result:?}");
```

```text
Ok(1.7320508075688772)
```

**Method:** Inverts the closed formula of the pressure ratio.

### `fanno_mach_from_pressure_ratio_u`

**In plain words:** Gives the same Mach number as [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the pressure ratio is a measured number.

**Call:**

```rust
pub fn fanno_mach_from_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    value: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or the the pressure ratio plus or minus 2 standard deviations leaves its range. A corner gives the result with the warning; a jump or a point without a finite slope gives the output as unavailable with a reason. See docs/uncertainty-scope.md.

### `fanno_mach_from_pressure_ratio_propagate`

**In plain words:** Gives the same Mach number as [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

**Call:**

```rust
pub fn fanno_mach_from_pressure_ratio_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>
```

**Uncertain form:** The value has the same bits as the plain result. The result has the warning `near_limit` when `gamma` or the the pressure ratio plus or minus 2 standard deviations leaves its range. A corner gives the result with the warning; a jump or a point without a finite slope gives the output as unavailable with a reason. See docs/uncertainty-scope.md.

### `rayleigh_pressure_ratio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

**Call:**

```rust
pub fn rayleigh_pressure_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** `Ok(T)`: The ratio p/p*, the pressure over the pressure at Mach 1 (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{rayleigh_pressure_ratio};

let result = rayleigh_pressure_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.36363636363636365)
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleigh_temperature_ratio`

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

**Call:**

```rust
pub fn rayleigh_temperature_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** `Ok(T)`: The ratio T/T*, the temperature over the temperature at Mach 1 (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{rayleigh_temperature_ratio};

let result = rayleigh_temperature_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.5289256198347108)
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleigh_density_ratio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

**Call:**

```rust
pub fn rayleigh_density_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** `Ok(T)`: The ratio rho/rho*, the density over the density at Mach 1 (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{rayleigh_density_ratio};

let result = rayleigh_density_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.6875)
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleigh_velocity_ratio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

**Call:**

```rust
pub fn rayleigh_velocity_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** `Ok(T)`: The ratio u/u*, the speed over the speed at Mach 1 (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{rayleigh_velocity_ratio};

let result = rayleigh_velocity_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(1.4545454545454546)
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleigh_total_temperature_ratio`

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

**Call:**

```rust
pub fn rayleigh_total_temperature_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** `Ok(T)`: The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{rayleigh_total_temperature_ratio};

let result = rayleigh_total_temperature_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(0.7933884297520661)
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleigh_total_pressure_ratio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

**Call:**

```rust
pub fn rayleigh_total_pressure_ratio<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `mach` (`f32` or `f64`, no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** `Ok(T)`: The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `mach` is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.
- The result is too large for the number type (`Error::NoValue`). What to correct: choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{rayleigh_total_pressure_ratio};

let result = rayleigh_total_pressure_ratio(1.4_f64, 2.0);
println!("{result:?}");
```

```text
Ok(1.5030959785260412)
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleigh_mach_from_total_temperature_ratio`

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Call:**

```rust
pub fn rayleigh_mach_from_total_temperature_ratio<T: Float>(
    gamma: T,
    ratio: T,
    regime: Regime,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): T0/T0*, the stagnation temperature over that at Mach 1. The branch gives the upper limit. It is finite and at least 0.
- `regime` (`Regime`, choice): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. Limits: none.

**Result:** `Ok(T)`: The Mach number (no unit) on the branch that you chose. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio outside the range of the branch gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.
- The solver does not finish (`Error::NoConvergence`). What to correct: report the inputs in an issue, because this error should be rare.

**Example:**

```rust
use ricemath_fluid_compressible::{
    rayleigh_mach_from_total_temperature_ratio, Regime,
};

let result = rayleigh_mach_from_total_temperature_ratio(
    1.4_f64,
    0.8,
    Regime::Subsonic,
);
println!("{result:?}");
```

```text
Ok(0.58304916906964)
```

**Method:** Finds the root of the total temperature formula with a bracketing solver.

### `rayleigh_mach_from_total_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Call:**

```rust
pub fn rayleigh_mach_from_total_pressure_ratio<T: Float>(
    gamma: T,
    ratio: T,
    regime: Regime,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): p0/p0*, the stagnation pressure over that at Mach 1. The branch gives the range. It is finite and at least 0.
- `regime` (`Regime`, choice): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. Limits: none.

**Result:** `Ok(T)`: The Mach number (no unit) on the branch that you chose. On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio outside the range of the branch gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.
- The solver does not finish (`Error::NoConvergence`). What to correct: report the inputs in an issue, because this error should be rare.

**Example:**

```rust
use ricemath_fluid_compressible::{
    rayleigh_mach_from_total_pressure_ratio, Regime,
};

let result = rayleigh_mach_from_total_pressure_ratio(
    1.4_f64,
    1.1,
    Regime::Supersonic,
);
println!("{result:?}");
```

```text
Ok(1.453751965743672)
```

**Method:** Finds the root of the total pressure formula with a bracketing solver.

### `rayleigh_mach_from_pressure_ratio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**Call:**

```rust
pub fn rayleigh_mach_from_pressure_ratio<T: Float>(
    gamma: T,
    ratio: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`, no unit): the ratio of specific heats of the gas. Air is about 1.4. It is finite and greater than 1.
- `ratio` (`f32` or `f64`, no unit): p/p*, the pressure over that at Mach 1. It is finite, above 0 and below gamma + 1.

**Result:** `Ok(T)`: The Mach number (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `gamma` or `ratio` is outside its allowed range (`Error::InvalidInput`). A ratio of 0 or at least gamma + 1 gives `Error::NoValue`. What to correct: give each input a value inside its limits in the Inputs table; choose inputs that have an answer; check the limits and the branch.

**Example:**

```rust
use ricemath_fluid_compressible::{rayleigh_mach_from_pressure_ratio};

let result = rayleigh_mach_from_pressure_ratio(1.4_f64, 0.5);
println!("{result:?}");
```

```text
Ok(1.647508942095828)
```

**Method:** Inverts the closed formula of the pressure ratio.

**Batch calculations (Rust only)**
The batch functions take equally sized `gamma`, `mach`, and output slices.
Empty slices are valid. Each output lane holds the scalar value or its error.
Values have the same bits as the scalar call in `f32` and `f64`.
A length error returns `BatchError::LengthMismatch` before any output changes.
The library uses no allocation and works with `no_std`.

SIMD is off by default. Turn it on with:

```sh
cargo add ricemath-fluid-compressible --features simd
```

With `std`, this feature uses AVX2 on supported x86-64 processors and NEON on ARM64.
Other targets, and builds without `std`, use scalar code.
Results have the same bits as the scalar functions. Lane errors also stay the same.
The measured gain depends on the function, type and batch size.
See [batch benchmarks](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/benchmarks.md) for measurements and repeat commands.

### `isentropic_temperature_ratio_batch`
**In plain words:** Calculates the temperature ratio for many flow states in one call.
**Call:**
```rust
pub fn isentropic_temperature_ratio_batch<T: Float>(
    gamma: &[T],
    mach: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
```
**Inputs:**
- `gamma` (`&[T]`, no unit): Specific heat ratios. Each finite and greater than 1.
- `mach` (`&[T]`, no unit): Mach numbers. Each finite and at least 0.
- `out` (`&mut [Result<T, Error>]`, no unit): Lane results. All slices have equal lengths.
**Result:** `Ok(())`, with each scalar result or error in `out`. `T` is `f32` or `f64`.
**Errors:** `BatchError::LengthMismatch` leaves all output unchanged. Each lane stores the errors of `isentropic_temperature_ratio`. Other lanes still run.
**Example:**
```rust
use ricemath_fluid_compressible::isentropic_temperature_ratio_batch;
let mut out = [Ok(0.0_f64); 0];
let result = isentropic_temperature_ratio_batch(&[], &[], &mut out);
println!("{result:?}");
```
```text
Ok(())
```
**Method:** Uses the selected batch kernel. The scalar kernel calls `isentropic_temperature_ratio` in stack chunks of at most 64 lanes.
### `normal_shock_pressure_ratio_batch`
**In plain words:** Calculates the pressure ratio for many normal shocks in one call.
**Call:**
```rust
pub fn normal_shock_pressure_ratio_batch<T: Float>(
    gamma: &[T],
    mach: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
```
**Inputs:**
- `gamma` (`&[T]`, no unit): Specific heat ratios. Each finite and greater than 1.
- `mach` (`&[T]`, no unit): Mach numbers. Each finite and at least 1.
- `out` (`&mut [Result<T, Error>]`, no unit): Lane results. All slices have equal lengths.
**Result:** `Ok(())`, with each scalar result or error in `out`. `T` is `f32` or `f64`.
**Errors:** `BatchError::LengthMismatch` leaves all output unchanged. Each lane stores the errors of `normal_shock_pressure_ratio`. Other lanes still run.
**Example:**
```rust
use ricemath_fluid_compressible::normal_shock_pressure_ratio_batch;
let mut out = [Ok(0.0_f64); 0];
let result = normal_shock_pressure_ratio_batch(&[], &[], &mut out);
println!("{result:?}");
```
```text
Ok(())
```
**Method:** Uses the selected batch kernel. The scalar kernel calls `normal_shock_pressure_ratio` in stack chunks of at most 64 lanes.
### `batch_kernel`
**In plain words:** Tells you which implementation the batch functions use.
**Call:** `pub fn batch_kernel() -> &'static str`
**Inputs:** None.
**Result:** The name `"scalar"`, `"avx2"` or `"neon"`.
**Errors:** This function cannot fail.
**Example:**
```rust
use ricemath_fluid_compressible::batch_kernel;
let result = batch_kernel();
println!("{result:?}");
```
```text
"scalar"
```
**Method:** Reports the kernel selected by the features and processor support. The example shows the default build.

### `isothermal_choke_pressure_ratio`

**In plain words:** Tells you how far the pressure can fall along a long pipe at constant temperature before the flow reaches its maximum.

**Call:**

```rust
pub fn isothermal_choke_pressure_ratio<T: Float>(
    loss: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `loss` (`f32` or `f64`): f L / D (no unit): the Darcy friction factor times the pipe length over its inner diameter. It is finite and at least 0. Add the loss coefficient of fittings to it.

**Result:** `Ok(T)`: The pressure ratio p1 / p2* (no unit). On failure the result is `Err(Error)`.

**Errors:**

- `loss` is negative or not finite (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.

**Example:**

```rust
use ricemath_fluid_compressible::pipe_flow::{
    isothermal_choke_pressure_ratio,
};

let result = isothermal_choke_pressure_ratio(40.0_f64);
println!("{result:?}");
```

```text
Ok(6.693448928038759)
```

**Method:** Solves N + 2 ln r = r^2 - 1 for r by bisection.

### `isothermal_mass_flux`

**In plain words:** Tells you how much gas per area flows through a long pipe at constant temperature when you know the pressure at both ends.

**Call:**

```rust
pub fn isothermal_mass_flux<T: Float>(
    p1: T,
    p2: T,
    temperature: T,
    gas_constant: T,
    friction_factor: T,
    length: T,
    diameter: T,
) -> Result<IsothermalFlow<T>, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `p1` (`f32` or `f64`): the inlet pressure in Pa. It is finite and greater than 0.
- `p2` (`f32` or `f64`): the outlet pressure in Pa. It is finite, greater than 0 and not above `p1`.
- `temperature` (`f32` or `f64`): the gas temperature in K. It is finite and greater than 0.
- `gas_constant` (`f32` or `f64`): the gas constant of the gas in J/(kg K). It is finite and greater than 0.
- `friction_factor` (`f32` or `f64`): the Darcy friction factor (4 times the Fanning factor), no unit. It is finite and greater than 0.
- `length` (`f32` or `f64`): the pipe length in m. It is finite and greater than 0.
- `diameter` (`f32` or `f64`): the inner diameter in m. It is finite and greater than 0.

**Result:** `Ok(IsothermalFlow)`: `mass_flux` in kg/(m^2 s), `outlet_pressure` in Pa (`p2`, or the choke pressure when choked) and `choked`. On failure the result is `Err(Error)`.

**Errors:**

- An input is outside its allowed range, or `p2` is above `p1` (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.

**Example:**

```rust
use ricemath_fluid_compressible::pipe_flow::{isothermal_mass_flux};

let result = isothermal_mass_flux(
    5.0e5_f64, 4.5e5, 300.0, 287.05, 0.02, 100.0, 0.05,
);
println!("{result:?}");
```

```text
Ok(IsothermalFlow { mass_flux: 117.12145838152077, outlet_pressure: 450000.0, choked: false })
```

**Method:** Closed formula G^2 = (p1^2 - p2^2) / (R T (f L / D + 2 ln(p1 / p2))); the choke ratio by bisection.

### `isothermal_outlet_pressure`

**In plain words:** Tells you the pressure at the end of a long pipe at constant temperature when you know the inlet pressure and the mass flux.

**Call:**

```rust
pub fn isothermal_outlet_pressure<T: Float>(
    p1: T,
    mass_flux: T,
    temperature: T,
    gas_constant: T,
    friction_factor: T,
    length: T,
    diameter: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `p1` (`f32` or `f64`): the inlet pressure in Pa. It is finite and greater than 0.
- `mass_flux` (`f32` or `f64`): the mass flow per area in kg/(m^2 s). It is finite and at least 0.
- `temperature` (`f32` or `f64`): the gas temperature in K. It is finite and greater than 0.
- `gas_constant` (`f32` or `f64`): the gas constant in J/(kg K). It is finite and greater than 0.
- `friction_factor` (`f32` or `f64`): the Darcy friction factor, no unit. It is finite and greater than 0.
- `length` (`f32` or `f64`): the pipe length in m. It is finite and greater than 0.
- `diameter` (`f32` or `f64`): the inner diameter in m. It is finite and greater than 0.

**Result:** `Ok(T)`: The outlet pressure in Pa. On failure the result is `Err(Error)`.

**Errors:**

- An input is outside its allowed range (`Error::InvalidInput`). The mass flux is above the maximum for this inlet pressure (`Error::NoValue`). What to correct: give each input a value inside its limits in the Inputs table.

**Example:**

```rust
use ricemath_fluid_compressible::pipe_flow::{
    isothermal_outlet_pressure,
};

let result = isothermal_outlet_pressure(
    5.0e5_f64, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05,
);
println!("{result:?}");
```

```text
Ok(450001.32206626906)
```

**Method:** Bisection on the isothermal flux equation between the choke pressure and `p1`.

### `isothermal_inlet_pressure`

**In plain words:** Tells you the pressure at the start of a long pipe at constant temperature when you know the outlet pressure and the mass flux.

**Call:**

```rust
pub fn isothermal_inlet_pressure<T: Float>(
    p2: T,
    mass_flux: T,
    temperature: T,
    gas_constant: T,
    friction_factor: T,
    length: T,
    diameter: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `p2` (`f32` or `f64`): the outlet pressure in Pa. It is finite and greater than 0.
- `mass_flux` (`f32` or `f64`): the mass flow per area in kg/(m^2 s). It is finite and at least 0. The outlet velocity must not exceed the speed sqrt(R T).
- `temperature` (`f32` or `f64`): the gas temperature in K. It is finite and greater than 0.
- `gas_constant` (`f32` or `f64`): the gas constant in J/(kg K). It is finite and greater than 0.
- `friction_factor` (`f32` or `f64`): the Darcy friction factor, no unit. It is finite and greater than 0.
- `length` (`f32` or `f64`): the pipe length in m. It is finite and greater than 0.
- `diameter` (`f32` or `f64`): the inner diameter in m. It is finite and greater than 0.

**Result:** `Ok(T)`: The inlet pressure in Pa. On failure the result is `Err(Error)`.

**Errors:**

- An input is outside its allowed range (`Error::InvalidInput`). The outlet velocity would be above sqrt(R T) (`Error::NoValue`). What to correct: give each input a value inside its limits in the Inputs table.

**Example:**

```rust
use ricemath_fluid_compressible::pipe_flow::{isothermal_inlet_pressure};

let result = isothermal_inlet_pressure(
    4.5e5_f64, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05,
);
println!("{result:?}");
```

```text
Ok(499998.81146218453)
```

**Method:** Bisection on the isothermal flux equation for `p1`.

### `adiabatic_mass_flux`

**In plain words:** Tells you how much gas per area flows through a long insulated pipe when you know the pressure at both ends and the gas state at the start. It also gives the Mach numbers at both ends. Only the subsonic branch is solved.

**Call:**

```rust
pub fn adiabatic_mass_flux<T: Float>(
    gamma: T,
    p1: T,
    t1: T,
    p2: T,
    gas_constant: T,
    loss: T,
) -> Result<AdiabaticFlow<T>, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `gamma` (`f32` or `f64`): the heat capacity ratio k, no unit. It is finite and greater than 1.
- `p1` (`f32` or `f64`): the inlet static pressure in Pa. It is finite and greater than 0.
- `t1` (`f32` or `f64`): the inlet static temperature in K. It is finite and greater than 0.
- `p2` (`f32` or `f64`): the outlet pressure in Pa. It is finite, greater than 0 and not above `p1`.
- `gas_constant` (`f32` or `f64`): the gas constant in J/(kg K). It is finite and greater than 0.
- `loss` (`f32` or `f64`): f L / D with the Darcy friction factor, no unit. It is finite and greater than 0. Add the loss coefficient of fittings to it.

**Result:** `Ok(AdiabaticFlow)`: `mass_flux` in kg/(m^2 s), `mach1`, `mach2`, `temperature2` in K, `outlet_pressure` in Pa and `choked`. On failure the result is `Err(Error)`.

**Errors:**

- An input is outside its allowed range, or `p2` is above `p1` (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.

**Example:**

```rust
use ricemath_fluid_compressible::pipe_flow::{adiabatic_mass_flux};

let result = adiabatic_mass_flux(
    1.4_f64, 3.0e5, 300.0, 2.5e5, 287.05, 16.0,
);
println!("{result:?}");
```

```text
Ok(AdiabaticFlow { mass_flux: 139.7384753545335, mach1: 0.11552344485789007, mach2: 0.13854732717264054, temperature2: 299.6503605578321, outlet_pressure: 250000.0, choked: false })
```

**Method:** Bisection on the inlet Mach number with the Fanno friction parameter and pressure ratio.

### `volumetric_flow_at_reference`

**In plain words:** Turns a mass flow of gas into the volume flow at a pressure and temperature that you choose.

**Call:**

```rust
pub fn volumetric_flow_at_reference<T: Float>(
    mass_flow: T,
    gas_constant: T,
    reference_pressure: T,
    reference_temperature: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`. All `T` arguments of one call have the same type.

**Inputs:**

- `mass_flow` (`f32` or `f64`): the mass flow in kg/s. It is finite and at least 0.
- `gas_constant` (`f32` or `f64`): the gas constant in J/(kg K). It is finite and greater than 0.
- `reference_pressure` (`f32` or `f64`): the reference pressure in Pa. It is finite and greater than 0.
- `reference_temperature` (`f32` or `f64`): the reference temperature in K. It is finite and greater than 0.

**Result:** `Ok(T)`: The volume flow in m^3/s. On failure the result is `Err(Error)`.

**Errors:**

- An input is outside its allowed range (`Error::InvalidInput`). What to correct: give each input a value inside its limits in the Inputs table.

**Example:**

```rust
use ricemath_fluid_compressible::pipe_flow::{
    volumetric_flow_at_reference,
};

let result = volumetric_flow_at_reference(
    1.0_f64, 287.05, 101325.0, 273.15,
);
println!("{result:?}");
```

```text
Ok(0.7738239082161361)
```

**Method:** Closed formula Q = m R T / p.

## Errors

On failure, every function returns the non-exhaustive [Error](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/src/error.rs) enum:

- `InvalidInput { name, reason }`: NaN, infinity, or an argument outside its input domain.
  The checks follow argument order. `gamma` is first where it is present. `gamma` must be finite and > 1.
  Negative Mach numbers and ratios are invalid. Normal shock, oblique shock and expansion functions
  need M >= 1. Wave angles need 0 < beta <= pi/2.
- `NoValue { reason }`: the inputs are valid, but there is no finite answer. Examples are a ratio that
  the flow cannot reach, a branch outside its range, a detached oblique shock, and overflow of the result type.
  For example, an isentropic inverse ratio in [0, 1) returns `NoValue`, not `InvalidInput`.
- `NoConvergence { reason }`: an inverse solver did not meet its stop rule within its step limit.

The [specifications](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/spec/) and the module rustdoc give the full domain and branch rules of each function.
For the oblique forward functions, M sin(beta) must be >= 1. Expansion angles must stay below nu_max.
Give `Regime` or `ShockBranch` explicitly when a function takes a branch argument.
The subsonic and supersonic branches meet at M = 1. The weak and strong shocks meet at theta_max.

## Number types

For a function named `isentropic_pressure_ratio`, the plain `isentropic_pressure_ratio` form takes `f64`; `isentropic_pressure_ratio_f32` takes `f32` and rounds once from the `f64` result; `isentropic_pressure_ratio_u` takes measured numbers; and `isentropic_pressure_ratio_ratio` takes integers or exact ratios. The ratio form is exact when its formula uses only integer addition, subtraction, multiplication and division and the result fits; otherwise it returns the rounded `f64` result. An integer that `f64` cannot hold, such as `9_007_199_254_740_993_i64`, is an error, not a rounded input. For example, with gamma 1.4 and Mach 2, the `f64` and `_f32` forms return about 7.82445; `_u` returns the same value with propagated uncertainty; `_ratio` returns the same rounded value because this relation has powers.

The list of forms is in `docs/number-forms.tsv` in the repository.

The sealed `Float` trait supports `f32` and `f64`. Select the type with a suffix, for example `1.4_f32`
or `1.4_f64`. All scalar arguments of one call use the same type.
For `no_std`, set `default-features = false` on the dependency. The core crate allocates nothing.
No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only. It uses `libm` for transcendental math.

## Accuracy

We compared the results of the crate with independent calculations.
The [validation report](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/validation-report.json) lists each function that has independent reference values, in `f64` and in `f32`.
It has 6,653 `f64` rows and 6,609 `f32` rows. Of these, 1,159 `f64` rows and 1,212 `f32` rows expect an error.

- We compared every result with the Python library mpmath, which calculates with 70 digits.
- We checked the oblique wave-angle cubic a second time with sympy, a Python algebra library.
- We compared 5,390 `f64` and 5,305 `f32` results with numpy and scipy. We left out cases where a float64 reference is not available or not suitable.
- The Rust tests check identities, limits, monotonicity and inverse round trips.

The report gives, for each row, the error as a multiple of the machine epsilon of the number type, scaled to the size of the answer.
The largest value in the report is 127.90 for `f64` and 51.93 for `f32`.
This number is not a guarantee of relative error. Each row has its own scale and bound.
We did not compare the results with the printed tables of NACA Report 1135 or with another gas-dynamics package.

## Numbers with an uncertainty (optional)

Use this section when an input is a measurement with a known error. The plain calls above do not change.
Each input is then one `Measured` number (a value and a `std_dev`), in the order of the plain function.

In Rust the `Measured` type is shared by the ricemath libraries (`ricemath_core::measured`, re-exported as `uncertain::Measured`): a `Measured` value made for another ricemath library goes into these functions with no conversion, and `Measured::from_fraction` makes an exact input from a fraction. This Rust API change is for release 0.2.0.

```rust
let plain = isentropic_pressure_ratio(1.4_f64, 2.0)?;
let gamma = Measured::exact(1.4_f64);
let measured =
    isentropic_pressure_ratio_u(gamma, Measured::new(2.0, 0.02)?)?;
// measured.value is the same as plain; measured.std_dev is 0.243427
```

Read the [guide](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md): it has a worked example in each language, the warnings and the correlated inputs.


The following independent-input forms preserve the plain result bits. Standard deviations
have the same units as the result. They are available in their plain function modules;
the generated forms are also in `uncertain_rest`.

| Measured form | Output units |
|---|---|
| `isentropic_t_rise_compression_u` | K |
| `polytropic_exponent_u` | ratios (dimensionless) |
| `polytropic_efficiency_from_exponent_u` | ratios (dimensionless) |
| `isentropic_efficiency_from_polytropic_u` | ratios (dimensionless) |
| `polytropic_efficiency_from_isentropic_u` | ratios (dimensionless) |
| `compression_power_u` | W |
| `compression_power_mass_u` | W |
| `mass_flow_parameter_u` | ratios (dimensionless) |
| `choked_flow_parameter_u` | ratios (dimensionless) |
| `mass_flow_u` | kg/s |
| `throat_area_for_mass_flow_u` | m² |
| `critical_pressure_ratio_u` | ratios (dimensionless) |
| `nozzle_pressure_ratios_u` | ratios (dimensionless) |
| `nozzle_shock_location_u` | ratios (dimensionless) |
| `thrust_coefficient_u` | ratios (dimensionless) |
| `characteristic_velocity_u` | m/s |
| `specific_impulse_u` | s |
| `isothermal_choke_pressure_ratio_u` | ratios (dimensionless) |
| `isothermal_outlet_pressure_u` | Pa |
| `isothermal_inlet_pressure_u` | Pa |
| `volumetric_flow_at_reference_u` | m³/s |
| `isothermal_mass_flux_u` | kg/(m² s), Pa |
| `adiabatic_mass_flux_u` | kg/(m² s), ratios, K, Pa |
| `pipeline_inlet_pressure_u` | Pa |
| `pipeline_outlet_pressure_u` | Pa |
| `pipeline_length_u` | m |
| `pipeline_diameter_u` | m |

`nozzle_regime` returns a classification and has no standard-deviation form.

## Sources

The code is new. It follows the perfect-gas conservation and isentropic relations, the theta-beta-M relation,
the Prandtl-Meyer integral and the Fanno and Rayleigh relations, as textbooks give them.
We did not read NACA Report 1135, and we did not port code from another gas-dynamics library.
We used mpmath, sympy, numpy and scipy to make reference values for the tests only. We did not read their source code.
[PROVENANCE.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/PROVENANCE.md) lists each source, its version and licence, and what was read.
The [bibliography](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/bibliography.md) names the source of each function.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/CHANGELOG.md).

### 0.1.2 (2026-12-14)

- The README has a section for every function, with its inputs, result, errors and an example.
- The function descriptions in plain words are in [docs/pages/functions.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/functions.md).

### 0.1.1 (2026-12-08)

- The README is written for users of the library.

### 0.1.0 (2026-12-08)

- First release on crates.io, as `ricemath-fluid-compressible`.
- All 50 functions work for `f32` and `f64`, and each is available at the crate root.
- The library has no allocation. It has no `unsafe` code in the default build. The optional feature `simd` uses `unsafe` code for the processor instructions, in `src/simd/` only. It works without the standard library (`no_std`). Its only dependency is `libm`, so results are the same on every platform.
- Where an inverse function has two answers, you choose one with `Regime` (subsonic or supersonic) or `ShockBranch` (weak or strong).
- The validation report checks each function that has reference values, for both number types, against an independent high-precision calculation. Functions with no reference rows are not in it.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-fluid-compressible/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

# Ricemath Fluid Compressible for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#vb)

This library does the arithmetic of gas flow at high speed. Think of air that rushes through a rocket nozzle, a jet engine inlet or a supersonic wind tunnel. At such speeds the air gets squeezed and heated, and simple rules do not work. The library gives you the right formulas, ready to call from your own program. Engineers, students and hobby builders use it. For example, air moves at twice the speed of sound. You call `Isentropic_Pressure_Ratio` and learn that the pressure in the tank that feeds this flow is about 7.8 times the pressure in the flow. The library assumes a perfect gas (a gas with simple, constant properties). Each function checks its inputs and returns an error when an input makes no sense.

The crate is `ricemath_fluid_compressible`. It is written in Ada 2022. It has no dependency. It does not allocate memory in the numeric code. Every function works for `Float` and for `Long_Float`.

## Words to know

- **Mach number:** the speed of the flow divided by the speed of sound in the same gas. Mach 1 is the speed of sound.
- **`Gamma`:** the ratio of specific heats. It is about 1.4 for air. It must be greater than 1.
- **Radian:** a unit of angle. 180 degrees are pi radians. All angles are in radians.
- **Ratio:** a number with no unit. It is one value divided by another value of the same kind.

## Install

The library is not in the Alire index yet. Use a copy of this repository. In your crate, run:

```sh
git clone https://github.com/ricemath/ricemath-fluid-compressible
cd your_crate
alr with ricemath_fluid_compressible --use=<path of the copy>/ada
```

`ricemath_fluid_compressible` is the crate name in `ada/alire.toml`. Without Alire, add `with "<path of the copy>/ada/ricemath_fluid_compressible.gpr";` to your project file and build with `gprbuild`. Use a compiler that supports Ada 2022 (GNAT 13 or newer).

## How to call a function

Each module is a generic package. Pick a number type, then instantiate the module with the numeric package of that type:

```ada
with Ricemath_Fluid_Compressible;
with Ricemath_Isentropic;

package F renames Ricemath_Fluid_Compressible.Float_64;
package Isentropic is new Ricemath_Isentropic (Long_Float, F);
```

Use `Float_32` and `Float` for single precision. The library has these modules:

| Package | Instance in the examples |
| --- | --- |
| `Ricemath_Fanno` | `package Fanno is new Ricemath_Fanno (Long_Float, F);` |
| `Ricemath_Fanno_Inverse` | `package Fanno_Inverse is new Ricemath_Fanno_Inverse (Long_Float, F);` |
| `Ricemath_Isentropic` | `package Isentropic is new Ricemath_Isentropic (Long_Float, F);` |
| `Ricemath_Isentropic_Inverse` | `package Isentropic_Inverse is new Ricemath_Isentropic_Inverse (Long_Float, F);` |
| `Ricemath_Normal_Shock` | `package Normal_Shock is new Ricemath_Normal_Shock (Long_Float, F);` |
| `Ricemath_Normal_Shock_Inverse` | `package Normal_Shock_Inverse is new Ricemath_Normal_Shock_Inverse (Long_Float, F);` |
| `Ricemath_Oblique` | `package Oblique is new Ricemath_Oblique (Long_Float, F);` |
| `Ricemath_Oblique_Wave` | `package Oblique_Wave is new Ricemath_Oblique_Wave (Long_Float, F);` |
| `Ricemath_Prandtl_Meyer` | `package Prandtl_Meyer is new Ricemath_Prandtl_Meyer (Long_Float, F);` |
| `Ricemath_Rayleigh` | `package Rayleigh is new Ricemath_Rayleigh (Long_Float, F);` |
| `Ricemath_Rayleigh_Inverse` | `package Rayleigh_Inverse is new Ricemath_Rayleigh_Inverse (Long_Float, F);` |

A function returns `F.Result`. If `R.Ok` is true, the number is `R.Value`. If not, `R.Failure` holds the error. Test `R.Ok` before you use `R.Value`.

## Errors

`Gamma` must be finite and greater than 1. Checks run in argument order, with `Gamma` first. There are three kinds of error:

| Kind | Meaning |
| --- | --- |
| `Invalid_Input` | An argument is outside its domain. `Name` tells which one. `Reason` tells why. |
| `No_Value` | The inputs are valid, but the result is not a finite number. |
| `No_Convergence` | The solver reached its step limit. |

`Display (R.Failure)` returns the same text as the Rust error: `invalid input gamma: must be finite and greater than 1`, `no value: <reason>` or `no convergence: <reason>`. `Regime` is `Subsonic` or `Supersonic`. `Shock_Branch` is `Weak` or `Strong`. `Version` is the version text of the crate.

## Units

Ratios, Mach numbers and `Gamma` have no unit. Angles (`Beta`, `Theta`, `Nu`, `Turn` and angle results) are in radians. The Fanno parameter `4 f L* / D` uses the Fanning friction factor `f`; the Darcy factor is `4 f`. A star means the sonic state of the same flow.

## Functions

There are 50 functions. Each one takes `Gamma` first when it needs it, then its numbers, then a `Regime` or a `Shock_Branch` when it needs one. The example of each function is a call that you can paste after the instantiation above.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, isentropic_temperature_ratio_u, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_u, isentropic_pressure_ratio_propagate, isentropic_density_ratio_u, isentropic_density_ratio_propagate, isentropic_area_ratio_u, isentropic_area_ratio_propagate, fanno_temperature_ratio_u, fanno_temperature_ratio_propagate, fanno_pressure_ratio_u, fanno_pressure_ratio_propagate, fanno_density_ratio_u, fanno_density_ratio_propagate, fanno_velocity_ratio_u, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_u, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_u, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_u, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_u, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_u, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_u, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_u, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_propagate, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate, normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_propagate, oblique_shock_deflection_u, oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u, rayleigh_pressure_ratio_u, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_u, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_u, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_u, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_u, prandtl_meyer_mach_propagate, expansion_fan_mach_u, expansion_fan_mach_propagate, mach_angle_u, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_u, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_u, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_u, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_u, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_u, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_u, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate

#### Pipe flow with friction

Package `Ricemath_Pipe_Flow` (a generic package with `Real` and `F`, like the others) gives the flow of an ideal gas through a long pipe of constant inner diameter. Units are SI: pressure in Pa, temperature in K, gas constant `R` in J/(kg K), length and diameter in m, mass flux `G` in kg/(m^2 s), mass flow in kg/s. `friction_factor` is the Darcy factor (4 times the Fanning factor). `loss` is the loss number `f L / D`; add the loss coefficient `K` of fittings to it. A scalar function returns `F.Result`. `Isothermal_Mass_Flux` returns an `Isothermal_Result`, and `Adiabatic_Mass_Flux` returns an `Adiabatic_Result`. Each of them has `Ok`, then `Value` (a record) or `Failure`. Errors are `Invalid_Input` (the name tells which input) and `No_Value`.

- `Isothermal_Choke_Pressure_Ratio (Loss)`: `p1/p2*` at the choke (no unit, at least 1).
- `Isothermal_Mass_Flux (P1, P2, Temperature, Gas_Constant, Friction_Factor, Length, Diameter)`: record `Isothermal_Flow` with `Mass_Flux`, `Outlet_Pressure`, `Choked`. `P2` must not exceed `P1`.
- `Isothermal_Outlet_Pressure (P1, Mass_Flux, Temperature, Gas_Constant, Friction_Factor, Length, Diameter)`: the outlet pressure in Pa. `No_Value` if the mass flux is above the choked maximum.
- `Isothermal_Inlet_Pressure (P2, Mass_Flux, Temperature, Gas_Constant, Friction_Factor, Length, Diameter)`: the inlet pressure in Pa.
- `Adiabatic_Mass_Flux (Gamma, P1, T1, P2, Gas_Constant, Loss)`: record `Adiabatic_Flow` with `Mass_Flux`, `Mach1`, `Mach2`, `Temperature2`, `Outlet_Pressure`, `Choked`. The flow is subsonic.
- `Volumetric_Flow_At_Reference (Mass_Flow, Gas_Constant, Reference_Pressure, Reference_Temperature)`: the volume flow in m^3/s.

Example (the AUnit test `Pipe flow replay and properties` replays the reference rows of `tests/pipe_flow/refs.rs` and tests invalid input):

```ada
package Pipe is new Ricemath_Pipe_Flow (Long_Float, Float_64);
R : constant Pipe.Isothermal_Result :=
  Pipe.Isothermal_Mass_Flux (5.0E5, 4.5E5, 300.0, 287.05, 0.02, 100.0, 0.05);
--  R.Ok, R.Value.Mass_Flux is about 117.121, R.Value.Choked is False
```

#### Nozzle flow, pipeline formulas and compressor work

The generic package `Ricemath_Nozzle_Pipeline (Real, F)` has the 31 functions of the Rust modules `nozzle`, `pipeline` and `compression` (plain forms). Units are SI. Most functions return `F.Result`. Several values come in a record: `Discharge_Result` (`Mass_Flow`, `Choked`), `Ratios_Result` (`R1`, `R2`, `R3`), `Regime_Result` (`Nozzle_Regime`), `Shock_Result` (`Shock_Mach`, `Shock_Area_Ratio`, `Exit_Mach`, `Total_Pressure_Ratio`) and `Flow_All_Result` (eight flows indexed by `Pipeline_Formula`). `Invalid_Input` names the first bad input; `No_Value` means no result. The AUnit test `Nozzle, pipeline and compression replay` replays `tests/data/nozzle_reference.tsv`, `tests/pipeline/refs.rs` and `tests/pipeline/refs_compression.rs` and tests invalid input.

```ada
package N is new Ricemath_Nozzle_Pipeline (Long_Float, Float_64);
Mdot : constant Float_64.Result := N.Choked_Mass_Flow (1.0e-4, 1.0e6, 300.0, 1.4, 287.0);
```

The `_u` forms of the Rust crate are not in Ada yet.

### Nozzle_Mass_Flow_Parameter

**In plain words:** Gives the dimensionless mass flow of the gas at a Mach number. Multiply it by the area and the stagnation pressure and divide by the square root of R times T0 to get kg/s.

**Inputs and units:**
- `Mach` (no unit): finite and at least 0.
- `K` (no unit): ratio of specific heats, finite and greater than 1.

**Result:** The dimensionless mass flow (no unit).

**It fails when:**
- `K` or `Mach` is outside its range (`Invalid_Input`).
- The result is not finite (`No_Value`).

**Ada call** (package `Ricemath_Nozzle_Pipeline`; `N` below is an instance of it):

```ada
function Mass_Flow_Parameter (Mach, K : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := N.Mass_Flow_Parameter (1.0, 1.4);
--  R.Ok, R.Value is about 0.6847314563772704
```

### Nozzle_Choked_Flow_Parameter

**In plain words:** Gives the dimensionless mass flow of a throat at Mach 1.

**Inputs and units:**
- `K` (no unit): finite and greater than 1.

**Result:** The dimensionless choked mass flow (no unit).

**It fails when:**
- `K` is outside its range (`Invalid_Input`).

**Ada call** (package `Ricemath_Nozzle_Pipeline`; `N` below is an instance of it):

```ada
function Choked_Flow_Parameter (K : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := N.Choked_Flow_Parameter (1.4);
--  R.Ok, R.Value is about 0.6847314563772704
```

### Nozzle_Mass_Flow

**In plain words:** Gives the mass flow through an area at a Mach number.

**Inputs and units:**
- `Area` (m^2), `P0` (Pa), `T0` (K): greater than 0.
- `Mach` (no unit): at least 0.
- `K` (no unit): greater than 1; `R` (J/(kg K)): greater than 0.

**Result:** The mass flow in kg/s.

**It fails when:**
- An input is outside its range (`Invalid_Input`, named by the argument).
- The result is not finite (`No_Value`).

**Ada call** (package `Ricemath_Nozzle_Pipeline`; `N` below is an instance of it):

```ada
function Mass_Flow (Area, Mach, P0, T0, K, R : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := N.Mass_Flow (0.001, 1.0, 1e6, 300.0, 1.4, 287.05);
--  R.Ok, R.Value is about 2.333355315510635 kg/s
```

### Nozzle_Choked_Mass_Flow

**In plain words:** Gives the mass flow of a choked throat: the largest flow that the stagnation state and the throat area allow.

**Inputs and units:**
- `Throat_Area` (m^2), `P0` (Pa), `T0` (K), `R` (J/(kg K)): greater than 0.
- `K` (no unit): greater than 1.

**Result:** The mass flow in kg/s.

**It fails when:**
- An input is outside its range (`Invalid_Input`).
- The result is not finite (`No_Value`).

**Ada call** (package `Ricemath_Nozzle_Pipeline`; `N` below is an instance of it):

```ada
function Choked_Mass_Flow (Throat_Area, P0, T0, K, R : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := N.Choked_Mass_Flow (0.001, 1e6, 300.0, 1.4, 287.05);
--  R.Ok, R.Value is about 2.333355315510635 kg/s
```

### Nozzle_Throat_Area_For_Mass_Flow

**In plain words:** Gives the throat area that passes a wanted choked mass flow.

**Inputs and units:**
- `Mdot` (kg/s), `P0` (Pa), `T0` (K), `R` (J/(kg K)): greater than 0.
- `K` (no unit): greater than 1.

**Result:** The throat area in m^2.

**It fails when:**
- An input is outside its range (`Invalid_Input`).
- The result is not finite (`No_Value`).

**Ada call** (package `Ricemath_Nozzle_Pipeline`; `N` below is an instance of it):

```ada
function Throat_Area_For_Mass_Flow (Mdot, P0, T0, K, R : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := N.Throat_Area_For_Mass_Flow (2.333355315510635, 1e6, 300.0, 1.4, 287.05);
--  R.Ok, R.Value is about 0.001 m^2
```

### Nozzle_Critical_Pressure_Ratio

**In plain words:** Gives the pressure ratio p/p0 at which a nozzle chokes.

**Inputs and units:**
- `K` (no unit): greater than 1.

**Result:** The critical ratio p*/p0 (no unit).

**It fails when:**
- `K` is outside its range (`Invalid_Input`).

**Ada call** (package `Ricemath_Nozzle_Pipeline`; `N` below is an instance of it):

```ada
function Critical_Pressure_Ratio (K : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := N.Critical_Pressure_Ratio (1.4);
--  R.Ok, R.Value is about 0.5282817877171742
```

### Nozzle_Discharge_Mass_Flow

**In plain words:** Gives the mass flow of a convergent nozzle or an orifice from the back pressure, and tells whether it is choked.

**Inputs and units:**
- `Area` (m^2), `P0` (Pa), `T0` (K), `R` (J/(kg K)): greater than 0.
- `Back_Pressure` (Pa): greater than 0 and at most `P0`.
- `K` (no unit): greater than 1; `Discharge_Coefficient`: greater than 0 (1 for the ideal nozzle).

**Result:** The pair (mass flow in kg/s, choked).

**It fails when:**
- An input is outside its range (`Invalid_Input`).
- The result is not finite (`No_Value`).

**Ada call** (package `Ricemath_Nozzle_Pipeline`; `N` below is an instance of it):

```ada
function Discharge_Mass_Flow (Area, P0, T0, Back_Pressure, K, R, Discharge_Coefficient : Real) return Discharge_Result;
```

**Example:**

```ada
D : constant N.Discharge_Result :=
  N.Discharge_Mass_Flow (0.001, 1e6, 300.0, 0.8e6, 1.4, 287.05, 1.0);
--  D.Ok, D.Value.Mass_Flow is about 1.910561223890074, D.Value.Choked is False
```

### Nozzle_Thrust_Coefficient

**In plain words:** Gives the thrust coefficient F/(p0 A*) of a nozzle with the supersonic design solution.

**Inputs and units:**
- `Area_Ratio` (no unit): at least 1.
- `Ambient_Pressure_Ratio` (no unit): pa/p0, at least 0 (0 is vacuum).
- `K` (no unit): greater than 1.

**Result:** The thrust coefficient (no unit).

**It fails when:**
- An input is outside its range (`Invalid_Input`).

**Ada call** (package `Ricemath_Nozzle_Pipeline`; `N` below is an instance of it):

```ada
function Thrust_Coefficient (Area_Ratio, Ambient_Pressure_Ratio, K : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := N.Thrust_Coefficient (2.0, 0.0, 1.4);
--  R.Ok, R.Value is about 1.4576000969485472
```

### Nozzle_Thrust

**In plain words:** Gives the thrust from the thrust coefficient.

**Inputs and units:**
- `Throat_Area` (m^2) and `P0` (Pa): greater than 0.
- `Coefficient` (no unit): finite.

**Result:** The thrust in N.

**It fails when:**
- An input is outside its range (`Invalid_Input`).
- The result is not finite (`No_Value`).

**Ada call** (package `Ricemath_Nozzle_Pipeline`; `N` below is an instance of it):

```ada
function Thrust (Throat_Area, P0, Coefficient : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := N.Thrust (0.001, 1e6, 1.5);
--  R.Ok, R.Value is about 1500.0 N
```

### Nozzle_Characteristic_Velocity

**In plain words:** Gives the characteristic velocity c* of the gas in the chamber.

**Inputs and units:**
- `T0` (K), `R` (J/(kg K)): greater than 0.
- `K` (no unit): greater than 1.

**Result:** The characteristic velocity in m/s.

**It fails when:**
- An input is outside its range (`Invalid_Input`).

**Ada call** (package `Ricemath_Nozzle_Pipeline`; `N` below is an instance of it):

```ada
function Characteristic_Velocity (T0, K, R : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := N.Characteristic_Velocity (3000.0, 1.2, 400.0);
--  R.Ok, R.Value is about 1689.1171380665114 m/s
```

### Nozzle_Specific_Impulse

**In plain words:** Gives the specific impulse in seconds from the thrust coefficient and the characteristic velocity.

**Inputs and units:**
- `Thrust_Coefficient` (no unit): finite.
- `Characteristic_Velocity` (m/s): greater than 0.

**Result:** The specific impulse in seconds.

**It fails when:**
- An input is outside its range (`Invalid_Input`).

**Ada call** (package `Ricemath_Nozzle_Pipeline`; `N` below is an instance of it):

```ada
function Specific_Impulse (Thrust_Coefficient, Characteristic_Velocity : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := N.Specific_Impulse (1.5, 1500.0);
--  R.Ok, R.Value is about 229.4 s
```

### Pipeline_Flow_All

**In plain words:** Gives the flow of all eight formulas at once, in the order of the enum, so you see how far they differ.

**Inputs and units:**
- `Input` (record `Pipeline_Input`): `Sg`, `T_Avg` (K), `Length` (m), `Diameter` (m), `P1` and `P2` (Pa); each is finite and above 0, and `P2` is below `P1`. `New_Pipeline_Input` sets the defaults (`Z_Avg` 1, `Efficiency` 1, `Viscosity` 1e-5 Pa s, `T_Std` 288.7 K, `P_Std` 101325 Pa).

**Result:** The eight flows in m^3/s, indexed by `Pipeline_Formula` (`Weymouth` to `Igt`).

**It fails when:**
- An input is not finite or not above 0, or `P2` is not below `P1` (`Invalid_Input`, with the name of the input).
- The result is not finite (`No_Value`).

**Ada call** (package `Ricemath_Nozzle_Pipeline`; `N` below is an instance of it):

```ada
function Pipeline_Flow_All (Input : Pipeline_Input) return Flow_All_Result;
```

**Example:**

```ada
Q : constant N.Flow_All_Result :=
  N.Pipeline_Flow_All (N.New_Pipeline_Input (0.693, 277.15, 160_000.0, 0.34, 9.0e6, 2.0e6));
--  Q.Ok, Q.Value (N.Weymouth) is about 34.86661992053716
```

### Fanno_Temperature_Ratio

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Fanno`):

```ada
function Fanno_Temperature_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Fanno.Fanno_Temperature_Ratio (1.4, 2.0);
```

### Fanno_Pressure_Ratio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Fanno`):

```ada
function Fanno_Pressure_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Fanno.Fanno_Pressure_Ratio (1.4, 2.0);
```

### Fanno_Density_Ratio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Fanno`):

```ada
function Fanno_Density_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Fanno.Fanno_Density_Ratio (1.4, 2.0);
```

### Fanno_Velocity_Ratio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Fanno`):

```ada
function Fanno_Velocity_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Fanno.Fanno_Velocity_Ratio (1.4, 2.0);
```

### Fanno_Total_Pressure_Ratio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Fanno`):

```ada
function Fanno_Total_Pressure_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Fanno.Fanno_Total_Pressure_Ratio (1.4, 2.0);
```

### Fanno_Friction_Parameter

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Fanno`):

```ada
function Fanno_Friction_Parameter (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Fanno.Fanno_Friction_Parameter (1.4, 2.0);
```

### Fanno_Mach_From_Friction_Parameter

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Value` (no unit): the friction parameter. It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Types:** `Gamma`: `Real`, `Value`: `Real`, `Branch`: `Regime`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `Gamma` or the input value is outside its allowed range (`Invalid_Input`). A supersonic value at or above the limit gives `No_Value`.
- The solver does not finish (`No_Convergence`).

**Ada call** (package `Ricemath_Fanno_Inverse`):

```ada
function Fanno_Mach_From_Friction_Parameter (Gamma, Value : Real; Branch : Regime) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Fanno_Inverse.Fanno_Mach_From_Friction_Parameter (1.4, 0.3, Subsonic);
```

### Fanno_Mach_From_Total_Pressure_Ratio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 1.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`, `Branch`: `Regime`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio below 1 gives `No_Value`.
- The solver does not finish (`No_Convergence`).

**Ada call** (package `Ricemath_Fanno_Inverse`):

```ada
function Fanno_Mach_From_Total_Pressure_Ratio (Gamma, Ratio : Real; Branch : Regime) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Fanno_Inverse.Fanno_Mach_From_Total_Pressure_Ratio (1.4, 0.9, Subsonic);
```

### Fanno_Mach_From_Temperature_Ratio

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): T/T*, the temperature over that at Mach 1. It is finite, above 0 and below (gamma + 1) / 2.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number (no unit).

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio of 0 or above (gamma + 1) / 2 gives `No_Value`.

**Ada call** (package `Ricemath_Fanno_Inverse`):

```ada
function Fanno_Mach_From_Temperature_Ratio (Gamma, Ratio : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Fanno_Inverse.Fanno_Mach_From_Temperature_Ratio (1.4, 1.1);
```

### Fanno_Mach_From_Pressure_Ratio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite and above 0.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number (no unit).

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio of 0 gives `No_Value`.

**Ada call** (package `Ricemath_Fanno_Inverse`):

```ada
function Fanno_Mach_From_Pressure_Ratio (Gamma, Ratio : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Fanno_Inverse.Fanno_Mach_From_Pressure_Ratio (1.4, 2.0);
```

### Isentropic_Temperature_Ratio

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio T0/T, the stagnation temperature over the local temperature (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Isentropic`):

```ada
function Isentropic_Temperature_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Isentropic.Isentropic_Temperature_Ratio (1.4, 2.0);
```

### Isentropic_Pressure_Ratio

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio p0/p, the stagnation pressure over the local pressure (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Isentropic`):

```ada
function Isentropic_Pressure_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Isentropic.Isentropic_Pressure_Ratio (1.4, 2.0);
```

### Isentropic_Density_Ratio

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio rho0/rho, the stagnation density over the local density (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Isentropic`):

```ada
function Isentropic_Density_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Isentropic.Isentropic_Density_Ratio (1.4, 2.0);
```

### Isentropic_Area_Ratio

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio A/A*, the flow area over the throat area (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Isentropic`):

```ada
function Isentropic_Area_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Isentropic.Isentropic_Area_Ratio (1.4, 2.0);
```

### Isentropic_Mach_From_Temperature_Ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): T0/T, the stagnation temperature over the local temperature. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number (no unit), at least 0.

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio below 1 gives `No_Value`.

**Ada call** (package `Ricemath_Isentropic_Inverse`):

```ada
function Isentropic_Mach_From_Temperature_Ratio (Gamma, Ratio : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Isentropic_Inverse.Isentropic_Mach_From_Temperature_Ratio (1.4, 2.0);
```

### Isentropic_Mach_From_Pressure_Ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): p0/p, the stagnation pressure over the local pressure. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number (no unit), at least 0.

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio below 1 gives `No_Value`.

**Ada call** (package `Ricemath_Isentropic_Inverse`):

```ada
function Isentropic_Mach_From_Pressure_Ratio (Gamma, Ratio : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Isentropic_Inverse.Isentropic_Mach_From_Pressure_Ratio (1.4, 2.0);
```

### Isentropic_Mach_From_Density_Ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): rho0/rho, the stagnation density over the local density. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number (no unit), at least 0.

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio below 1 gives `No_Value`.

**Ada call** (package `Ricemath_Isentropic_Inverse`):

```ada
function Isentropic_Mach_From_Density_Ratio (Gamma, Ratio : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Isentropic_Inverse.Isentropic_Mach_From_Density_Ratio (1.4, 2.0);
```

### Isentropic_Mach_From_Area_Ratio

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): A/A*, the flow area over the throat area. It is finite and at least 1.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`, `Branch`: `Regime`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio below 1 gives `No_Value`.
- The solver does not finish (`No_Convergence`).

**Ada call** (package `Ricemath_Isentropic_Inverse`):

```ada
function Isentropic_Mach_From_Area_Ratio (Gamma, Ratio : Real; Branch : Regime) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Isentropic_Inverse.Isentropic_Mach_From_Area_Ratio (1.4, 2.0, Subsonic);
```

### Normal_Shock_Mach

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio the Mach number after the shock (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Normal_Shock`):

```ada
function Normal_Shock_Mach (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Normal_Shock.Normal_Shock_Mach (1.4, 2.0);
```

### Normal_Shock_Pressure_Ratio

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio p2/p1, the pressure after the shock over the pressure before it (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Normal_Shock`):

```ada
function Normal_Shock_Pressure_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Normal_Shock.Normal_Shock_Pressure_Ratio (1.4, 2.0);
```

### Normal_Shock_Density_Ratio

**In plain words:** Tells you how much denser the gas gets across a straight shock.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio rho2/rho1, the density after the shock over the density before it (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Normal_Shock`):

```ada
function Normal_Shock_Density_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Normal_Shock.Normal_Shock_Density_Ratio (1.4, 2.0);
```

### Normal_Shock_Temperature_Ratio

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio T2/T1, the temperature after the shock over the temperature before it (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Normal_Shock`):

```ada
function Normal_Shock_Temperature_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Normal_Shock.Normal_Shock_Temperature_Ratio (1.4, 2.0);
```

### Normal_Shock_Total_Pressure_Ratio

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Normal_Shock`):

```ada
function Normal_Shock_Total_Pressure_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Normal_Shock.Normal_Shock_Total_Pressure_Ratio (1.4, 2.0);
```

### Normal_Shock_Pitot_Ratio

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Normal_Shock`):

```ada
function Normal_Shock_Pitot_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Normal_Shock.Normal_Shock_Pitot_Ratio (1.4, 2.0);
```

### Normal_Shock_Mach_From_Pressure_Ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): p2/p1, the pressure after the shock over that before it. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio below 1 gives `No_Value`.

**Ada call** (package `Ricemath_Normal_Shock_Inverse`):

```ada
function Normal_Shock_Mach_From_Pressure_Ratio (Gamma, Ratio : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Normal_Shock_Inverse.Normal_Shock_Mach_From_Pressure_Ratio (1.4, 2.0);
```

### Normal_Shock_Mach_From_Density_Ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): rho2/rho1, the density after the shock over that before it. It is finite, at least 1 and below (gamma + 1) / (gamma - 1).

**Types:** `Gamma`: `Real`, `Ratio`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio outside the range gives `No_Value`.

**Ada call** (package `Ricemath_Normal_Shock_Inverse`):

```ada
function Normal_Shock_Mach_From_Density_Ratio (Gamma, Ratio : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Normal_Shock_Inverse.Normal_Shock_Mach_From_Density_Ratio (1.4, 2.0);
```

### Normal_Shock_Mach_From_Temperature_Ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): T2/T1, the temperature after the shock over that before it (absolute temperatures). It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio below 1 gives `No_Value`.

**Ada call** (package `Ricemath_Normal_Shock_Inverse`):

```ada
function Normal_Shock_Mach_From_Temperature_Ratio (Gamma, Ratio : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Normal_Shock_Inverse.Normal_Shock_Mach_From_Temperature_Ratio (1.4, 2.0);
```

### Normal_Shock_Mach_From_Downstream_Mach

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach2` (no unit): the Mach number after the shock. It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1.

**Types:** `Gamma`: `Real`, `Mach2`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `Gamma` or `Mach2` is outside its allowed range (`Invalid_Input`). A `Mach2` outside the interval gives `No_Value`.

**Ada call** (package `Ricemath_Normal_Shock_Inverse`):

```ada
function Normal_Shock_Mach_From_Downstream_Mach (Gamma, Mach2 : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Normal_Shock_Inverse.Normal_Shock_Mach_From_Downstream_Mach (1.4, 0.6);
```

### Normal_Shock_Mach_From_Total_Pressure_Ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): p02/p01, the stagnation pressure after the shock over that before it. It is finite, above 0 and at most 1.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio of 0 or above 1 gives `No_Value`.
- The solver does not finish (`No_Convergence`).

**Ada call** (package `Ricemath_Normal_Shock_Inverse`):

```ada
function Normal_Shock_Mach_From_Total_Pressure_Ratio (Gamma, Ratio : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Normal_Shock_Inverse.Normal_Shock_Mach_From_Total_Pressure_Ratio (1.4, 0.9);
```

### Oblique_Shock_Deflection

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `Beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Types:** `Gamma`: `Real`, `Mach`: `Real`, `Beta`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The flow turning angle (radian).

**It fails when:**
- An input is outside its allowed range (`Invalid_Input`).
- The shock angle is below the Mach angle, so no shock exists (`No_Value`).

**Ada call** (package `Ricemath_Oblique`):

```ada
function Oblique_Shock_Deflection (Gamma, Mach, Beta : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Oblique.Oblique_Shock_Deflection (1.4, 2.0, 1.0);
```

### Oblique_Shock_Downstream_Mach

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `Beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Types:** `Gamma`: `Real`, `Mach`: `Real`, `Beta`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number after the shock (no unit).

**It fails when:**
- An input is outside its allowed range (`Invalid_Input`).
- The shock angle is below the Mach angle, so no shock exists (`No_Value`).

**Ada call** (package `Ricemath_Oblique`):

```ada
function Oblique_Shock_Downstream_Mach (Gamma, Mach, Beta : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Oblique.Oblique_Shock_Downstream_Mach (1.4, 2.0, 1.0);
```

### Oblique_Shock_Max_Deflection

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The largest turning angle (radian).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Oblique`):

```ada
function Oblique_Shock_Max_Deflection (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Oblique.Oblique_Shock_Max_Deflection (1.4, 2.0);
```

### Oblique_Shock_Max_Deflection_Wave_Angle

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The shock angle (radian) at the largest turn.

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Oblique`):

```ada
function Oblique_Shock_Max_Deflection_Wave_Angle (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Oblique.Oblique_Shock_Max_Deflection_Wave_Angle (1.4, 2.0);
```

### Oblique_Shock_Sonic_Wave_Angle

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The shock angle (radian) at which the Mach number after the shock is 1.

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Oblique`):

```ada
function Oblique_Shock_Sonic_Wave_Angle (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Oblique.Oblique_Shock_Sonic_Wave_Angle (1.4, 2.0);
```

### Oblique_Shock_Sonic_Deflection

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The turning angle (radian) at which the Mach number after the shock is 1.

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Oblique`):

```ada
function Oblique_Shock_Sonic_Deflection (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Oblique.Oblique_Shock_Sonic_Deflection (1.4, 2.0);
```

### Oblique_Shock_Wave_Angle

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `Theta` (radian): the angle by which the flow turns. It is finite and at least 0.
- `Branch` (`ShockBranch::Weak` or `ShockBranch::Strong`): which of the two possible shocks you want. The weak shock is the usual one.

**Types:** `Gamma`: `Real`, `Mach`: `Real`, `Theta`: `Real`, `Branch`: `Shock_Branch`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The shock angle (radian) of the branch that you chose.

**It fails when:**
- `Gamma`, `Mach` or `Theta` is outside its allowed range (`Invalid_Input`).
- `Theta` is above the largest turn, so the shock is detached (`No_Value`).
- The solver does not finish (`No_Convergence`).

**Ada call** (package `Ricemath_Oblique_Wave`):

```ada
function Oblique_Shock_Wave_Angle (Gamma, Mach, Theta : Real; Branch : Shock_Branch) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Oblique_Wave.Oblique_Shock_Wave_Angle (1.4, 2.0, 0.1, Weak);
```

### Prandtl_Meyer_Angle

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Prandtl-Meyer angle (radian). It is 0 at Mach 1.

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Prandtl_Meyer`):

```ada
function Prandtl_Meyer_Angle (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Prandtl_Meyer.Prandtl_Meyer_Angle (1.4, 2.0);
```

### Prandtl_Meyer_Max_Angle

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.

**Types:** `Gamma`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The limit angle (radian).

**It fails when:**
- `Gamma` is outside its allowed range (`Invalid_Input`).
- The result is not finite (`No_Value`).

**Ada call** (package `Ricemath_Prandtl_Meyer`):

```ada
function Prandtl_Meyer_Max_Angle (Gamma : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Prandtl_Meyer.Prandtl_Meyer_Max_Angle (1.4);
```

### Prandtl_Meyer_Mach

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Nu` (radian): the Prandtl-Meyer angle. It is finite, at least 0 and below the limit angle.

**Types:** `Gamma`: `Real`, `Nu`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number (no unit), at least 1.

**It fails when:**
- `Gamma` or `Nu` is outside its allowed range (`Invalid_Input`).
- `Nu` is at or above the limit angle (`No_Value`).
- The solver does not finish (`No_Convergence`).

**Ada call** (package `Ricemath_Prandtl_Meyer`):

```ada
function Prandtl_Meyer_Mach (Gamma, Nu : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Prandtl_Meyer.Prandtl_Meyer_Mach (1.4, 0.3);
```

### Expansion_Fan_Mach

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the Mach number before the corner. It is finite and at least 1.
- `Turn` (radian): the angle of the corner. It is finite and at least 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`, `Turn`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number after the corner (no unit).

**It fails when:**
- An input is outside its allowed range (`Invalid_Input`).
- The sum of the Prandtl-Meyer angle and the turn reaches the limit angle (`No_Value`).
- The solver does not finish (`No_Convergence`).

**Ada call** (package `Ricemath_Prandtl_Meyer`):

```ada
function Expansion_Fan_Mach (Gamma, Mach, Turn : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Prandtl_Meyer.Expansion_Fan_Mach (1.4, 2.0, 0.1);
```

### Mach_Angle

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

**Inputs and units:**
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Types:** `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach angle (radian). It is pi / 2 at Mach 1.

**It fails when:**
- `Mach` is outside its allowed range (`Invalid_Input`).
- The result is not finite (`No_Value`).

**Ada call** (package `Ricemath_Prandtl_Meyer`):

```ada
function Mach_Angle (Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Prandtl_Meyer.Mach_Angle (2.0);
```

### Rayleigh_Pressure_Ratio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Rayleigh`):

```ada
function Rayleigh_Pressure_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Rayleigh.Rayleigh_Pressure_Ratio (1.4, 2.0);
```

### Rayleigh_Temperature_Ratio

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Rayleigh`):

```ada
function Rayleigh_Temperature_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Rayleigh.Rayleigh_Temperature_Ratio (1.4, 2.0);
```

### Rayleigh_Density_Ratio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Rayleigh`):

```ada
function Rayleigh_Density_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Rayleigh.Rayleigh_Density_Ratio (1.4, 2.0);
```

### Rayleigh_Velocity_Ratio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Rayleigh`):

```ada
function Rayleigh_Velocity_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Rayleigh.Rayleigh_Velocity_Ratio (1.4, 2.0);
```

### Rayleigh_Total_Temperature_Ratio

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Rayleigh`):

```ada
function Rayleigh_Total_Temperature_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Rayleigh.Rayleigh_Total_Temperature_Ratio (1.4, 2.0);
```

### Rayleigh_Total_Pressure_Ratio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Types:** `Gamma`: `Real`, `Mach`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

**It fails when:**
- `Gamma` or `Mach` is outside its allowed range (`Invalid_Input`).
- The result is too large for the number type (`No_Value`).

**Ada call** (package `Ricemath_Rayleigh`):

```ada
function Rayleigh_Total_Pressure_Ratio (Gamma, Mach : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Rayleigh.Rayleigh_Total_Pressure_Ratio (1.4, 2.0);
```

### Rayleigh_Mach_From_Total_Temperature_Ratio

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): T0/T0*, the stagnation temperature over that at Mach 1. It is finite and at least 0. The branch gives the upper limit.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`, `Branch`: `Regime`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio outside the range of the branch gives `No_Value`.
- The solver does not finish (`No_Convergence`).

**Ada call** (package `Ricemath_Rayleigh_Inverse`):

```ada
function Rayleigh_Mach_From_Total_Temperature_Ratio (Gamma, Ratio : Real; Branch : Regime) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Rayleigh_Inverse.Rayleigh_Mach_From_Total_Temperature_Ratio (1.4, 0.8, Subsonic);
```

### Rayleigh_Mach_From_Total_Pressure_Ratio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 0. The branch gives the range.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`, `Branch`: `Regime`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio outside the range of the branch gives `No_Value`.
- The solver does not finish (`No_Convergence`).

**Ada call** (package `Ricemath_Rayleigh_Inverse`):

```ada
function Rayleigh_Mach_From_Total_Pressure_Ratio (Gamma, Ratio : Real; Branch : Regime) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Rayleigh_Inverse.Rayleigh_Mach_From_Total_Pressure_Ratio (1.4, 0.9, Subsonic);
```

### Rayleigh_Mach_From_Pressure_Ratio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**Inputs and units:**
- `Gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `Ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite, above 0 and below gamma + 1.

**Types:** `Gamma`: `Real`, `Ratio`: `Real`. `Real` is `Float` or `Long_Float`; the result is `F.Result`.

**Result:** The Mach number (no unit).

**It fails when:**
- `Gamma` or `Ratio` is outside its allowed range (`Invalid_Input`). A ratio of 0 or at least gamma + 1 gives `No_Value`.

**Ada call** (package `Ricemath_Rayleigh_Inverse`):

```ada
function Rayleigh_Mach_From_Pressure_Ratio (Gamma, Ratio : Real) return F.Result;
```

**Example:**

```ada
R : constant F.Result := Rayleigh_Inverse.Rayleigh_Mach_From_Pressure_Ratio (1.4, 1.5);
```

## Example

The program below is `ada/examples/example_report.adb`. It uses three modules and shows one error. The AUnit test `Docs` compares this code and this output with the files.

<!-- ada/examples/example_report.adb -->
```ada
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Fluid_Compressible;
with Ricemath_Isentropic;
with Ricemath_Normal_Shock;
with Ricemath_Rayleigh;

function Example_Report return String is
   package F renames Ricemath_Fluid_Compressible.Float_64;
   package Isentropic is new Ricemath_Isentropic (Long_Float, F);
   package Shock is new Ricemath_Normal_Shock (Long_Float, F);
   package Heat is new Ricemath_Rayleigh (Long_Float, F);
   New_Line : constant Character := Character'Val (10);
   Gamma    : constant Long_Float := 1.4;
   Mach     : constant Long_Float := 2.0;

   function Image (Item : F.Result) return String;

   function Image (Item : F.Result) return String is
      Text : String (1 .. 12);
   begin
      if not Item.Ok then
         return Ricemath_Fluid_Compressible.Display (Item.Failure);
      end if;
      Ada.Long_Float_Text_IO.Put (Text, Item.Value, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Image;
begin
   return
     "T0/T: "
     & Image (Isentropic.Isentropic_Temperature_Ratio (Gamma, Mach))
     & New_Line
     & "p0/p: "
     & Image (Isentropic.Isentropic_Pressure_Ratio (Gamma, Mach))
     & New_Line
     & "p2/p1: "
     & Image (Shock.Normal_Shock_Pressure_Ratio (Gamma, Mach))
     & New_Line
     & "Rayleigh T/T*: "
     & Image (Heat.Rayleigh_Temperature_Ratio (Gamma, Mach))
     & New_Line
     & "Error: "
     & Image (Isentropic.Isentropic_Temperature_Ratio (1.0, Mach));
end Example_Report;
```

<!-- expected output of example_report -->
```text
T0/T: 1.800000
p0/p: 7.824449
p2/p1: 4.500000
Rayleigh T/T*: 0.528926
Error: invalid input gamma: must be finite and greater than 1
```

Gamma 1.4 and Mach 2.0 are the inputs; the last line passes `gamma` = 1.0, which is not allowed. Build and run it with `gprbuild -P ada/examples/examples.gpr`.

## Numbers with an uncertainty (optional)

A worked example in each language is in the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md).

This section is optional. The plain calls above do not change: a program that uses only plain calls needs no new type. Plain calls with bare literals compile as before.

All 62 functions have a measured form: `Nozzle_Mass_Flow_Parameter`, `Nozzle_Choked_Flow_Parameter`, `Nozzle_Mass_Flow`, `Nozzle_Choked_Mass_Flow`, `Nozzle_Throat_Area_For_Mass_Flow`, `Nozzle_Critical_Pressure_Ratio`, `Nozzle_Discharge_Mass_Flow`, `Nozzle_Thrust_Coefficient`, `Nozzle_Thrust`, `Nozzle_Characteristic_Velocity`, `Nozzle_Specific_Impulse`, `Pipeline_Flow_All`, `Fanno_Temperature_Ratio`, `Fanno_Pressure_Ratio`, `Fanno_Density_Ratio`, `Fanno_Velocity_Ratio`, `Fanno_Total_Pressure_Ratio`, `Fanno_Friction_Parameter`, `Fanno_Mach_From_Friction_Parameter`, `Fanno_Mach_From_Total_Pressure_Ratio`, `Fanno_Mach_From_Temperature_Ratio`, `Fanno_Mach_From_Pressure_Ratio`, `Isentropic_Temperature_Ratio`, `Isentropic_Pressure_Ratio`, `Isentropic_Density_Ratio`, `Isentropic_Area_Ratio`, `Isentropic_Mach_From_Temperature_Ratio`, `Isentropic_Mach_From_Pressure_Ratio`, `Isentropic_Mach_From_Density_Ratio`, `Isentropic_Mach_From_Area_Ratio`, `Normal_Shock_Mach`, `Normal_Shock_Pressure_Ratio`, `Normal_Shock_Density_Ratio`, `Normal_Shock_Temperature_Ratio`, `Normal_Shock_Total_Pressure_Ratio`, `Normal_Shock_Pitot_Ratio`, `Normal_Shock_Mach_From_Pressure_Ratio`, `Normal_Shock_Mach_From_Density_Ratio`, `Normal_Shock_Mach_From_Temperature_Ratio`, `Normal_Shock_Mach_From_Downstream_Mach`, `Normal_Shock_Mach_From_Total_Pressure_Ratio`, `Oblique_Shock_Deflection`, `Oblique_Shock_Downstream_Mach`, `Oblique_Shock_Max_Deflection`, `Oblique_Shock_Max_Deflection_Wave_Angle`, `Oblique_Shock_Sonic_Wave_Angle`, `Oblique_Shock_Sonic_Deflection`, `Oblique_Shock_Wave_Angle`, `Prandtl_Meyer_Angle`, `Prandtl_Meyer_Max_Angle`, `Prandtl_Meyer_Mach`, `Expansion_Fan_Mach`, `Mach_Angle`, `Rayleigh_Pressure_Ratio`, `Rayleigh_Temperature_Ratio`, `Rayleigh_Density_Ratio`, `Rayleigh_Velocity_Ratio`, `Rayleigh_Total_Temperature_Ratio`, `Rayleigh_Total_Pressure_Ratio`, `Rayleigh_Mach_From_Total_Temperature_Ratio`, `Rayleigh_Mach_From_Total_Pressure_Ratio`, `Rayleigh_Mach_From_Pressure_Ratio`. Each takes one `F.Measured` (`Value`, `Std_Dev`) for each input, in the order of the plain call, and returns an `F.Measured_Result`. The result holds `Item` (value and deviation), `Grad` (the gradient, in input order) and `Remark` (the note). `F.Image (Remark)` gives the note text: it is empty, or `near_limit: ` and the input name when the interval of two deviations leaves the valid range.

Plain call and measured call side by side (the program is `ada/examples/example_measured.adb`):

```ada
Plain    : constant F.Result := I.Isentropic_Pressure_Ratio (1.4, 2.0);
Measured : constant F.Measured_Result :=
  I.Isentropic_Pressure_Ratio ((1.4, 0.002), (2.0, 0.02));
--  Measured.Item.Value = Plain.Value (same bits)
--  Measured.Item.Std_Dev, Measured.Grad (1 .. 2), F.Image (Measured.Remark)
```

<!-- expected output of example_measured -->
```text
Plain: 7.824449
Value: 7.824449
Std_Dev: 0.243451
Grad (1): 1.683995
Grad (2): 12.171365
Remark: []
```

An extra argument `R` (a 2 by 2 `F.Correlation`) gives linked inputs. The variance is the full sum of `g(i) g(j) u(i) u(j) r(i, j)`. A negative, infinite or NaN deviation gives `Invalid_Input` with the name `std_dev`.

## Release notes

The newest release is first.

### Unreleased

- The Ada port has all 50 functions. It has `Float` and `Long_Float` versions, one page, one checked example and the Alire description.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-compressible/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

# ricemath-fluid-compressible, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#vb)

This library does the arithmetic of gas flow at high speed. Think of air that rushes through a rocket nozzle, a jet engine inlet or a supersonic wind tunnel. At such speeds the air gets squeezed and heated, and simple rules do not work. The library gives you the right formulas, ready to call from your own program. Engineers, students and hobby builders use it. For example, air moves at twice the speed of sound. You call `isentropic_pressure_ratio` and learn that the pressure in the tank that feeds this flow is about 7.8 times the pressure in the flow. The library assumes a perfect gas (a gas with simple, constant properties). Each function checks its inputs and returns an error when an input makes no sense.

In Excel you type a formula in a cell, for example `=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4, 2)`. All 50 functions of the library are there. They give double precision numbers.

## Install

The library is in this repository only. It is in no package registry and not in the Office store. Build it from a checkout. There are two add-ins. Both use the same names. Load only one of them.

| | Office add-in | XLL add-in |
| --- | --- | --- |
| Works in | Excel on the web, on Mac and on Windows | 64-bit desktop Excel for Windows only |
| Needs | A local HTTPS web server for the files | No server |
| Choose it when | You use Excel on the web or on a Mac | You use Windows desktop Excel and want native speed |
| Install steps | Below, and in the technical notes | [The XLL page](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel-xll.md) |

Choose the XLL add-in on Windows desktop Excel. Choose the Office add-in in all other cases.

**Office add-in.** Run these commands from the repository root. They need the Rust `wasm32-unknown-unknown` target and Node.js.

```sh
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-fluid-compressible-wasm
node excel/tools/addin.mjs build target/excel/dist
```

Then do these steps:

1. Serve `target/excel/dist` over HTTPS on `localhost:3000`. Use a certificate that Excel trusts.
2. In Excel, choose **Insert > Add-ins > Upload My Add-in**. Select `target/excel/dist/manifest.xml`.
3. Type `=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2)` in a cell. The result must be `7.82444906687`.

**XLL add-in.** The page [Excel XLL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel-xll.md) shows how to build `ricemath_fluidcompressible.xll` and how to load it. In short: put the file in a trusted folder, unblock it in its file properties, then choose **File > Options > Add-ins > Excel Add-ins > Go > Browse**. The XLL is not code-signed. Windows may warn about it.

Supported: the Office add-in runs where Excel has custom functions and a shared runtime. The XLL runs on 64-bit Windows. There is no import line. The formulas work in every sheet after the add-in is loaded.

## Quick start

Type this formula in a cell. It gives a result. The argument separator can be a semicolon in your region.

```text
=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2) = 7.82444906687
```

The next formulas have a wrong input. In the first one, `gamma` must be greater than 1. In the second one, the branch must be 0 or 1. Excel shows the error code in the cell. The text after the code is the message that Excel shows when you hover over the cell.

```text
=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1,2) = #NUM!: invalid_input (status 1): gamma: must be finite and greater than 1
=COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE(1.4,2,0.2,2) = #VALUE!: bad_call (status 100): an explicit valid branch is required
```

The first formula shows `#NUM!`. The second one shows `#VALUE!`.

## Functions

Each name starts with `COMPRESSIBLE.`. Select a name to go to its section.

| Name | What it does |
| --- | --- |
| [`ADIABATIC_MASS_FLUX`](#adiabatic_mass_flux) | Tells you how much gas flows through a long pipe with friction when the pipe is insulated, from the pressure at both ends. |
| [`COMPRESSION_POWER`](#compression_power) | Tells you the power of a compressor from the work per mole and the molar flow. |
| [`COMPRESSION_POWER_MASS`](#compression_power_mass) | Tells you the power of a compressor from the work per mole, the molar mass and the mass flow. |
| [`CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL`](#conical_shock_flow_taylor_maccoll) | Tells you the cone shape and surface flow that fit a known shock angle around a sharp cone pointed into the flow. |
| [`CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL`](#conical_shock_max_cone_angle_taylor_maccoll) | Tells you the widest sharp cone whose shock can remain attached at the given speed. |
| [`CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL`](#conical_shock_wave_angle_taylor_maccoll) | Tells you the shock angle around a sharp cone when you know the cone half angle. |
| [`END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO`](#end_wall_reflected_shock_pressure_ratio) | Tells you how much a moving shock raises the pressure again when it reflects from the closed end of a tube. |
| [`EXPANSION_FAN_MACH`](#expansion_fan_mach) | Tells you the Mach number after a flow turns around a convex corner. |
| [`FANNO_DENSITY_RATIO`](#fanno_density_ratio) | Tells you how the density compares with its value at Mach 1 in a duct with friction. |
| [`FANNO_FRICTION_PARAMETER`](#fanno_friction_parameter) | Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. |
| [`FANNO_MACH_FROM_FRICTION_PARAMETER`](#fanno_mach_from_friction_parameter) | Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. |
| [`FANNO_MACH_FROM_PRESSURE_RATIO`](#fanno_mach_from_pressure_ratio) | Tells you the Mach number when you know the pressure compared with its value at Mach 1. |
| [`FANNO_MACH_FROM_TEMPERATURE_RATIO`](#fanno_mach_from_temperature_ratio) | Tells you the Mach number when you know the temperature compared with its value at Mach 1. |
| [`FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO`](#fanno_mach_from_total_pressure_ratio) | Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. |
| [`FANNO_PRESSURE_RATIO`](#fanno_pressure_ratio) | Tells you how the pressure compares with its value at Mach 1 in a duct with friction. |
| [`FANNO_TEMPERATURE_RATIO`](#fanno_temperature_ratio) | Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction. |
| [`FANNO_TOTAL_PRESSURE_RATIO`](#fanno_total_pressure_ratio) | Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. |
| [`FANNO_VELOCITY_RATIO`](#fanno_velocity_ratio) | Tells you how the gas speed compares with its value at Mach 1 in a duct with friction. |
| [`ISENTROPIC_AREA_RATIO`](#isentropic_area_ratio) | Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). |
| [`ISENTROPIC_DENSITY_RATIO`](#isentropic_density_ratio) | Tells you how much less dense the moving gas is than the same gas at rest. |
| [`ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC`](#isentropic_efficiency_from_polytropic) | Tells you the isentropic efficiency of a compressor from its polytropic efficiency and its pressure ratio. |
| [`ISENTROPIC_MACH_FROM_AREA_RATIO`](#isentropic_mach_from_area_ratio) | Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. |
| [`ISENTROPIC_MACH_FROM_DENSITY_RATIO`](#isentropic_mach_from_density_ratio) | Tells you the Mach number when you know the ratio of tank density to local density. |
| [`ISENTROPIC_MACH_FROM_PRESSURE_RATIO`](#isentropic_mach_from_pressure_ratio) | Tells you the Mach number when you know the ratio of tank pressure to local pressure. |
| [`ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO`](#isentropic_mach_from_temperature_ratio) | Tells you the Mach number when you know the ratio of tank temperature to local temperature. |
| [`ISENTROPIC_PRESSURE_RATIO`](#isentropic_pressure_ratio) | Tells you how much lower the pressure is in the moving gas than in the same gas at rest. |
| [`ISENTROPIC_T_RISE_COMPRESSION`](#isentropic_t_rise_compression) | Tells you how much the gas temperature rises in a compressor. |
| [`ISENTROPIC_TEMPERATURE_RATIO`](#isentropic_temperature_ratio) | Tells you how much colder the moving gas is than the same gas at rest. |
| [`ISENTROPIC_WORK_COMPRESSION`](#isentropic_work_compression) | Tells you the work to compress one mole of gas in a compressor with an isentropic efficiency. |
| [`ISOTHERMAL_CHOKE_PRESSURE_RATIO`](#isothermal_choke_pressure_ratio) | Tells you how far the pressure can fall along a long pipe with friction before the flow chokes (cannot flow faster), when the gas stays at one temperature. |
| [`ISOTHERMAL_INLET_PRESSURE`](#isothermal_inlet_pressure) | Tells you the pressure at the start of a long pipe with friction, when you know the outlet pressure and the mass flux, for gas at one temperature. |
| [`ISOTHERMAL_MASS_FLUX`](#isothermal_mass_flux) | Tells you how much gas flows through a long pipe with friction when you know the pressure at both ends and the gas stays at one temperature. |
| [`ISOTHERMAL_OUTLET_PRESSURE`](#isothermal_outlet_pressure) | Tells you the pressure at the end of a long pipe with friction, when you know the inlet pressure and the mass flux, for gas at one temperature. |
| [`ISOTHERMAL_WORK_COMPRESSION`](#isothermal_work_compression) | Tells you the work to compress one mole of gas at constant temperature. |
| [`MACH_ANGLE`](#mach_angle) | Tells you the angle of the faint wave that a supersonic flow makes. |
| [`NORMAL_SHOCK_DENSITY_RATIO`](#normal_shock_density_ratio) | Tells you how much denser the gas gets across a straight shock. |
| [`NORMAL_SHOCK_MACH`](#normal_shock_mach) | Tells you how fast the gas moves after a straight shock, as a Mach number. |
| [`NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO`](#normal_shock_mach_from_density_ratio) | Tells you how fast the flow was before a straight shock, when you know the density jump. |
| [`NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH`](#normal_shock_mach_from_downstream_mach) | Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock. |
| [`NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO`](#normal_shock_mach_from_pressure_ratio) | Tells you how fast the flow was before a straight shock, when you know the pressure jump. |
| [`NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO`](#normal_shock_mach_from_temperature_ratio) | Tells you how fast the flow was before a straight shock, when you know the temperature jump. |
| [`NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO`](#normal_shock_mach_from_total_pressure_ratio) | Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost. |
| [`NORMAL_SHOCK_PITOT_RATIO`](#normal_shock_pitot_ratio) | Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. |
| [`NORMAL_SHOCK_PRESSURE_RATIO`](#normal_shock_pressure_ratio) | Tells you how much the pressure rises across a straight shock. |
| [`NORMAL_SHOCK_TEMPERATURE_RATIO`](#normal_shock_temperature_ratio) | Tells you how much hotter the gas gets across a straight shock. |
| [`NORMAL_SHOCK_TOTAL_PRESSURE_RATIO`](#normal_shock_total_pressure_ratio) | Tells you how much of the stagnation pressure a straight shock destroys. |
| [`NOZZLE_CHARACTERISTIC_VELOCITY`](#nozzle_characteristic_velocity) | Tells you the characteristic velocity c* of a perfect gas in a choked nozzle. |
| [`NOZZLE_CHOKED_FLOW_PARAMETER`](#nozzle_choked_flow_parameter) | Tells you the mass flow parameter at Mach 1, the largest one. |
| [`NOZZLE_CHOKED_MASS_FLOW`](#nozzle_choked_mass_flow) | Tells you the mass flow of a choked nozzle (Mach 1 in the throat). |
| [`NOZZLE_CRITICAL_PRESSURE_RATIO`](#nozzle_critical_pressure_ratio) | Tells you the ratio of the back pressure to the total pressure at which the throat chokes. |
| [`NOZZLE_DISCHARGE_MASS_FLOW`](#nozzle_discharge_mass_flow) | Tells you the mass flow out of a vessel through an opening, for a given back pressure. |
| [`NOZZLE_MASS_FLOW`](#nozzle_mass_flow) | Tells you the mass flow of a perfect gas through a section of a nozzle where the Mach number is known. |
| [`NOZZLE_MASS_FLOW_PARAMETER`](#nozzle_mass_flow_parameter) | Tells you the mass flow of a perfect gas through a nozzle section as a number without unit, for one Mach number. |
| [`NOZZLE_PRESSURE_RATIOS`](#nozzle_pressure_ratios) | Tells you the three back pressure ratios that limit the regimes of a converging-diverging nozzle. |
| [`NOZZLE_REGIME`](#nozzle_regime) | Tells you in which regime a converging-diverging nozzle works for a back pressure. |
| [`NOZZLE_SHOCK_LOCATION`](#nozzle_shock_location) | Tells you where the normal shock stands in the diverging part of a nozzle. |
| [`NOZZLE_SPECIFIC_IMPULSE`](#nozzle_specific_impulse) | Tells you the specific impulse from the thrust coefficient and the characteristic velocity. |
| [`NOZZLE_THROAT_AREA_FOR_MASS_FLOW`](#nozzle_throat_area_for_mass_flow) | Tells you the throat area that gives a wanted mass flow in a choked nozzle. |
| [`NOZZLE_THRUST`](#nozzle_thrust) | Tells you the thrust from the throat area, the chamber pressure and the thrust coefficient. |
| [`NOZZLE_THRUST_COEFFICIENT`](#nozzle_thrust_coefficient) | Tells you the thrust coefficient of a nozzle for an ambient pressure. |
| [`OBLIQUE_SHOCK_DEFLECTION`](#oblique_shock_deflection) | Tells you how far a slanted shock turns the flow, when you know the angle of the shock. |
| [`OBLIQUE_SHOCK_DOWNSTREAM_MACH`](#oblique_shock_downstream_mach) | Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock. |
| [`OBLIQUE_SHOCK_MAX_DEFLECTION`](#oblique_shock_max_deflection) | Tells you the largest turn that an attached slanted shock can make at a given Mach number. |
| [`OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE`](#oblique_shock_max_deflection_wave_angle) | Tells you the angle of the shock when the turn is the largest one possible. |
| [`OBLIQUE_SHOCK_REGULAR_REFLECTION`](#oblique_shock_regular_reflection) | Tells you the flow state after a slanted shock hits a flat wall and a second shock turns the flow back along the wall. |
| [`OBLIQUE_SHOCK_SONIC_DEFLECTION`](#oblique_shock_sonic_deflection) | Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1. |
| [`OBLIQUE_SHOCK_SONIC_WAVE_ANGLE`](#oblique_shock_sonic_wave_angle) | Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. |
| [`OBLIQUE_SHOCK_WAVE_ANGLE`](#oblique_shock_wave_angle) | Tells you the angle of the shock that a wedge makes, when you know the wedge turn. |
| [`PIPELINE_DIAMETER`](#pipeline_diameter) | Tells you the inner diameter that gives the flow `q`, with the formula that you name. |
| [`PIPELINE_FLOW`](#pipeline_flow) | Tells you the volume flow of natural gas in a long pipe from the pressures at both ends, with the formula that you name. |
| [`PIPELINE_FLOW_ALL`](#pipeline_flow_all) | Tells you the volume flow of the eight pipeline formulas for the same input. |
| [`PIPELINE_INLET_PRESSURE`](#pipeline_inlet_pressure) | Tells you the inlet pressure that gives the flow `q`, with the formula that you name. |
| [`PIPELINE_LENGTH`](#pipeline_length) | Tells you the length of the pipe that gives the flow `q`, with the formula that you name. |
| [`PIPELINE_OUTLET_PRESSURE`](#pipeline_outlet_pressure) | Tells you the outlet pressure that gives the flow `q`, with the formula that you name. |
| [`POLYTROPIC_EFFICIENCY_FROM_EXPONENT`](#polytropic_efficiency_from_exponent) | Tells you the polytropic efficiency for a polytropic exponent. |
| [`POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC`](#polytropic_efficiency_from_isentropic) | Tells you the polytropic efficiency of a compressor from its isentropic efficiency and its pressure ratio. |
| [`POLYTROPIC_EXPONENT`](#polytropic_exponent) | Tells you the polytropic exponent for a polytropic efficiency. |
| [`PRANDTL_MEYER_ANGLE`](#prandtl_meyer_angle) | Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. |
| [`PRANDTL_MEYER_MACH`](#prandtl_meyer_mach) | Tells you the Mach number that goes with a given Prandtl-Meyer angle. |
| [`PRANDTL_MEYER_MAX_ANGLE`](#prandtl_meyer_max_angle) | Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give. |
| [`RAYLEIGH_DENSITY_RATIO`](#rayleigh_density_ratio) | Tells you how the density compares with its value at Mach 1 in a duct with heating. |
| [`RAYLEIGH_MACH_FROM_PRESSURE_RATIO`](#rayleigh_mach_from_pressure_ratio) | Tells you the Mach number when you know the pressure compared with its value at Mach 1. |
| [`RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO`](#rayleigh_mach_from_total_pressure_ratio) | Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. |
| [`RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO`](#rayleigh_mach_from_total_temperature_ratio) | Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. |
| [`RAYLEIGH_PRESSURE_RATIO`](#rayleigh_pressure_ratio) | Tells you how the pressure compares with its value at Mach 1 in a duct with heating. |
| [`RAYLEIGH_TEMPERATURE_RATIO`](#rayleigh_temperature_ratio) | Tells you how the temperature compares with its value at Mach 1 in a duct with heating. |
| [`RAYLEIGH_TOTAL_PRESSURE_RATIO`](#rayleigh_total_pressure_ratio) | Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating. |
| [`RAYLEIGH_TOTAL_TEMPERATURE_RATIO`](#rayleigh_total_temperature_ratio) | Tells you how much heat the flow can still take before it reaches Mach 1. |
| [`RAYLEIGH_VELOCITY_RATIO`](#rayleigh_velocity_ratio) | Tells you how the gas speed compares with its value at Mach 1 in a duct with heating. |
| [`SHOCK_POLAR_PRESSURE`](#shock_polar_pressure) | Tells you the turn and pressure rise behind a slanted shock so you can draw the possible downstream states. |
| [`SHOCK_POLAR_VELOCITY`](#shock_polar_velocity) | Tells you the two parts of the speed behind a slanted shock so you can draw how the flow changes direction. |
| [`VIBRATIONAL_GAMMA`](#vibrational_gamma) | Tells you how molecular vibration changes the way a hot gas stores heat. |
| [`VIBRATIONAL_ISENTROPIC_MACH`](#vibrational_isentropic_mach) | Tells you the speed of a hot gas from its temperature drop while allowing the molecules to store energy in vibration. |
| [`VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO`](#vibrational_isentropic_pressure_ratio) | Tells you how pressure changes between a hot gas at rest and the moving gas while allowing molecular vibration. |
| [`VIBRATIONAL_NORMAL_SHOCK`](#vibrational_normal_shock) | Tells you the pressure, density and temperature rise across a normal shock when hot molecules can vibrate. |
| [`VOLUMETRIC_FLOW_AT_REFERENCE`](#volumetric_flow_at_reference) | Tells you the volume flow that a mass flow has at a reference pressure and temperature, for an ideal gas. |

Arguments:

- Ratios, Mach numbers and gamma have no unit. Angles are in radians.
- Each input is one cell with one number. Do not pass a range of many cells.
- Every number must be finite.
- A star (`*`) is the sonic state of the same Fanno or Rayleigh flow. A zero (`p0`) is the stagnation state.
- In `4 f L* / D`, `f` is the Fanning friction factor. The Darcy factor is `4 f`.
- `regime` must be the whole number `0` (subsonic) or `1` (supersonic). `branch` must be `0` (weak) or `1` (strong). There is no default.

### `ADIABATIC_MASS_FLUX`

**In plain words:** Tells you how much gas flows through a long pipe with friction when the pipe is insulated, from the pressure at both ends. It gives one row of six numbers.

- **Call:** `=COMPRESSIBLE.ADIABATIC_MASS_FLUX(gamma, p1, t1, p2, gas_constant, loss)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `p1` | number | pascal | The pressure at the inlet of the pipe. | finite and greater than 0. |
  | `t1` | number | kelvin | The gas temperature at the inlet. | finite and greater than 0. |
  | `p2` | number | pascal | The pressure at the outlet of the pipe. | finite, greater than 0 and at most p1. |
  | `gas_constant` | number | J kg^-1 K^-1 | The specific gas constant of the gas (287.05 for air). | finite and greater than 0. |
  | `loss` | number | no unit | The loss number f L / D with the Darcy friction factor. Add the loss coefficient K of fittings to it. | finite and greater than 0. |

- **Result:** One row of six numbers. The mass flux G (kg/(m^2 s)), the Mach number at the inlet, the Mach number at the outlet, the temperature at the outlet (K), the outlet pressure (Pa), then 1 if the flow is choked and 0 if not. A choked flow has Mach 1 at the outlet.
- **Errors:**
  - An input is outside its allowed range, or `p2` is above `p1` (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.ADIABATIC_MASS_FLUX(1.4,300000,300,250000,287.05,5) = 244.330321073, 0.201990756676, 0.241963369331, 298.947562875, 250000.000000, 0.00000000000
  ```

- **Method:** Fanno flow: a bisection on the inlet Mach number with the Fanno friction parameter and pressure ratio. The flow is subsonic.

### `EXPANSION_FAN_MACH`

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

- **Call:** `=COMPRESSIBLE.EXPANSION_FAN_MACH(gamma, mach, turn)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The Mach number before the corner. | finite and at least 1. |
  | `turn` | number | radians | The angle of the corner. | finite, at least 0; prandtl_meyer_angle + turn below its limit. |

- **Result:** A number. The Mach number after the corner (no unit).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The sum of the Prandtl-Meyer angle and the turn reaches the limit angle (cell `#NUM!`). Change the inputs, because no answer exists for them.
  - The solver does not finish (cell `#VALUE!`). Change the inputs and try again.
- **Example:**

  ```text
  =COMPRESSIBLE.EXPANSION_FAN_MACH(1.4,2,0.2) = 2.44550485239
  ```

- **Method:** Adds the turn to the Prandtl-Meyer angle, then inverts the formula.

### `FANNO_DENSITY_RATIO`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

- **Call:** `=COMPRESSIBLE.FANNO_DENSITY_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and greater than 0. |

- **Result:** A number. The ratio rho/rho*, the density over the density at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_DENSITY_RATIO(1.4,2) = 0.612372435696
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `FANNO_FRICTION_PARAMETER`

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

- **Call:** `=COMPRESSIBLE.FANNO_FRICTION_PARAMETER(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and greater than 0. |

- **Result:** A number. The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_FRICTION_PARAMETER(1.4,2) = 0.304996502581
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `FANNO_MACH_FROM_FRICTION_PARAMETER`

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `=COMPRESSIBLE.FANNO_MACH_FROM_FRICTION_PARAMETER(gamma, value, regime)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `value` | number | no unit | The friction parameter. | finite and at least 0; on the supersonic branch below (gamma + 1)/(2 gamma) ln((gamma + 1)/(gamma - 1)) - 1/gamma. |
  | `regime` | whole number | no unit | Which of the two possible answers you want. | 0 subsonic, 1 supersonic; finite whole number. |

- **Result:** A number. The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `gamma` or the input value is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A supersonic value at or above the limit gives `#NUM!`.
  - The solver does not finish (cell `#VALUE!`). Change the inputs and try again.
  - `regime` is not the whole number 0 or 1 (cell `#VALUE!`). Use 0 or 1.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_MACH_FROM_FRICTION_PARAMETER(1.4,0.3,0) = 0.659170298928
  ```

- **Method:** Finds the root of the friction parameter formula with a bracketing solver.

### `FANNO_MACH_FROM_PRESSURE_RATIO`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

- **Call:** `=COMPRESSIBLE.FANNO_MACH_FROM_PRESSURE_RATIO(gamma, ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P/p*, the pressure over that at Mach 1. | finite and greater than 0. |

- **Result:** A number. The Mach number (no unit).
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio of 0 gives `#NUM!`.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_MACH_FROM_PRESSURE_RATIO(1.4,0.4) = 2.02839302840
  ```

- **Method:** Inverts the closed formula of the pressure ratio.

### `FANNO_MACH_FROM_TEMPERATURE_RATIO`

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

- **Call:** `=COMPRESSIBLE.FANNO_MACH_FROM_TEMPERATURE_RATIO(gamma, ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | T/T*, the temperature over that at Mach 1. | finite, greater than 0, at most (gamma + 1)/2. |

- **Result:** A number. The Mach number (no unit).
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio of 0 or above (gamma + 1) / 2 gives `#NUM!`.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_MACH_FROM_TEMPERATURE_RATIO(1.4,1) = 1.00000000000
  ```

- **Method:** Inverts the closed formula of the temperature ratio.

### `FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `=COMPRESSIBLE.FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO(gamma, ratio, regime)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P0/p0*, the stagnation pressure over that at Mach 1. | finite and at least 1. |
  | `regime` | whole number | no unit | Which of the two possible answers you want. | 0 subsonic, 1 supersonic; finite whole number. |

- **Result:** A number. The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio below 1 gives `#NUM!`.
  - The solver does not finish (cell `#VALUE!`). Change the inputs and try again.
  - `regime` is not the whole number 0 or 1 (cell `#VALUE!`). Use 0 or 1.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO(1.4,1.5,0) = 0.430261732118
  ```

- **Method:** Finds the root of the total pressure formula with a bracketing solver.

### `FANNO_PRESSURE_RATIO`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

- **Call:** `=COMPRESSIBLE.FANNO_PRESSURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and greater than 0. |

- **Result:** A number. The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_PRESSURE_RATIO(1.4,2) = 0.408248290464
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `FANNO_TEMPERATURE_RATIO`

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

- **Call:** `=COMPRESSIBLE.FANNO_TEMPERATURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |

- **Result:** A number. The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_TEMPERATURE_RATIO(1.4,2) = 0.666666666667
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `FANNO_TOTAL_PRESSURE_RATIO`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

- **Call:** `=COMPRESSIBLE.FANNO_TOTAL_PRESSURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and greater than 0. |

- **Result:** A number. The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_TOTAL_PRESSURE_RATIO(1.4,2) = 1.68750000000
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `FANNO_VELOCITY_RATIO`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

- **Call:** `=COMPRESSIBLE.FANNO_VELOCITY_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |

- **Result:** A number. The ratio u/u*, the speed over the speed at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_VELOCITY_RATIO(1.4,2) = 1.63299316186
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `ISENTROPIC_AREA_RATIO`

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_AREA_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and greater than 0. |

- **Result:** A number. The ratio A/A*, the flow area over the throat area (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_AREA_RATIO(1.4,2) = 1.68750000000
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `ISENTROPIC_DENSITY_RATIO`

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_DENSITY_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |

- **Result:** A number. The ratio rho0/rho, the stagnation density over the local density (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_DENSITY_RATIO(1.4,2) = 4.34691614826
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `ISENTROPIC_MACH_FROM_AREA_RATIO`

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_MACH_FROM_AREA_RATIO(gamma, ratio, regime)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | A/A*, the flow area over the throat area. | finite and at least 1. |
  | `regime` | whole number | no unit | Which of the two possible answers you want. | 0 subsonic, 1 supersonic; finite whole number. |

- **Result:** A number. The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio below 1 gives `#NUM!`.
  - The solver does not finish (cell `#VALUE!`). Change the inputs and try again.
  - `regime` is not the whole number 0 or 1 (cell `#VALUE!`). Use 0 or 1.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_MACH_FROM_AREA_RATIO(1.4,1.5,0) = 0.430261732118
  ```

- **Method:** Finds the root of the area ratio formula with a bracketing solver on the chosen branch.

### `ISENTROPIC_MACH_FROM_DENSITY_RATIO`

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_MACH_FROM_DENSITY_RATIO(gamma, ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | Rho0/rho, the stagnation density over the local density. | finite and at least 1. |

- **Result:** A number. The Mach number (no unit), at least 0.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio below 1 gives `#NUM!`.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_MACH_FROM_DENSITY_RATIO(1.4,2) = 1.26393811315
  ```

- **Method:** Inverts the closed formula of the density ratio.

### `ISENTROPIC_MACH_FROM_PRESSURE_RATIO`

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_MACH_FROM_PRESSURE_RATIO(gamma, ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P0/p, the stagnation pressure over the local pressure. | finite and at least 1. |

- **Result:** A number. The Mach number (no unit), at least 0.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio below 1 gives `#NUM!`.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_MACH_FROM_PRESSURE_RATIO(1.4,2) = 1.04645509747
  ```

- **Method:** Inverts the closed formula of the pressure ratio.

### `ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO`

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO(gamma, ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | T0/T, the stagnation temperature over the local temperature. | finite and at least 1. |

- **Result:** A number. The Mach number (no unit), at least 0.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio below 1 gives `#NUM!`.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO(1.4,1.5) = 1.58113883008
  ```

- **Method:** Inverts the closed formula of the temperature ratio.

### `ISENTROPIC_PRESSURE_RATIO`

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |

- **Result:** A number. The ratio p0/p, the stagnation pressure over the local pressure (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2) = 7.82444906687
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `ISENTROPIC_TEMPERATURE_RATIO`

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_TEMPERATURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |

- **Result:** A number. The ratio T0/T, the stagnation temperature over the local temperature (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_TEMPERATURE_RATIO(1.4,2) = 1.80000000000
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `ISOTHERMAL_CHOKE_PRESSURE_RATIO`

**In plain words:** Tells you how far the pressure can fall along a long pipe with friction before the flow chokes (cannot flow faster), when the gas stays at one temperature.

- **Call:** `=COMPRESSIBLE.ISOTHERMAL_CHOKE_PRESSURE_RATIO(loss)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `loss` | number | no unit | The loss number f L / D with the Darcy friction factor. Add the loss coefficient K of fittings to it. | finite and at least 0. |

- **Result:** A number. The ratio p1/p2*, the inlet pressure over the outlet pressure at the choke (no unit). It is at least 1.
- **Errors:**
  - `loss` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.ISOTHERMAL_CHOKE_PRESSURE_RATIO(4) = 2.63378955257
  ```

- **Method:** Solves N + 2 ln r = r^2 - 1 for r with a bisection.

### `ISOTHERMAL_INLET_PRESSURE`

**In plain words:** Tells you the pressure at the start of a long pipe with friction, when you know the outlet pressure and the mass flux, for gas at one temperature.

- **Call:** `=COMPRESSIBLE.ISOTHERMAL_INLET_PRESSURE(p2, mass_flux, temperature, gas_constant, friction_factor, length, diameter)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p2` | number | pascal | The pressure at the outlet of the pipe. | finite and greater than 0. |
  | `mass_flux` | number | kg m^-2 s^-1 | The mass flow per area of the pipe cross section. | finite and at least 0; the outlet speed stays below sqrt(R T). |
  | `temperature` | number | kelvin | The gas temperature, the same along the pipe. | finite and greater than 0. |
  | `gas_constant` | number | J kg^-1 K^-1 | The specific gas constant of the gas (287.05 for air). | finite and greater than 0. |
  | `friction_factor` | number | no unit | The Darcy friction factor, four times the Fanning factor. | finite and greater than 0. |
  | `length` | number | metre | The length of the pipe. | finite and greater than 0. |
  | `diameter` | number | metre | The inner diameter of the pipe. | finite and greater than 0. |

- **Result:** A number. The pressure at the inlet (pascal).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The gas would move faster than sqrt(R T) at the outlet (cell `#NUM!`). Use a smaller mass flux or a higher outlet pressure.
- **Example:**

  ```text
  =COMPRESSIBLE.ISOTHERMAL_INLET_PRESSURE(450000,116,300,287.05,0.02,100,0.05) = 499089.661397
  ```

- **Method:** Solves the same formula for the inlet pressure with a bisection.

### `ISOTHERMAL_MASS_FLUX`

**In plain words:** Tells you how much gas flows through a long pipe with friction when you know the pressure at both ends and the gas stays at one temperature. It gives one row of three numbers.

- **Call:** `=COMPRESSIBLE.ISOTHERMAL_MASS_FLUX(p1, p2, temperature, gas_constant, friction_factor, length, diameter)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p1` | number | pascal | The pressure at the inlet of the pipe. | finite and greater than 0. |
  | `p2` | number | pascal | The pressure at the outlet of the pipe. | finite, greater than 0 and at most p1. |
  | `temperature` | number | kelvin | The gas temperature, the same along the pipe. | finite and greater than 0. |
  | `gas_constant` | number | J kg^-1 K^-1 | The specific gas constant of the gas (287.05 for air). | finite and greater than 0. |
  | `friction_factor` | number | no unit | The Darcy friction factor, four times the Fanning factor. | finite and greater than 0. |
  | `length` | number | metre | The length of the pipe. | finite and greater than 0. |
  | `diameter` | number | metre | The inner diameter of the pipe. | finite and greater than 0. |

- **Result:** One row of three numbers. First the mass flux G (kg/(m^2 s)), then the outlet pressure (Pa), then 1 if the flow is choked and 0 if not. A choked flow gives the choke pressure p2* as outlet pressure.
- **Errors:**
  - An input is outside its allowed range, or `p2` is above `p1` (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.ISOTHERMAL_MASS_FLUX(500000,450000,300,287.05,0.02,100,0.05) = 117.121458382, 450000.000000, 0.00000000000
  ```

- **Method:** Closed formula G^2 = (p1^2 - p2^2) / (R T (N + 2 ln(p1 / p2))) with N = f L / D. Below the choke pressure the flux is the choked maximum.

### `ISOTHERMAL_OUTLET_PRESSURE`

**In plain words:** Tells you the pressure at the end of a long pipe with friction, when you know the inlet pressure and the mass flux, for gas at one temperature.

- **Call:** `=COMPRESSIBLE.ISOTHERMAL_OUTLET_PRESSURE(p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p1` | number | pascal | The pressure at the inlet of the pipe. | finite and greater than 0. |
  | `mass_flux` | number | kg m^-2 s^-1 | The mass flow per area of the pipe cross section. | finite, at least 0 and at most the choked maximum. |
  | `temperature` | number | kelvin | The gas temperature, the same along the pipe. | finite and greater than 0. |
  | `gas_constant` | number | J kg^-1 K^-1 | The specific gas constant of the gas (287.05 for air). | finite and greater than 0. |
  | `friction_factor` | number | no unit | The Darcy friction factor, four times the Fanning factor. | finite and greater than 0. |
  | `length` | number | metre | The length of the pipe. | finite and greater than 0. |
  | `diameter` | number | metre | The inner diameter of the pipe. | finite and greater than 0. |

- **Result:** A number. The pressure at the outlet (pascal).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The mass flux is above the choked maximum for this inlet pressure (cell `#NUM!`). Use a smaller mass flux or a higher inlet pressure.
- **Example:**

  ```text
  =COMPRESSIBLE.ISOTHERMAL_OUTLET_PRESSURE(500000,116,300,287.05,0.02,100,0.05) = 451010.515346
  ```

- **Method:** Solves the same formula for the outlet pressure with a bisection.

### `MACH_ANGLE`

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

- **Call:** `=COMPRESSIBLE.MACH_ANGLE(mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |

- **Result:** A number. The Mach angle (radian). It is pi / 2 at Mach 1.
- **Errors:**
  - `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is not finite (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.MACH_ANGLE(2) = 0.523598775598
  ```

- **Method:** The arcsine of one over the Mach number.

### `NORMAL_SHOCK_DENSITY_RATIO`

**In plain words:** Tells you how much denser the gas gets across a straight shock.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_DENSITY_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound, before the shock. | finite and at least 1. |

- **Result:** A number. The ratio rho2/rho1, the density after the shock over the density before it (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_DENSITY_RATIO(1.4,2) = 2.66666666667
  ```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `NORMAL_SHOCK_MACH`

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_MACH(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound, before the shock. | finite and at least 1. |

- **Result:** A number. The ratio the Mach number after the shock (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_MACH(1.4,2) = 0.577350269190
  ```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO(gamma, ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | Rho2/rho1, the density after the shock over that before it. | finite and at least 1; below (gamma + 1)/(gamma - 1). |

- **Result:** A number. The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio outside the range gives `#NUM!`.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO(1.4,3) = 2.23606797750
  ```

- **Method:** Inverts the closed formula of the density ratio.

### `NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH(gamma, mach2)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach2` | number | no unit | The Mach number after the shock. | finite, sqrt((gamma - 1)/(2 gamma)) < mach2 <= 1. |

- **Result:** A number. The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `gamma` or `mach2` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A `mach2` outside the interval gives `#NUM!`.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH(1.4,0.8) = 1.27306309945
  ```

- **Method:** Inverts the closed formula of the downstream Mach number.

### `NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO(gamma, ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P2/p1, the pressure after the shock over that before it. | finite and at least 1. |

- **Result:** A number. The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio below 1 gives `#NUM!`.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO(1.4,4.5) = 2.00000000000
  ```

- **Method:** Inverts the closed formula of the pressure ratio.

### `NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO(gamma, ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | T2/T1, the temperature after the shock over that before it (absolute temperatures). | finite and at least 1. |

- **Result:** A number. The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio below 1 gives `#NUM!`.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO(1.4,1.7) = 2.01533579312
  ```

- **Method:** Inverts the closed formula of the temperature ratio.

### `NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO(gamma, ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P02/p01, the stagnation pressure after the shock over that before it. | finite, 0 < ratio <= 1. |

- **Result:** A number. The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio of 0 or above 1 gives `#NUM!`.
  - The solver does not finish (cell `#VALUE!`). Change the inputs and try again.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO(1.4,0.7) = 2.04466586386
  ```

- **Method:** Finds the root of the total pressure ratio formula with a bracketing solver.

### `NORMAL_SHOCK_PITOT_RATIO`

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_PITOT_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound, before the shock. | finite and at least 1. |

- **Result:** A number. The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_PITOT_RATIO(1.4,2) = 5.64044081282
  ```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `NORMAL_SHOCK_PRESSURE_RATIO`

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_PRESSURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound, before the shock. | finite and at least 1. |

- **Result:** A number. The ratio p2/p1, the pressure after the shock over the pressure before it (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_PRESSURE_RATIO(1.4,2) = 4.50000000000
  ```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `NORMAL_SHOCK_TEMPERATURE_RATIO`

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_TEMPERATURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound, before the shock. | finite and at least 1. |

- **Result:** A number. The ratio T2/T1, the temperature after the shock over the temperature before it (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_TEMPERATURE_RATIO(1.4,2) = 1.68750000000
  ```

- **Method:** Closed formula, the pressure ratio divided by the density ratio.

### `NORMAL_SHOCK_TOTAL_PRESSURE_RATIO`

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_TOTAL_PRESSURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound, before the shock. | finite and at least 1. |

- **Result:** A number. The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_TOTAL_PRESSURE_RATIO(1.4,2) = 0.720873861485
  ```

- **Method:** Closed formula of the Mach number before the shock and gamma. A very small result becomes zero.

### `OBLIQUE_SHOCK_DEFLECTION`

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_DEFLECTION(gamma, mach, beta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |
  | `beta` | number | radians | The angle between the shock wave and the flow direction. | finite, 0 < beta <= pi/2 and mach sin(beta) >= 1. |

- **Result:** A number. The flow turning angle (radian).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The shock angle is below the Mach angle, so no shock exists (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_DEFLECTION(1.4,2,0.7) = 0.187078802971
  ```

- **Method:** Closed formula that links the shock angle, the Mach number and the turning angle.

### `OBLIQUE_SHOCK_DOWNSTREAM_MACH`

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_DOWNSTREAM_MACH(gamma, mach, beta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |
  | `beta` | number | radians | The angle between the shock wave and the flow direction. | finite, 0 < beta <= pi/2 and mach sin(beta) >= 1. |

- **Result:** A number. The Mach number after the shock (no unit).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The shock angle is below the Mach angle, so no shock exists (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_DOWNSTREAM_MACH(1.4,2,0.7) = 1.61372581626
  ```

- **Method:** Closed formula from the part of the Mach number normal to the shock and the turning angle.

### `OBLIQUE_SHOCK_MAX_DEFLECTION`

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |

- **Result:** A number. The largest turning angle (radian).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION(1.4,2) = 0.400963770040
  ```

- **Method:** Closed formula for the maximum of the turning angle.

### `OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE`

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |

- **Result:** A number. The shock angle (radian) at the largest turn.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE(1.4,2) = 1.12868662195
  ```

- **Method:** Closed formula for the shock angle at the maximum turn.

### `OBLIQUE_SHOCK_SONIC_DEFLECTION`

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_DEFLECTION(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |

- **Result:** A number. The turning angle (radian) at which the Mach number after the shock is 1.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_DEFLECTION(1.4,2) = 0.396294228747
  ```

- **Method:** Closed formula for the turning angle where the Mach number after the shock is 1.

### `OBLIQUE_SHOCK_SONIC_WAVE_ANGLE`

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_WAVE_ANGLE(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |

- **Result:** A number. The shock angle (radian) at which the Mach number after the shock is 1.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_WAVE_ANGLE(1.4,2) = 1.07312217698
  ```

- **Method:** Closed formula for the shock angle where the Mach number after the shock is 1.

### `OBLIQUE_SHOCK_WAVE_ANGLE`

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE(gamma, mach, theta, branch)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |
  | `theta` | number | radians | The angle by which the flow turns. | finite, at least 0, at most oblique_shock_max_deflection. |
  | `branch` | whole number | no unit | Which of the two possible shocks you want. | 0 weak, 1 strong; finite whole number. |

- **Result:** A number. The shock angle (radian) of the branch that you chose.
- **Errors:**
  - `gamma`, `mach` or `theta` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - `theta` is above the largest turn, so the shock is detached (cell `#NUM!`). Change the inputs, because no answer exists for them.
  - The solver does not finish (cell `#VALUE!`). Change the inputs and try again.
  - `branch` is not the whole number 0 or 1 (cell `#VALUE!`). Use 0 or 1.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE(1.4,2,0.2,0) = 0.714650878526
  ```

- **Method:** Finds the root of the turn formula with a bracketing solver on the chosen branch.

### `PRANDTL_MEYER_ANGLE`

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

- **Call:** `=COMPRESSIBLE.PRANDTL_MEYER_ANGLE(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |

- **Result:** A number. The Prandtl-Meyer angle (radian). It is 0 at Mach 1.
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.PRANDTL_MEYER_ANGLE(1.4,2) = 0.460413682083
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `PRANDTL_MEYER_MACH`

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

- **Call:** `=COMPRESSIBLE.PRANDTL_MEYER_MACH(gamma, nu)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `nu` | number | radians | The Prandtl-Meyer angle. | finite, at least 0 and below prandtl_meyer_max_angle. |

- **Result:** A number. The Mach number (no unit), at least 1.
- **Errors:**
  - `gamma` or `nu` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - `nu` is at or above the limit angle (cell `#NUM!`). Change the inputs, because no answer exists for them.
  - The solver does not finish (cell `#VALUE!`). Change the inputs and try again.
- **Example:**

  ```text
  =COMPRESSIBLE.PRANDTL_MEYER_MACH(1.4,0.5) = 2.08326364916
  ```

- **Method:** Finds the root of the Prandtl-Meyer formula with a bracketing solver.

### `PRANDTL_MEYER_MAX_ANGLE`

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

- **Call:** `=COMPRESSIBLE.PRANDTL_MEYER_MAX_ANGLE(gamma)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |

- **Result:** A number. The limit angle (radian).
- **Errors:**
  - `gamma` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is not finite (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.PRANDTL_MEYER_MAX_ANGLE(1.4) = 2.27685316369
  ```

- **Method:** Closed formula of gamma: the angle at infinite Mach number.

### `RAYLEIGH_DENSITY_RATIO`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_DENSITY_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and greater than 0. |

- **Result:** A number. The ratio rho/rho*, the density over the density at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_DENSITY_RATIO(1.4,2) = 0.687500000000
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `RAYLEIGH_MACH_FROM_PRESSURE_RATIO`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_MACH_FROM_PRESSURE_RATIO(gamma, ratio)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P/p*, the pressure over that at Mach 1. | finite, 0 < ratio <= gamma + 1. |

- **Result:** A number. The Mach number (no unit).
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio of 0 or at least gamma + 1 gives `#NUM!`.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_MACH_FROM_PRESSURE_RATIO(1.4,0.8) = 1.19522860933
  ```

- **Method:** Inverts the closed formula of the pressure ratio.

### `RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO(gamma, ratio, regime)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P0/p0*, the stagnation pressure over that at Mach 1. | finite, at least 1; subsonic: at most the ratio at Mach 0. |
  | `regime` | whole number | no unit | Which of the two possible answers you want. | 0 subsonic, 1 supersonic; finite whole number. |

- **Result:** A number. The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio outside the range of the branch gives `#NUM!`.
  - The solver does not finish (cell `#VALUE!`). Change the inputs and try again.
  - `regime` is not the whole number 0 or 1 (cell `#VALUE!`). Use 0 or 1.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO(1.4,1.1,0) = 0.534675752211
  ```

- **Method:** Finds the root of the total pressure formula with a bracketing solver.

### `RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO`

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO(gamma, ratio, regime)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | T0/T0*, the stagnation temperature over that at Mach 1. | finite, in [0, 1]; supersonic: ((gamma^2 - 1)/gamma^2, 1]. |
  | `regime` | whole number | no unit | Which of the two possible answers you want. | 0 subsonic, 1 supersonic; finite whole number. |

- **Result:** A number. The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `gamma` or `ratio` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits. A ratio outside the range of the branch gives `#NUM!`.
  - The solver does not finish (cell `#VALUE!`). Change the inputs and try again.
  - `regime` is not the whole number 0 or 1 (cell `#VALUE!`). Use 0 or 1.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO(1.4,0.8,0) = 0.583049169070
  ```

- **Method:** Finds the root of the total temperature formula with a bracketing solver.

### `RAYLEIGH_PRESSURE_RATIO`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_PRESSURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |

- **Result:** A number. The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_PRESSURE_RATIO(1.4,2) = 0.363636363636
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `RAYLEIGH_TEMPERATURE_RATIO`

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_TEMPERATURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |

- **Result:** A number. The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_TEMPERATURE_RATIO(1.4,2) = 0.528925619835
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `RAYLEIGH_TOTAL_PRESSURE_RATIO`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_TOTAL_PRESSURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |

- **Result:** A number. The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_TOTAL_PRESSURE_RATIO(1.4,2) = 1.50309597853
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `RAYLEIGH_TOTAL_TEMPERATURE_RATIO`

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_TOTAL_TEMPERATURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |

- **Result:** A number. The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_TOTAL_TEMPERATURE_RATIO(1.4,2) = 0.793388429752
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `RAYLEIGH_VELOCITY_RATIO`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_VELOCITY_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |

- **Result:** A number. The ratio u/u*, the speed over the speed at Mach 1 (no unit).
- **Errors:**
  - `gamma` or `mach` is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - The result is too large for the number type (cell `#NUM!`). Change the inputs, because no answer exists for them.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_VELOCITY_RATIO(1.4,2) = 1.45454545455
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL`

**In plain words:** Tells you the cone shape and surface flow that fit a known shock angle around a sharp cone pointed into the flow.

- **Call:** `=COMPRESSIBLE.CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL(gamma, mach, beta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | Ratio of specific heats. | finite and greater than 1. |
  | `mach` | number | no unit | Mach number. | finite and at least 1. |
  | `beta` | number | radians | Shock wave angle. | finite and greater than 0. |

- **Result:** One row of 3 numbers that spills into 3 cells: cone_angle, surface_mach, surface_pressure_ratio.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - No value exists for the inputs (cell `#NUM!`), or the solver did not finish (cell `#VALUE!`). Change the inputs.
- **Example:**

  ```text
  =COMPRESSIBLE.CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL(1.4,2.5,0.8) = 0.572160107040, 1.45592308312, 4.04481978318
  ```

- **Method:** Taylor-Maccoll equations integrated with fixed-step fourth-order Runge-Kutta.

### `CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL`

**In plain words:** Tells you the widest sharp cone whose shock can remain attached at the given speed.

- **Call:** `=COMPRESSIBLE.CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | Ratio of specific heats. | finite and greater than 1. |
  | `mach` | number | no unit | Mach number. | finite and at least 1. |

- **Result:** A number.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - No value exists for the inputs (cell `#NUM!`), or the solver did not finish (cell `#VALUE!`). Change the inputs.
- **Example:**

  ```text
  =COMPRESSIBLE.CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL(1.4,2.5) = 0.804902937671
  ```

- **Method:** Golden-section search over Taylor-Maccoll cone solutions.

### `CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL`

**In plain words:** Tells you the shock angle around a sharp cone when you know the cone half angle.

- **Call:** `=COMPRESSIBLE.CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL(gamma, mach, theta, branch)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | Ratio of specific heats. | finite and greater than 1. |
  | `mach` | number | no unit | Mach number. | finite and at least 1. |
  | `theta` | number | radians | Cone angle. | finite and at least 0. |
  | `branch` | number | no unit | Shock branch. | 0 weak, 1 strong; finite whole number. |

- **Result:** A number.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - No value exists for the inputs (cell `#NUM!`), or the solver did not finish (cell `#VALUE!`). Change the inputs.
- **Example:**

  ```text
  =COMPRESSIBLE.CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL(1.4,2.5,0.2,1) = 1.55675398549
  ```

- **Method:** Taylor-Maccoll cone solutions with branch selection and bisection.

### `SHOCK_POLAR_VELOCITY`

**In plain words:** Tells you the two parts of the speed behind a slanted shock so you can draw how the flow changes direction.

- **Call:** `=COMPRESSIBLE.SHOCK_POLAR_VELOCITY(gamma, mach, beta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | Ratio of specific heats. | finite and greater than 1. |
  | `mach` | number | no unit | Mach number. | finite and at least 1. |
  | `beta` | number | radians | Shock wave angle. | finite and greater than 0. |

- **Result:** One row of 2 numbers that spills into 2 cells: u, v.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - No value exists for the inputs (cell `#NUM!`), or the solver did not finish (cell `#VALUE!`). Change the inputs.
- **Example:**

  ```text
  =COMPRESSIBLE.SHOCK_POLAR_VELOCITY(1.4,2.5,0.8) = 0.704500199041, 0.286993721181
  ```

- **Method:** Oblique-shock relations and the density jump.

### `SHOCK_POLAR_PRESSURE`

**In plain words:** Tells you the turn and pressure rise behind a slanted shock so you can draw the possible downstream states.

- **Call:** `=COMPRESSIBLE.SHOCK_POLAR_PRESSURE(gamma, mach, beta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | Ratio of specific heats. | finite and greater than 1. |
  | `mach` | number | no unit | Mach number. | finite and at least 1. |
  | `beta` | number | radians | Shock wave angle. | finite and greater than 0. |

- **Result:** One row of 2 numbers that spills into 2 cells: deflection, pressure_ratio.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - No value exists for the inputs (cell `#NUM!`), or the solver did not finish (cell `#VALUE!`). Change the inputs.
- **Example:**

  ```text
  =COMPRESSIBLE.SHOCK_POLAR_PRESSURE(1.4,2.5,0.8) = 0.386845430764, 3.58562325839
  ```

- **Method:** Oblique-shock deflection and normal-shock pressure from the normal Mach component.

### `OBLIQUE_SHOCK_REGULAR_REFLECTION`

**In plain words:** Tells you the flow state after a slanted shock hits a flat wall and a second shock turns the flow back along the wall.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_REGULAR_REFLECTION(gamma, mach, beta, branch)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | Ratio of specific heats. | finite and greater than 1. |
  | `mach` | number | no unit | Mach number. | finite and at least 1. |
  | `beta` | number | radians | Incident wave angle. | finite and greater than 0. |
  | `branch` | number | no unit | Shock branch. | 0 weak, 1 strong; finite whole number. |

- **Result:** One row of 6 numbers that spills into 6 cells: deflection, intermediate_mach, reflected_wave_angle, wall_angle, downstream_mach, pressure_ratio.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - No value exists for the inputs (cell `#NUM!`), or the solver did not finish (cell `#VALUE!`). Change the inputs.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_REGULAR_REFLECTION(1.4,3,0.6,0) = 0.296922897667, 2.15145482446, 0.780459066172, 0.483536168505, 1.49762994714, 7.97392389134
  ```

- **Method:** Two consecutive oblique shocks with equal and opposite flow turns.

### `END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO`

**In plain words:** Tells you how much a moving shock raises the pressure again when it reflects from the closed end of a tube.

- **Call:** `=COMPRESSIBLE.END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO(gamma, mach)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | Ratio of specific heats. | finite and greater than 1. |
  | `mach` | number | no unit | Mach number. | finite and at least 1. |

- **Result:** A number.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - No value exists for the inputs (cell `#NUM!`), or the solver did not finish (cell `#VALUE!`). Change the inputs.
- **Example:**

  ```text
  =COMPRESSIBLE.END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO(1.4,2.5) = 4.26666666667
  ```

- **Method:** Closed reflected-shock pressure relation from the incident pressure ratio.

### `VIBRATIONAL_GAMMA`

**In plain words:** Tells you how molecular vibration changes the way a hot gas stores heat.

- **Call:** `=COMPRESSIBLE.VIBRATIONAL_GAMMA(gamma, theta_v, temperature)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | Ratio of specific heats. | finite and greater than 1. |
  | `theta_v` | number | kelvin | Vibrational temperature. | finite and greater than 0. |
  | `temperature` | number | kelvin | Static temperature. | finite and greater than 0. |

- **Result:** A number.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - No value exists for the inputs (cell `#NUM!`), or the solver did not finish (cell `#VALUE!`). Change the inputs.
- **Example:**

  ```text
  =COMPRESSIBLE.VIBRATIONAL_GAMMA(1.4,3055,800) = 1.35277032407
  ```

- **Method:** Specific heat of one equilibrium harmonic-oscillator vibration mode.

### `VIBRATIONAL_ISENTROPIC_MACH`

**In plain words:** Tells you the speed of a hot gas from its temperature drop while allowing the molecules to store energy in vibration.

- **Call:** `=COMPRESSIBLE.VIBRATIONAL_ISENTROPIC_MACH(gamma, theta_v, total_temperature, temperature)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | Ratio of specific heats. | finite and greater than 1. |
  | `theta_v` | number | kelvin | Vibrational temperature. | finite and greater than 0. |
  | `total_temperature` | number | kelvin | Total temperature. | finite and greater than 0. |
  | `temperature` | number | kelvin | Static temperature. | finite and greater than 0. |

- **Result:** A number.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - No value exists for the inputs (cell `#NUM!`), or the solver did not finish (cell `#VALUE!`). Change the inputs.
- **Example:**

  ```text
  =COMPRESSIBLE.VIBRATIONAL_ISENTROPIC_MACH(1.4,3055,2000,800) = 3.03323356839
  ```

- **Method:** Energy balance with temperature-dependent enthalpy and sound speed.

### `VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO`

**In plain words:** Tells you how pressure changes between a hot gas at rest and the moving gas while allowing molecular vibration.

- **Call:** `=COMPRESSIBLE.VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO(gamma, theta_v, total_temperature, temperature)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | Ratio of specific heats. | finite and greater than 1. |
  | `theta_v` | number | kelvin | Vibrational temperature. | finite and greater than 0. |
  | `total_temperature` | number | kelvin | Total temperature. | finite and greater than 0. |
  | `temperature` | number | kelvin | Static temperature. | finite and greater than 0. |

- **Result:** A number.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - No value exists for the inputs (cell `#NUM!`), or the solver did not finish (cell `#VALUE!`). Change the inputs.
- **Example:**

  ```text
  =COMPRESSIBLE.VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO(1.4,3055,2000,800) = 43.2648112587
  ```

- **Method:** Exponential of the temperature-dependent entropy difference.

### `VIBRATIONAL_NORMAL_SHOCK`

**In plain words:** Tells you the pressure, density and temperature rise across a normal shock when hot molecules can vibrate.

- **Call:** `=COMPRESSIBLE.VIBRATIONAL_NORMAL_SHOCK(gamma, theta_v, mach, temperature)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | Ratio of specific heats. | finite and greater than 1. |
  | `theta_v` | number | kelvin | Vibrational temperature. | finite and greater than 0. |
  | `mach` | number | no unit | Mach number. | finite and at least 1. |
  | `temperature` | number | kelvin | Static temperature. | finite and greater than 0. |

- **Result:** One row of 3 numbers that spills into 3 cells: pressure_ratio, density_ratio, temperature_ratio.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - No value exists for the inputs (cell `#NUM!`), or the solver did not finish (cell `#VALUE!`). Change the inputs.
- **Example:**

  ```text
  =COMPRESSIBLE.VIBRATIONAL_NORMAL_SHOCK(1.4,3055,2.5,800) = 7.13126770728, 3.63875367581, 1.95981051278
  ```

- **Method:** Bisection of the energy balance with mass and momentum conservation.

### `VOLUMETRIC_FLOW_AT_REFERENCE`

**In plain words:** Tells you the volume flow that a mass flow has at a reference pressure and temperature, for an ideal gas.

- **Call:** `=COMPRESSIBLE.VOLUMETRIC_FLOW_AT_REFERENCE(mass_flow, gas_constant, reference_pressure, reference_temperature)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `mass_flow` | number | kg/s | The mass flow of the gas. | finite and at least 0. |
  | `gas_constant` | number | J kg^-1 K^-1 | The specific gas constant of the gas (287.05 for air). | finite and greater than 0. |
  | `reference_pressure` | number | pascal | The pressure of the reference state. | finite and greater than 0. |
  | `reference_temperature` | number | kelvin | The temperature of the reference state. | finite and greater than 0. |

- **Result:** A number. The volume flow (m^3/s) at the reference state.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.VOLUMETRIC_FLOW_AT_REFERENCE(2,287.05,101325,273.15) = 1.54764781643
  ```

- **Method:** Q = m R T / p of an ideal gas.

<<<<<<< HEAD
<!-- uncertain:start -->
## Uncertainty

A cell holds one number, so the name of a plain function cannot also take a standard deviation. Beside each function that has an uncertain form, the guide lists a function with the same name and the suffix `_U`. The arguments are the inputs in the same order, then one standard deviation for each input in the same order. A discrete input (`regime` or `branch`) has no standard deviation and stays last. An empty standard deviation cell counts as 0. The result is one row: value, std_dev and a note. Existing formulas do not change.

Plain and uncertain call side by side:

```text
=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2)
=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO_U(1.4,2,0.002,0.02)
```

The functions without an uncertain form in this add-in (the conical shock, shock polar, reflection and vibrating gas functions of the X28 group) are in the list at the end of the section "Accuracy".

| Function | Meaning |
| --- | --- |
| [`EXPANSION_FAN_MACH_U`](#expansion_fan_mach_u) | EXPANSION_FAN_MACH with the standard deviation of each input. |
| [`FANNO_DENSITY_RATIO_U`](#fanno_density_ratio_u) | FANNO_DENSITY_RATIO with the standard deviation of each input. |
| [`FANNO_FRICTION_PARAMETER_U`](#fanno_friction_parameter_u) | FANNO_FRICTION_PARAMETER with the standard deviation of each input. |
| [`FANNO_MACH_FROM_FRICTION_PARAMETER_U`](#fanno_mach_from_friction_parameter_u) | FANNO_MACH_FROM_FRICTION_PARAMETER with the standard deviation of each input. |
| [`FANNO_MACH_FROM_PRESSURE_RATIO_U`](#fanno_mach_from_pressure_ratio_u) | FANNO_MACH_FROM_PRESSURE_RATIO with the standard deviation of each input. |
| [`FANNO_MACH_FROM_TEMPERATURE_RATIO_U`](#fanno_mach_from_temperature_ratio_u) | FANNO_MACH_FROM_TEMPERATURE_RATIO with the standard deviation of each input. |
| [`FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO_U`](#fanno_mach_from_total_pressure_ratio_u) | FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO with the standard deviation of each input. |
| [`FANNO_PRESSURE_RATIO_U`](#fanno_pressure_ratio_u) | FANNO_PRESSURE_RATIO with the standard deviation of each input. |
| [`FANNO_TEMPERATURE_RATIO_U`](#fanno_temperature_ratio_u) | FANNO_TEMPERATURE_RATIO with the standard deviation of each input. |
| [`FANNO_TOTAL_PRESSURE_RATIO_U`](#fanno_total_pressure_ratio_u) | FANNO_TOTAL_PRESSURE_RATIO with the standard deviation of each input. |
| [`FANNO_VELOCITY_RATIO_U`](#fanno_velocity_ratio_u) | FANNO_VELOCITY_RATIO with the standard deviation of each input. |
| [`ISENTROPIC_AREA_RATIO_U`](#isentropic_area_ratio_u) | ISENTROPIC_AREA_RATIO with the standard deviation of each input. |
| [`ISENTROPIC_DENSITY_RATIO_U`](#isentropic_density_ratio_u) | ISENTROPIC_DENSITY_RATIO with the standard deviation of each input. |
| [`ISENTROPIC_MACH_FROM_AREA_RATIO_U`](#isentropic_mach_from_area_ratio_u) | ISENTROPIC_MACH_FROM_AREA_RATIO with the standard deviation of each input. |
| [`ISENTROPIC_MACH_FROM_DENSITY_RATIO_U`](#isentropic_mach_from_density_ratio_u) | ISENTROPIC_MACH_FROM_DENSITY_RATIO with the standard deviation of each input. |
| [`ISENTROPIC_MACH_FROM_PRESSURE_RATIO_U`](#isentropic_mach_from_pressure_ratio_u) | ISENTROPIC_MACH_FROM_PRESSURE_RATIO with the standard deviation of each input. |
| [`ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO_U`](#isentropic_mach_from_temperature_ratio_u) | ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO with the standard deviation of each input. |
| [`ISENTROPIC_PRESSURE_RATIO_U`](#isentropic_pressure_ratio_u) | ISENTROPIC_PRESSURE_RATIO with the standard deviation of each input. |
| [`ISENTROPIC_TEMPERATURE_RATIO_U`](#isentropic_temperature_ratio_u) | ISENTROPIC_TEMPERATURE_RATIO with the standard deviation of each input. |
| [`MACH_ANGLE_U`](#mach_angle_u) | MACH_ANGLE with the standard deviation of each input. |
| [`NORMAL_SHOCK_DENSITY_RATIO_U`](#normal_shock_density_ratio_u) | NORMAL_SHOCK_DENSITY_RATIO with the standard deviation of each input. |
| [`NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO_U`](#normal_shock_mach_from_density_ratio_u) | NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO with the standard deviation of each input. |
| [`NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH_U`](#normal_shock_mach_from_downstream_mach_u) | NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH with the standard deviation of each input. |
| [`NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO_U`](#normal_shock_mach_from_pressure_ratio_u) | NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO with the standard deviation of each input. |
| [`NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO_U`](#normal_shock_mach_from_temperature_ratio_u) | NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO with the standard deviation of each input. |
| [`NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO_U`](#normal_shock_mach_from_total_pressure_ratio_u) | NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO with the standard deviation of each input. |
| [`NORMAL_SHOCK_MACH_U`](#normal_shock_mach_u) | NORMAL_SHOCK_MACH with the standard deviation of each input. |
| [`NORMAL_SHOCK_PITOT_RATIO_U`](#normal_shock_pitot_ratio_u) | NORMAL_SHOCK_PITOT_RATIO with the standard deviation of each input. |
| [`NORMAL_SHOCK_PRESSURE_RATIO_U`](#normal_shock_pressure_ratio_u) | NORMAL_SHOCK_PRESSURE_RATIO with the standard deviation of each input. |
| [`NORMAL_SHOCK_TEMPERATURE_RATIO_U`](#normal_shock_temperature_ratio_u) | NORMAL_SHOCK_TEMPERATURE_RATIO with the standard deviation of each input. |
| [`NORMAL_SHOCK_TOTAL_PRESSURE_RATIO_U`](#normal_shock_total_pressure_ratio_u) | NORMAL_SHOCK_TOTAL_PRESSURE_RATIO with the standard deviation of each input. |
| [`OBLIQUE_SHOCK_DEFLECTION_U`](#oblique_shock_deflection_u) | OBLIQUE_SHOCK_DEFLECTION with the standard deviation of each input. |
| [`OBLIQUE_SHOCK_DOWNSTREAM_MACH_U`](#oblique_shock_downstream_mach_u) | OBLIQUE_SHOCK_DOWNSTREAM_MACH with the standard deviation of each input. |
| [`OBLIQUE_SHOCK_MAX_DEFLECTION_U`](#oblique_shock_max_deflection_u) | OBLIQUE_SHOCK_MAX_DEFLECTION with the standard deviation of each input. |
| [`OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE_U`](#oblique_shock_max_deflection_wave_angle_u) | OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE with the standard deviation of each input. |
| [`OBLIQUE_SHOCK_SONIC_DEFLECTION_U`](#oblique_shock_sonic_deflection_u) | OBLIQUE_SHOCK_SONIC_DEFLECTION with the standard deviation of each input. |
| [`OBLIQUE_SHOCK_SONIC_WAVE_ANGLE_U`](#oblique_shock_sonic_wave_angle_u) | OBLIQUE_SHOCK_SONIC_WAVE_ANGLE with the standard deviation of each input. |
| [`OBLIQUE_SHOCK_WAVE_ANGLE_U`](#oblique_shock_wave_angle_u) | OBLIQUE_SHOCK_WAVE_ANGLE with the standard deviation of each input. |
| [`PRANDTL_MEYER_ANGLE_U`](#prandtl_meyer_angle_u) | PRANDTL_MEYER_ANGLE with the standard deviation of each input. |
| [`PRANDTL_MEYER_MACH_U`](#prandtl_meyer_mach_u) | PRANDTL_MEYER_MACH with the standard deviation of each input. |
| [`PRANDTL_MEYER_MAX_ANGLE_U`](#prandtl_meyer_max_angle_u) | PRANDTL_MEYER_MAX_ANGLE with the standard deviation of each input. |
| [`RAYLEIGH_DENSITY_RATIO_U`](#rayleigh_density_ratio_u) | RAYLEIGH_DENSITY_RATIO with the standard deviation of each input. |
| [`RAYLEIGH_MACH_FROM_PRESSURE_RATIO_U`](#rayleigh_mach_from_pressure_ratio_u) | RAYLEIGH_MACH_FROM_PRESSURE_RATIO with the standard deviation of each input. |
| [`RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO_U`](#rayleigh_mach_from_total_pressure_ratio_u) | RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO with the standard deviation of each input. |
| [`RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO_U`](#rayleigh_mach_from_total_temperature_ratio_u) | RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO with the standard deviation of each input. |
| [`RAYLEIGH_PRESSURE_RATIO_U`](#rayleigh_pressure_ratio_u) | RAYLEIGH_PRESSURE_RATIO with the standard deviation of each input. |
| [`RAYLEIGH_TEMPERATURE_RATIO_U`](#rayleigh_temperature_ratio_u) | RAYLEIGH_TEMPERATURE_RATIO with the standard deviation of each input. |
| [`RAYLEIGH_TOTAL_PRESSURE_RATIO_U`](#rayleigh_total_pressure_ratio_u) | RAYLEIGH_TOTAL_PRESSURE_RATIO with the standard deviation of each input. |
| [`RAYLEIGH_TOTAL_TEMPERATURE_RATIO_U`](#rayleigh_total_temperature_ratio_u) | RAYLEIGH_TOTAL_TEMPERATURE_RATIO with the standard deviation of each input. |
| [`RAYLEIGH_VELOCITY_RATIO_U`](#rayleigh_velocity_ratio_u) | RAYLEIGH_VELOCITY_RATIO with the standard deviation of each input. |

### `EXPANSION_FAN_MACH_U`

**In plain words:** Gives the same result as [expansion_fan_mach](#expansion_fan_mach) (the Mach number after an expansion turn) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, turn are measured numbers.

- **Call:** `=COMPRESSIBLE.EXPANSION_FAN_MACH_U(gamma, mach, turn, gamma_std_dev, mach_std_dev, turn_std_dev)`
=======
### `NOZZLE_MASS_FLOW_PARAMETER`

**In plain words:** Tells you the mass flow of a perfect gas through a nozzle section as a number without unit, for one Mach number.

- **Call:** `=COMPRESSIBLE.NOZZLE_MASS_FLOW_PARAMETER(mach, k)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The Mach number before the corner. | finite and at least 1. |
  | `turn` | number | radians | The angle of the corner. | finite, at least 0; prandtl_meyer_angle + turn below its limit. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |
  | `turn_std_dev` | number | same as `turn` | The standard deviation of `turn`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `EXPANSION_FAN_MACH`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.EXPANSION_FAN_MACH_U(1.4,2,0.2,0.001,0.002,0.0002) = 2.44550485239, 0.00243896705729
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `EXPANSION_FAN_MACH`.

### `FANNO_DENSITY_RATIO_U`

**In plain words:** Gives the same density ratio as [fanno_density_ratio](#fanno_density_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

- **Call:** `=COMPRESSIBLE.FANNO_DENSITY_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `mach` | number | no unit | The Mach number of the flow. | finite and at least 0. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |

- **Result:** The parameter mdot sqrt(R T0) / (A p0) (no unit).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_MASS_FLOW_PARAMETER(1,1.4) = 0.684731456377
  ```

- **Method:** Isentropic relations of a perfect gas.

### `NOZZLE_CHOKED_FLOW_PARAMETER`

**In plain words:** Tells you the mass flow parameter at Mach 1, the largest one.

- **Call:** `=COMPRESSIBLE.NOZZLE_CHOKED_FLOW_PARAMETER(k)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and greater than 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `FANNO_DENSITY_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_DENSITY_RATIO_U(1.4,2,0.001,0.002) = 0.612372435696, 0.000401188194732
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `FANNO_DENSITY_RATIO`.

### `FANNO_FRICTION_PARAMETER_U`

**In plain words:** Gives the same friction parameter as [fanno_friction_parameter](#fanno_friction_parameter) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

- **Call:** `=COMPRESSIBLE.FANNO_FRICTION_PARAMETER_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |

- **Result:** The parameter at Mach 1 (no unit).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_CHOKED_FLOW_PARAMETER(1.4) = 0.684731456377
  ```

- **Method:** The mass flow parameter at Mach 1.

### `NOZZLE_MASS_FLOW`

**In plain words:** Tells you the mass flow of a perfect gas through a section of a nozzle where the Mach number is known.

- **Call:** `=COMPRESSIBLE.NOZZLE_MASS_FLOW(area, mach, p0, t0, k, r)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and greater than 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `FANNO_FRICTION_PARAMETER`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_FRICTION_PARAMETER_U(1.4,2,0.001,0.002) = 0.304996502581, 0.000753982136903
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `FANNO_FRICTION_PARAMETER`.

### `FANNO_MACH_FROM_FRICTION_PARAMETER_U`

**In plain words:** Gives the same Mach number as [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the friction parameter is a measured number.

- **Call:** `=COMPRESSIBLE.FANNO_MACH_FROM_FRICTION_PARAMETER_U(gamma, value, gamma_std_dev, value_std_dev, regime)`
=======
  | `area` | number | m^2 | The flow area. | finite and greater than 0. |
  | `mach` | number | no unit | The Mach number of the flow. | finite and at least 0. |
  | `p0` | number | pascal | The total (stagnation) pressure. | finite and greater than 0. |
  | `t0` | number | kelvin | The total (stagnation) temperature. | finite and greater than 0. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `r` | number | J kg^-1 K^-1 | The specific gas constant of the gas (287.05 for air). | finite and greater than 0. |

- **Result:** The mass flow in kg/s.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_MASS_FLOW(0.001,1,1000000,300,1.4,287.05) = 2.33335531551
  ```

- **Method:** Mass flow = flow parameter times A p0 / sqrt(R T0).

### `NOZZLE_CHOKED_MASS_FLOW`

**In plain words:** Tells you the mass flow of a choked nozzle (Mach 1 in the throat).

- **Call:** `=COMPRESSIBLE.NOZZLE_CHOKED_MASS_FLOW(throat_area, p0, t0, k, r)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `value` | number | no unit | The friction parameter. | finite and at least 0; on the supersonic branch below (gamma + 1)/(2 gamma) ln((gamma + 1)/(gamma - 1)) - 1/gamma. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `value_std_dev` | number | same as `value` | The standard deviation of `value`. An empty cell counts as 0. | finite and at least 0. |
  | `regime` | whole number | no unit | Which of the two possible answers you want. | 0 subsonic, 1 supersonic; finite whole number. |

- **Result:** One row of three cells: the value (the same number as `FANNO_MACH_FROM_FRICTION_PARAMETER`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_MACH_FROM_FRICTION_PARAMETER_U(1.4,0.3,0.001,0.0003,0) = 0.659170298928, 0.000161005072462
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `FANNO_MACH_FROM_FRICTION_PARAMETER`.

### `FANNO_MACH_FROM_PRESSURE_RATIO_U`

**In plain words:** Gives the same Mach number as [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the pressure ratio is a measured number.

- **Call:** `=COMPRESSIBLE.FANNO_MACH_FROM_PRESSURE_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev)`
=======
  | `throat_area` | number | m^2 | The area of the nozzle throat. | finite and greater than 0. |
  | `p0` | number | pascal | The total (stagnation) pressure. | finite and greater than 0. |
  | `t0` | number | kelvin | The total (stagnation) temperature. | finite and greater than 0. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `r` | number | J kg^-1 K^-1 | The specific gas constant of the gas (287.05 for air). | finite and greater than 0. |

- **Result:** The mass flow in kg/s.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_CHOKED_MASS_FLOW(0.001,1000000,300,1.4,287.05) = 2.33335531551
  ```

- **Method:** The mass flow at Mach 1.

### `NOZZLE_THROAT_AREA_FOR_MASS_FLOW`

**In plain words:** Tells you the throat area that gives a wanted mass flow in a choked nozzle.

- **Call:** `=COMPRESSIBLE.NOZZLE_THROAT_AREA_FOR_MASS_FLOW(mdot, p0, t0, k, r)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P/p*, the pressure over that at Mach 1. | finite and greater than 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `FANNO_MACH_FROM_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_MACH_FROM_PRESSURE_RATIO_U(1.4,0.4,0.001,0.0004) = 2.02839302840, 0.00148341466781
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `FANNO_MACH_FROM_PRESSURE_RATIO`.

### `FANNO_MACH_FROM_TEMPERATURE_RATIO_U`

**In plain words:** Gives the same Mach number as [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the temperature ratio is a measured number.

- **Call:** `=COMPRESSIBLE.FANNO_MACH_FROM_TEMPERATURE_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev)`
=======
  | `mdot` | number | kg s^-1 | The mass flow. | finite and greater than 0. |
  | `p0` | number | pascal | The total (stagnation) pressure. | finite and greater than 0. |
  | `t0` | number | kelvin | The total (stagnation) temperature. | finite and greater than 0. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `r` | number | J kg^-1 K^-1 | The specific gas constant of the gas (287.05 for air). | finite and greater than 0. |

- **Result:** The throat area in m^2.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_THROAT_AREA_FOR_MASS_FLOW(2.333355315510635,1000000,300,1.4,287.05) = 0.00100000000000
  ```

- **Method:** The inverse of the choked mass flow.

### `NOZZLE_CRITICAL_PRESSURE_RATIO`

**In plain words:** Tells you the ratio of the back pressure to the total pressure at which the throat chokes.

- **Call:** `=COMPRESSIBLE.NOZZLE_CRITICAL_PRESSURE_RATIO(k)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | T/T*, the temperature over that at Mach 1. | finite, greater than 0, at most (gamma + 1)/2. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `FANNO_MACH_FROM_TEMPERATURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_MACH_FROM_TEMPERATURE_RATIO_U(1.4,1,0.001,0.001) = 1.00000000000, 0.00300000000000
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `FANNO_MACH_FROM_TEMPERATURE_RATIO`.

### `FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO_U`

**In plain words:** Gives the same Mach number as [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the total pressure ratio is a measured number.

- **Call:** `=COMPRESSIBLE.FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev, regime)`
=======
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |

- **Result:** The ratio p*/p0 (no unit).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_CRITICAL_PRESSURE_RATIO(1.4) = 0.528281787717
  ```

- **Method:** (2 / (k + 1))^(k / (k - 1)).

### `NOZZLE_DISCHARGE_MASS_FLOW`

**In plain words:** Tells you the mass flow out of a vessel through an opening, for a given back pressure. It gives one row of two numbers.

- **Call:** `=COMPRESSIBLE.NOZZLE_DISCHARGE_MASS_FLOW(area, p0, t0, back_pressure, k, r, discharge_coefficient)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P0/p0*, the stagnation pressure over that at Mach 1. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |
  | `regime` | whole number | no unit | Which of the two possible answers you want. | 0 subsonic, 1 supersonic; finite whole number. |

- **Result:** One row of three cells: the value (the same number as `FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO_U(1.4,1.5,0.001,0.002,0) = 0.430261732118, 0.000731082675121
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO`.

### `FANNO_PRESSURE_RATIO_U`

**In plain words:** Gives the same pressure ratio as [fanno_pressure_ratio](#fanno_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

- **Call:** `=COMPRESSIBLE.FANNO_PRESSURE_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `area` | number | m^2 | The flow area. | finite and greater than 0. |
  | `p0` | number | pascal | The total (stagnation) pressure. | finite and greater than 0. |
  | `t0` | number | kelvin | The total (stagnation) temperature. | finite and greater than 0. |
  | `back_pressure` | number | pascal | The pressure outside the nozzle. | finite, greater than 0 and at most p0. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `r` | number | J kg^-1 K^-1 | The specific gas constant of the gas (287.05 for air). | finite and greater than 0. |
  | `discharge_coefficient` | number | no unit | The discharge coefficient of the nozzle. | finite and greater than 0. |

- **Result:** One row of two numbers. First the mass flow (kg/s), then 1 if the flow is choked and 0 if not.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_DISCHARGE_MASS_FLOW(0.001,1000000,300,200000,1.4,287.05,0.9) = 2.10001978396, 1.00000000000
  ```

- **Method:** Isentropic flow, choked below the critical pressure ratio, times the discharge coefficient.

### `NOZZLE_PRESSURE_RATIOS`

**In plain words:** Tells you the three back pressure ratios that limit the regimes of a converging-diverging nozzle. It gives one row of three numbers.

- **Call:** `=COMPRESSIBLE.NOZZLE_PRESSURE_RATIOS(area_ratio, k)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and greater than 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `FANNO_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_PRESSURE_RATIO_U(1.4,2,0.001,0.002) = 0.408248290464, 0.000606490316588
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `FANNO_PRESSURE_RATIO`.

### `FANNO_TEMPERATURE_RATIO_U`

**In plain words:** Gives the same temperature ratio as [fanno_temperature_ratio](#fanno_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

- **Call:** `=COMPRESSIBLE.FANNO_TEMPERATURE_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `area_ratio` | number | no unit | The exit area divided by the throat area. | finite and at least 1. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |

- **Result:** One row of three numbers: r1 (subsonic flow with a choked throat), r2 (a normal shock at the exit) and r3 (the design ratio), each as p/p0.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_PRESSURE_RATIOS(2,1.4) = 0.937162502432, 0.513400727996, 0.0939326457328
  ```

- **Method:** Isentropic and normal shock relations.

### `NOZZLE_REGIME`

**In plain words:** Tells you in which regime a converging-diverging nozzle works for a back pressure.

- **Call:** `=COMPRESSIBLE.NOZZLE_REGIME(area_ratio, back_pressure_ratio, k)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `FANNO_TEMPERATURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_TEMPERATURE_RATIO_U(1.4,2,0.001,0.002) = 0.666666666667, 0.000751997796454
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `FANNO_TEMPERATURE_RATIO`.

### `FANNO_TOTAL_PRESSURE_RATIO_U`

**In plain words:** Gives the same total pressure ratio as [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

- **Call:** `=COMPRESSIBLE.FANNO_TOTAL_PRESSURE_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `area_ratio` | number | no unit | The exit area divided by the throat area. | finite and at least 1. |
  | `back_pressure_ratio` | number | no unit | The back pressure divided by the total pressure. | finite, greater than 0 and at most 1. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |

- **Result:** A code: 0 subsonic, 1 shock inside the nozzle, 2 overexpanded, 3 design, 4 underexpanded.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_REGIME(2,0.7,1.4) = 1.00000000000
  ```

- **Method:** Comparison of the back pressure ratio with the three limits.

### `NOZZLE_SHOCK_LOCATION`

**In plain words:** Tells you where the normal shock stands in the diverging part of a nozzle. It gives one row of four numbers.

- **Call:** `=COMPRESSIBLE.NOZZLE_SHOCK_LOCATION(area_ratio, back_pressure_ratio, k)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and greater than 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `FANNO_TOTAL_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_TOTAL_PRESSURE_RATIO_U(1.4,2,0.001,0.002) = 1.68750000000, 0.00291357501178
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `FANNO_TOTAL_PRESSURE_RATIO`.

### `FANNO_VELOCITY_RATIO_U`

**In plain words:** Gives the same velocity ratio as [fanno_velocity_ratio](#fanno_velocity_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

- **Call:** `=COMPRESSIBLE.FANNO_VELOCITY_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `area_ratio` | number | no unit | The exit area divided by the throat area. | finite and at least 1. |
  | `back_pressure_ratio` | number | no unit | The back pressure divided by the total pressure. | finite, greater than 0 and at most 1. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |

- **Result:** One row of four numbers: the Mach number before the shock, the area ratio at the shock, the exit Mach number and the total pressure ratio over the shock.
- **Errors:**
  - The regime has no shock inside the nozzle (cell `#NUM!`), or an input is outside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_SHOCK_LOCATION(2,0.7,1.4) = 1.86271252677, 1.51009469752, 0.406688087094, 0.784450358998
  ```

- **Method:** Root of the area-ratio relation with the normal shock relations.

### `NOZZLE_THRUST_COEFFICIENT`

**In plain words:** Tells you the thrust coefficient of a nozzle for an ambient pressure.

- **Call:** `=COMPRESSIBLE.NOZZLE_THRUST_COEFFICIENT(area_ratio, ambient_pressure_ratio, k)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `FANNO_VELOCITY_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.FANNO_VELOCITY_RATIO_U(1.4,2,0.001,0.002) = 1.63299316186, 0.00106983518595
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `FANNO_VELOCITY_RATIO`.

### `ISENTROPIC_AREA_RATIO_U`

**In plain words:** Gives the same area ratio as [isentropic_area_ratio](#isentropic_area_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_AREA_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `area_ratio` | number | no unit | The exit area divided by the throat area. | finite and at least 1. |
  | `ambient_pressure_ratio` | number | no unit | The ambient pressure divided by the total pressure. | finite and at least 0. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |

- **Result:** The thrust coefficient (no unit).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_THRUST_COEFFICIENT(2,0.01,1.4) = 1.43760009695
  ```

- **Method:** Momentum and pressure thrust over p0 times the throat area.

### `NOZZLE_THRUST`

**In plain words:** Tells you the thrust from the throat area, the chamber pressure and the thrust coefficient.

- **Call:** `=COMPRESSIBLE.NOZZLE_THRUST(throat_area, p0, coefficient)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and greater than 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `ISENTROPIC_AREA_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_AREA_RATIO_U(1.4,2,0.001,0.002) = 1.68750000000, 0.00291357501178
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `ISENTROPIC_AREA_RATIO`.

### `ISENTROPIC_DENSITY_RATIO_U`

**In plain words:** Gives the same density ratio as [isentropic_density_ratio](#isentropic_density_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_DENSITY_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `throat_area` | number | m^2 | The area of the nozzle throat. | finite and greater than 0. |
  | `p0` | number | pascal | The total (stagnation) pressure. | finite and greater than 0. |
  | `coefficient` | number | no unit | The thrust coefficient. | finite. |

- **Result:** The thrust in N.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_THRUST(0.001,1000000,1.5) = 1500.00000000
  ```

- **Method:** Thrust = coefficient times p0 times throat area.

### `NOZZLE_CHARACTERISTIC_VELOCITY`

**In plain words:** Tells you the characteristic velocity c* of a perfect gas in a choked nozzle.

- **Call:** `=COMPRESSIBLE.NOZZLE_CHARACTERISTIC_VELOCITY(t0, k, r)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `ISENTROPIC_DENSITY_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_DENSITY_RATIO_U(1.4,2,0.001,0.002) = 4.34691614826, 0.0104152768449
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `ISENTROPIC_DENSITY_RATIO`.

### `ISENTROPIC_MACH_FROM_AREA_RATIO_U`

**In plain words:** Gives the same result as [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) (isentropic mach from area ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_MACH_FROM_AREA_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev, regime)`
=======
  | `t0` | number | kelvin | The total (stagnation) temperature. | finite and greater than 0. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `r` | number | J kg^-1 K^-1 | The specific gas constant of the gas (287.05 for air). | finite and greater than 0. |

- **Result:** The velocity c* in m/s.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_CHARACTERISTIC_VELOCITY(3000,1.2,400) = 1689.11713807
  ```

- **Method:** c* = sqrt(R T0) / choked flow parameter.

### `NOZZLE_SPECIFIC_IMPULSE`

**In plain words:** Tells you the specific impulse from the thrust coefficient and the characteristic velocity.

- **Call:** `=COMPRESSIBLE.NOZZLE_SPECIFIC_IMPULSE(thrust_coefficient, characteristic_velocity)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | A/A*, the flow area over the throat area. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |
  | `regime` | whole number | no unit | Which of the two possible answers you want. | 0 subsonic, 1 supersonic; finite whole number. |

- **Result:** One row of three cells: the value (the same number as `ISENTROPIC_MACH_FROM_AREA_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_MACH_FROM_AREA_RATIO_U(1.4,1.5,0.001,0.002,0) = 0.430261732118, 0.000731082675121
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `ISENTROPIC_MACH_FROM_AREA_RATIO`.

### `ISENTROPIC_MACH_FROM_DENSITY_RATIO_U`

**In plain words:** Gives the same result as [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio) (isentropic mach from density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_MACH_FROM_DENSITY_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev)`
=======
  | `thrust_coefficient` | number | no unit | The thrust coefficient. | finite. |
  | `characteristic_velocity` | number | m s^-1 | The characteristic velocity c*. | finite and greater than 0. |

- **Result:** The specific impulse in s.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.NOZZLE_SPECIFIC_IMPULSE(1.5,1800) = 275.323377504
  ```

- **Method:** Isp = coefficient times c* / g0, with g0 = 9.80665 m/s^2.

### `ISOTHERMAL_WORK_COMPRESSION`

**In plain words:** Tells you the work to compress one mole of gas at constant temperature.

- **Call:** `=COMPRESSIBLE.ISOTHERMAL_WORK_COMPRESSION(p1, p2, t, z)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | Rho0/rho, the stagnation density over the local density. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `ISENTROPIC_MACH_FROM_DENSITY_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_MACH_FROM_DENSITY_RATIO_U(1.4,2,0.001,0.002) = 1.26393811315, 0.00106881504335
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `ISENTROPIC_MACH_FROM_DENSITY_RATIO`.

### `ISENTROPIC_MACH_FROM_PRESSURE_RATIO_U`

**In plain words:** Gives the same Mach number as [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) (isentropic mach from pressure ratio) and also the standard deviation from the standard deviations of gamma and of the pressure ratio p0/p. The slope is exact and is not finite at ratio = 1, where the call gives an error.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_MACH_FROM_PRESSURE_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev)`
=======
  | `p1` | number | pascal | The pressure at the inlet. | finite and greater than 0. |
  | `p2` | number | pascal | The pressure at the outlet. | finite and greater than 0. |
  | `t` | number | kelvin | The gas temperature. | finite and greater than 0. |
  | `z` | number | no unit | The compressibility factor of the gas. | finite and greater than 0. |

- **Result:** The work in J/mol.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.ISOTHERMAL_WORK_COMPRESSION(100000,1000000,300,1) = 5743.42730424
  ```

- **Method:** W = z R T ln(p2/p1).

### `ISENTROPIC_WORK_COMPRESSION`

**In plain words:** Tells you the work to compress one mole of gas in a compressor with an isentropic efficiency.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_WORK_COMPRESSION(t1, k, p1, p2, z, eta)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P0/p, the stagnation pressure over the local pressure. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `ISENTROPIC_MACH_FROM_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_MACH_FROM_PRESSURE_RATIO_U(1.4,2,0.001,0.002) = 1.04645509747, 0.000877334364424
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `ISENTROPIC_MACH_FROM_PRESSURE_RATIO`.

### `ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO_U`

**In plain words:** Gives the same Mach number as [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the stagnation temperature ratio is a measured number.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev)`
=======
  | `t1` | number | kelvin | The gas temperature at the inlet. | finite and greater than 0. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `p1` | number | pascal | The pressure at the inlet. | finite and greater than 0. |
  | `p2` | number | pascal | The pressure at the outlet. | finite and greater than 0. |
  | `z` | number | no unit | The compressibility factor of the gas. | finite and greater than 0. |
  | `eta` | number | no unit | The isentropic efficiency of the compressor. | finite, greater than 0 and at most 1. |

- **Result:** The work in J/mol.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_WORK_COMPRESSION(300,1.4,100000,1000000,1,0.78) = 10416.8769864
  ```

- **Method:** Isentropic work of a perfect gas divided by the efficiency.

### `ISENTROPIC_T_RISE_COMPRESSION`

**In plain words:** Tells you how much the gas temperature rises in a compressor.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_T_RISE_COMPRESSION(t1, p1, p2, k, eta)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | T0/T, the stagnation temperature over the local temperature. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO_U(1.4,1.5,0.001,0.002) = 1.58113883008, 0.00372910847254
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO`.

### `ISENTROPIC_PRESSURE_RATIO_U`

**In plain words:** Gives the same pressure ratio as [isentropic_pressure_ratio](#isentropic_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `t1` | number | kelvin | The gas temperature at the inlet. | finite and greater than 0. |
  | `p1` | number | pascal | The pressure at the inlet. | finite and greater than 0. |
  | `p2` | number | pascal | The pressure at the outlet. | finite and greater than 0. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `eta` | number | no unit | The isentropic efficiency of the compressor. | finite, greater than 0 and at most 1. |

- **Result:** The temperature rise in K.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_T_RISE_COMPRESSION(286.8,54050,432400,1.4,0.78) = 585.162940797
  ```

- **Method:** The isentropic rise divided by the efficiency.

### `POLYTROPIC_EXPONENT`

**In plain words:** Tells you the polytropic exponent for a polytropic efficiency.

- **Call:** `=COMPRESSIBLE.POLYTROPIC_EXPONENT(k, eta_p)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `ISENTROPIC_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO_U(1.4,2,0.001,0.002) = 7.82444906687, 0.0244009091084
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `ISENTROPIC_PRESSURE_RATIO`.

### `ISENTROPIC_TEMPERATURE_RATIO_U`

**In plain words:** Gives the same temperature ratio as [isentropic_temperature_ratio](#isentropic_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_TEMPERATURE_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `eta_p` | number | no unit | The polytropic efficiency. | finite, greater than 0 and at most 1. |

- **Result:** The exponent n (no unit).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.POLYTROPIC_EXPONENT(1.4,0.78) = 1.57803468208
  ```

- **Method:** n = k eta_p / (k eta_p - k + 1).

### `POLYTROPIC_EFFICIENCY_FROM_EXPONENT`

**In plain words:** Tells you the polytropic efficiency for a polytropic exponent.

- **Call:** `=COMPRESSIBLE.POLYTROPIC_EFFICIENCY_FROM_EXPONENT(k, n)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `ISENTROPIC_TEMPERATURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_TEMPERATURE_RATIO_U(1.4,2,0.001,0.002) = 1.80000000000, 0.00256124969497
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `ISENTROPIC_TEMPERATURE_RATIO`.

### `MACH_ANGLE_U`

**In plain words:** Gives the same result as [mach_angle](#mach_angle) (the Mach angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when mach are measured numbers.

- **Call:** `=COMPRESSIBLE.MACH_ANGLE_U(mach, mach_std_dev)`
=======
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `n` | number | no unit | The polytropic exponent. | finite and greater than 1. |

- **Result:** The efficiency (no unit).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.POLYTROPIC_EFFICIENCY_FROM_EXPONENT(1.4,1.5780346820809246) = 0.780000000000
  ```

- **Method:** The algebraic inverse of POLYTROPIC_EXPONENT.

### `ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC`

**In plain words:** Tells you the isentropic efficiency of a compressor from its polytropic efficiency and its pressure ratio.

- **Call:** `=COMPRESSIBLE.ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC(pressure_ratio, k, eta_p)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `MACH_ANGLE`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.MACH_ANGLE_U(2,0.002) = 0.523598775598, 0.000577350269190
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `MACH_ANGLE`.

### `NORMAL_SHOCK_DENSITY_RATIO_U`

**In plain words:** Gives the same result as [normal_shock_density_ratio](#normal_shock_density_ratio) (density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_DENSITY_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `pressure_ratio` | number | no unit | The outlet pressure divided by the inlet pressure. | finite and greater than 1. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `eta_p` | number | no unit | The polytropic efficiency. | finite, greater than 0 and at most 1. |

- **Result:** The efficiency (no unit).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC(10,1.4,0.78) = 0.702761419126
  ```

- **Method:** eta_s = (PR^((k-1)/k) - 1) / (PR^((k-1)/(k eta_p)) - 1).

### `POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC`

**In plain words:** Tells you the polytropic efficiency of a compressor from its isentropic efficiency and its pressure ratio.

- **Call:** `=COMPRESSIBLE.POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC(pressure_ratio, k, eta_s)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound, before the shock. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `NORMAL_SHOCK_DENSITY_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_DENSITY_RATIO_U(1.4,2,0.001,0.002) = 2.66666666667, 0.00349406708595
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `NORMAL_SHOCK_DENSITY_RATIO`.

### `NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO_U`

**In plain words:** Gives the same result as [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) (normal shock mach from density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev)`
=======
  | `pressure_ratio` | number | no unit | The outlet pressure divided by the inlet pressure. | finite and greater than 1. |
  | `k` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `eta_s` | number | no unit | The isentropic efficiency. | finite, greater than 0 and at most 1. |

- **Result:** The efficiency (no unit).
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC(10,1.4,0.8) = 0.852544479167
  ```

- **Method:** The inverse of ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC.

### `COMPRESSION_POWER`

**In plain words:** Tells you the power of a compressor from the work per mole and the molar flow.

- **Call:** `=COMPRESSIBLE.COMPRESSION_POWER(work_per_mol, molar_flow)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | Rho2/rho1, the density after the shock over that before it. | finite and at least 1; below (gamma + 1)/(gamma - 1). |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO_U(1.4,3,0.001,0.003) = 2.23606797750, 0.00291070819943
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO`.

### `NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH_U`

**In plain words:** Gives the same result as [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) (normal shock mach from downstream mach) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach2 are measured numbers.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH_U(gamma, mach2, gamma_std_dev, mach2_std_dev)`
=======
  | `work_per_mol` | number | J mol^-1 | The compression work per mole. | finite and greater than 0. |
  | `molar_flow` | number | mol s^-1 | The molar flow. | finite and greater than 0. |

- **Result:** The power in W.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.COMPRESSION_POWER(100,2) = 200.000000000
  ```

- **Method:** Power = work times molar flow.

### `COMPRESSION_POWER_MASS`

**In plain words:** Tells you the power of a compressor from the work per mole, the molar mass and the mass flow.

- **Call:** `=COMPRESSIBLE.COMPRESSION_POWER_MASS(work_per_mol, molar_mass, mass_flow)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach2` | number | no unit | The Mach number after the shock. | finite, sqrt((gamma - 1)/(2 gamma)) < mach2 <= 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach2_std_dev` | number | same as `mach2` | The standard deviation of `mach2`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH_U(1.4,0.8,0.001,0.0008) = 1.27306309945, 0.00149534800911
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH`.

### `NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO_U`

**In plain words:** Gives the same result as [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) (normal shock mach from pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev)`
=======
  | `work_per_mol` | number | J mol^-1 | The compression work per mole. | finite and greater than 0. |
  | `molar_mass` | number | kg mol^-1 | The molar mass of the gas. | finite and greater than 0. |
  | `mass_flow` | number | kg s^-1 | The mass flow. | finite and greater than 0. |

- **Result:** The power in W.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.COMPRESSION_POWER_MASS(100,0.02,4) = 20000.0000000
  ```

- **Method:** Power = work times mass flow / molar mass.

### `PIPELINE_FLOW`

**In plain words:** Tells you the volume flow of natural gas in a long pipe from the pressures at both ends, with the formula that you name.

- **Call:** `=COMPRESSIBLE.PIPELINE_FLOW(formula, sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P2/p1, the pressure after the shock over that before it. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO_U(1.4,4.5,0.001,0.005) = 2.00000000000, 0.00109443309573
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO`.

### `NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO_U`

**In plain words:** Gives the same result as [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) (normal shock mach from temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev)`
=======
  | `formula` | text | no unit | The name of the pipeline formula, as text. | one of weymouth, panhandle_a, panhandle_b, spitzglass_high, oliphant, fritzsche, muller, igt. |
  | `sg` | number | no unit | The gas density relative to air. | finite and greater than 0. |
  | `t_avg` | number | kelvin | The mean gas temperature. | finite and greater than 0. |
  | `length` | number | metre | The length of the pipe. | finite and greater than 0. |
  | `diameter` | number | metre | The inner diameter of the pipe. | finite and greater than 0. |
  | `p1` | number | pascal | The pressure at the inlet. | finite and greater than 0. |
  | `p2` | number | pascal | The absolute pressure at the outlet. | finite, greater than 0 and below p1. |
  | `z_avg` | number | no unit | The mean compressibility factor. | finite and greater than 0. |
  | `efficiency` | number | no unit | The efficiency factor of the pipeline. | finite and greater than 0. |
  | `viscosity` | number | Pa s | The gas viscosity. | finite and greater than 0. |
  | `t_std` | number | kelvin | The standard temperature (288.7 for the usual state). | finite and greater than 0. |
  | `p_std` | number | pascal | The standard pressure (101325 for the usual state). | finite and greater than 0. |

- **Result:** The volume flow in m^3/s at the standard state.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.PIPELINE_FLOW("weymouth",0.693,277.15,160000,0.34,9000000,2000000,1,1,0.00001,288.7,101325) = 34.8666199205
  ```

- **Method:** An empirical formula for natural gas in the turbulent range; the constants are rounded unit conversions.

### `PIPELINE_FLOW_ALL`

**In plain words:** Tells you the volume flow of the eight pipeline formulas for the same input. It gives one row of eight numbers.

- **Call:** `=COMPRESSIBLE.PIPELINE_FLOW_ALL(sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | T2/T1, the temperature after the shock over that before it (absolute temperatures). | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO_U(1.4,1.7,0.001,0.002) = 2.01533579312, 0.00312615842172
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO`.

### `NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO_U`

**In plain words:** Gives the same result as [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) (normal shock mach from total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev)`
=======
  | `sg` | number | no unit | The gas density relative to air. | finite and greater than 0. |
  | `t_avg` | number | kelvin | The mean gas temperature. | finite and greater than 0. |
  | `length` | number | metre | The length of the pipe. | finite and greater than 0. |
  | `diameter` | number | metre | The inner diameter of the pipe. | finite and greater than 0. |
  | `p1` | number | pascal | The pressure at the inlet. | finite and greater than 0. |
  | `p2` | number | pascal | The absolute pressure at the outlet. | finite, greater than 0 and below p1. |
  | `z_avg` | number | no unit | The mean compressibility factor. | finite and greater than 0. |
  | `efficiency` | number | no unit | The efficiency factor of the pipeline. | finite and greater than 0. |
  | `viscosity` | number | Pa s | The gas viscosity. | finite and greater than 0. |
  | `t_std` | number | kelvin | The standard temperature (288.7 for the usual state). | finite and greater than 0. |
  | `p_std` | number | pascal | The standard pressure (101325 for the usual state). | finite and greater than 0. |

- **Result:** One row of eight flows in m^3/s, in this order: weymouth, panhandle_a, panhandle_b, spitzglass_high, oliphant, fritzsche, muller, igt.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.PIPELINE_FLOW_ALL(0.693,277.15,160000,0.34,9000000,2000000,1,1,0.00001,288.7,101325) = 34.8666199205, 46.2617605856, 46.0365878585, 29.4267024628, 28.8515145314, 39.4214938440, 60.4575872166, 48.9234691619
  ```

- **Method:** The eight formulas of PIPELINE_FLOW.

### `PIPELINE_INLET_PRESSURE`

**In plain words:** Tells you the inlet pressure that gives the flow `q`, with the formula that you name. The input that is solved for is ignored.

- **Call:** `=COMPRESSIBLE.PIPELINE_INLET_PRESSURE(formula, sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P02/p01, the stagnation pressure after the shock over that before it. | finite, 0 < ratio <= 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO_U(1.4,0.7,0.001,0.0007) = 2.04466586386, 0.00156108887774
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO`.

### `NORMAL_SHOCK_MACH_U`

**In plain words:** Gives the same result as [normal_shock_mach](#normal_shock_mach) (downstream Mach number) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_MACH_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `formula` | text | no unit | The name of the pipeline formula, as text. | one of weymouth, panhandle_a, panhandle_b, spitzglass_high, oliphant, fritzsche, muller, igt. |
  | `sg` | number | no unit | The gas density relative to air. | finite and greater than 0. |
  | `t_avg` | number | kelvin | The mean gas temperature. | finite and greater than 0. |
  | `length` | number | metre | The length of the pipe. | finite and greater than 0. |
  | `diameter` | number | metre | The inner diameter of the pipe. | finite and greater than 0. |
  | `p1` | number | pascal | The pressure at the inlet. | finite and greater than 0. |
  | `p2` | number | pascal | The absolute pressure at the outlet. | finite, greater than 0 and below p1. |
  | `z_avg` | number | no unit | The mean compressibility factor. | finite and greater than 0. |
  | `efficiency` | number | no unit | The efficiency factor of the pipeline. | finite and greater than 0. |
  | `viscosity` | number | Pa s | The gas viscosity. | finite and greater than 0. |
  | `t_std` | number | kelvin | The standard temperature (288.7 for the usual state). | finite and greater than 0. |
  | `p_std` | number | pascal | The standard pressure (101325 for the usual state). | finite and greater than 0. |
  | `q` | number | m^3 s^-1 | The volume flow at the standard state. | finite and greater than 0. |

- **Result:** The inlet pressure in Pa.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.PIPELINE_INLET_PRESSURE("weymouth",0.693,277.15,160000,0.34,9000000,2000000,1,1,0.00001,288.7,101325,34.86661992053716) = 9000000.00000
  ```

- **Method:** Solves the formula for the inlet pressure with a bisection.

### `PIPELINE_OUTLET_PRESSURE`

**In plain words:** Tells you the outlet pressure that gives the flow `q`, with the formula that you name. The input that is solved for is ignored.

- **Call:** `=COMPRESSIBLE.PIPELINE_OUTLET_PRESSURE(formula, sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound, before the shock. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `NORMAL_SHOCK_MACH`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_MACH_U(1.4,2,0.001,0.002) = 0.577350269190, 0.000367309886002
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `NORMAL_SHOCK_MACH`.

### `NORMAL_SHOCK_PITOT_RATIO_U`

**In plain words:** Gives the same result as [normal_shock_pitot_ratio](#normal_shock_pitot_ratio) (Pitot pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_PITOT_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `formula` | text | no unit | The name of the pipeline formula, as text. | one of weymouth, panhandle_a, panhandle_b, spitzglass_high, oliphant, fritzsche, muller, igt. |
  | `sg` | number | no unit | The gas density relative to air. | finite and greater than 0. |
  | `t_avg` | number | kelvin | The mean gas temperature. | finite and greater than 0. |
  | `length` | number | metre | The length of the pipe. | finite and greater than 0. |
  | `diameter` | number | metre | The inner diameter of the pipe. | finite and greater than 0. |
  | `p1` | number | pascal | The pressure at the inlet. | finite and greater than 0. |
  | `p2` | number | pascal | The absolute pressure at the outlet. | finite, greater than 0 and below p1. |
  | `z_avg` | number | no unit | The mean compressibility factor. | finite and greater than 0. |
  | `efficiency` | number | no unit | The efficiency factor of the pipeline. | finite and greater than 0. |
  | `viscosity` | number | Pa s | The gas viscosity. | finite and greater than 0. |
  | `t_std` | number | kelvin | The standard temperature (288.7 for the usual state). | finite and greater than 0. |
  | `p_std` | number | pascal | The standard pressure (101325 for the usual state). | finite and greater than 0. |
  | `q` | number | m^3 s^-1 | The volume flow at the standard state. | finite and greater than 0. |

- **Result:** The outlet pressure in Pa.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.PIPELINE_OUTLET_PRESSURE("weymouth",0.693,277.15,160000,0.34,9000000,2000000,1,1,0.00001,288.7,101325,34.86661992053716) = 2000000.00000
  ```

- **Method:** Solves the formula for the outlet pressure with a bisection.

### `PIPELINE_LENGTH`

**In plain words:** Tells you the length of the pipe that gives the flow `q`, with the formula that you name. The input that is solved for is ignored.

- **Call:** `=COMPRESSIBLE.PIPELINE_LENGTH(formula, sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound, before the shock. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `NORMAL_SHOCK_PITOT_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_PITOT_RATIO_U(1.4,2,0.001,0.002) = 5.64044081282, 0.0105829763191
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `NORMAL_SHOCK_PITOT_RATIO`.

### `NORMAL_SHOCK_PRESSURE_RATIO_U`

**In plain words:** Gives the same result as [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) (static pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_PRESSURE_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
=======
  | `formula` | text | no unit | The name of the pipeline formula, as text. | one of weymouth, panhandle_a, panhandle_b, spitzglass_high, oliphant, fritzsche, muller, igt. |
  | `sg` | number | no unit | The gas density relative to air. | finite and greater than 0. |
  | `t_avg` | number | kelvin | The mean gas temperature. | finite and greater than 0. |
  | `length` | number | metre | The length of the pipe. | finite and greater than 0. |
  | `diameter` | number | metre | The inner diameter of the pipe. | finite and greater than 0. |
  | `p1` | number | pascal | The pressure at the inlet. | finite and greater than 0. |
  | `p2` | number | pascal | The absolute pressure at the outlet. | finite, greater than 0 and below p1. |
  | `z_avg` | number | no unit | The mean compressibility factor. | finite and greater than 0. |
  | `efficiency` | number | no unit | The efficiency factor of the pipeline. | finite and greater than 0. |
  | `viscosity` | number | Pa s | The gas viscosity. | finite and greater than 0. |
  | `t_std` | number | kelvin | The standard temperature (288.7 for the usual state). | finite and greater than 0. |
  | `p_std` | number | pascal | The standard pressure (101325 for the usual state). | finite and greater than 0. |
  | `q` | number | m^3 s^-1 | The volume flow at the standard state. | finite and greater than 0. |

- **Result:** The length of the pipe in m.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.PIPELINE_LENGTH("weymouth",0.693,277.15,160000,0.34,9000000,2000000,1,1,0.00001,288.7,101325,34.86661992053716) = 160000.000000
  ```

- **Method:** Solves the formula for the length of the pipe with a bisection.

### `PIPELINE_DIAMETER`

**In plain words:** Tells you the inner diameter that gives the flow `q`, with the formula that you name. The input that is solved for is ignored.

- **Call:** `=COMPRESSIBLE.PIPELINE_DIAMETER(formula, sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, q)`
>>>>>>> origin/dev-002
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
<<<<<<< HEAD
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound, before the shock. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `NORMAL_SHOCK_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_PRESSURE_RATIO_U(1.4,2,0.001,0.002) = 4.50000000000, 0.00939128215717
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `NORMAL_SHOCK_PRESSURE_RATIO`.

### `NORMAL_SHOCK_TEMPERATURE_RATIO_U`

**In plain words:** Gives the same result as [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) (temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_TEMPERATURE_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound, before the shock. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `NORMAL_SHOCK_TEMPERATURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_TEMPERATURE_RATIO_U(1.4,2,0.001,0.002) = 1.68750000000, 0.00225433609961
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `NORMAL_SHOCK_TEMPERATURE_RATIO`.

### `NORMAL_SHOCK_TOTAL_PRESSURE_RATIO_U`

**In plain words:** Gives the same result as [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) (total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.NORMAL_SHOCK_TOTAL_PRESSURE_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound, before the shock. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `NORMAL_SHOCK_TOTAL_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.NORMAL_SHOCK_TOTAL_PRESSURE_RATIO_U(1.4,2,0.001,0.002) = 0.720873861485, 0.000953225009422
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `NORMAL_SHOCK_TOTAL_PRESSURE_RATIO`.

### `OBLIQUE_SHOCK_DEFLECTION_U`

**In plain words:** Gives the same result as [oblique_shock_deflection](#oblique_shock_deflection) (deflection) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_DEFLECTION_U(gamma, mach, beta, gamma_std_dev, mach_std_dev, beta_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |
  | `beta` | number | radians | The angle between the shock wave and the flow direction. | finite, 0 < beta <= pi/2 and mach sin(beta) >= 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |
  | `beta_std_dev` | number | same as `beta` | The standard deviation of `beta`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `OBLIQUE_SHOCK_DEFLECTION`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_DEFLECTION_U(1.4,2,0.7,0.001,0.002,0.0007) = 0.187078802971, 0.000901088084321
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `OBLIQUE_SHOCK_DEFLECTION`.

### `OBLIQUE_SHOCK_DOWNSTREAM_MACH_U`

**In plain words:** Gives the same result as [oblique_shock_downstream_mach](#oblique_shock_downstream_mach) (downstream mach) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_DOWNSTREAM_MACH_U(gamma, mach, beta, gamma_std_dev, mach_std_dev, beta_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |
  | `beta` | number | radians | The angle between the shock wave and the flow direction. | finite, 0 < beta <= pi/2 and mach sin(beta) >= 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |
  | `beta_std_dev` | number | same as `beta` | The standard deviation of `beta`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `OBLIQUE_SHOCK_DOWNSTREAM_MACH`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_DOWNSTREAM_MACH_U(1.4,2,0.7,0.001,0.002,0.0007) = 1.61372581626, 0.00143933507192
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `OBLIQUE_SHOCK_DOWNSTREAM_MACH`.

### `OBLIQUE_SHOCK_MAX_DEFLECTION_U`

**In plain words:** Gives the same result as [oblique_shock_max_deflection](#oblique_shock_max_deflection) (largest attached deflection (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `OBLIQUE_SHOCK_MAX_DEFLECTION`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION_U(1.4,2,0.001,0.002) = 0.400963770040, 0.000664410159902
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `OBLIQUE_SHOCK_MAX_DEFLECTION`.

### `OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE_U`

**In plain words:** Gives the same result as [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) (the wave angle of the largest attached deflection (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE_U(1.4,2,0.001,0.002) = 1.12868662195, 0.000112356045451
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE`.

### `OBLIQUE_SHOCK_SONIC_DEFLECTION_U`

**In plain words:** Gives the same result as [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) (the deflection at which the flow behind the shock is at Mach 1 (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_DEFLECTION_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `OBLIQUE_SHOCK_SONIC_DEFLECTION`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_DEFLECTION_U(1.4,2,0.001,0.002) = 0.396294228747, 0.000675148622791
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `OBLIQUE_SHOCK_SONIC_DEFLECTION`.

### `OBLIQUE_SHOCK_SONIC_WAVE_ANGLE_U`

**In plain words:** Gives the same result as [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) (the wave angle at which the flow behind the shock is at Mach 1 (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_WAVE_ANGLE_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `OBLIQUE_SHOCK_SONIC_WAVE_ANGLE`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_WAVE_ANGLE_U(1.4,2,0.001,0.002) = 1.07312217698, 0.000131228842741
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `OBLIQUE_SHOCK_SONIC_WAVE_ANGLE`.

### `OBLIQUE_SHOCK_WAVE_ANGLE_U`

**In plain words:** Gives the same result as [oblique_shock_wave_angle](#oblique_shock_wave_angle) (the wave angle (radians) for a deflection) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, theta are measured numbers.

- **Call:** `=COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE_U(gamma, mach, theta, gamma_std_dev, mach_std_dev, theta_std_dev, branch)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |
  | `theta` | number | radians | The angle by which the flow turns. | finite, at least 0, at most oblique_shock_max_deflection. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |
  | `theta_std_dev` | number | same as `theta` | The standard deviation of `theta`. An empty cell counts as 0. | finite and at least 0. |
  | `branch` | whole number | no unit | Which of the two possible shocks you want. | 0 weak, 1 strong; finite whole number. |

- **Result:** One row of three cells: the value (the same number as `OBLIQUE_SHOCK_WAVE_ANGLE`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE_U(1.4,2,0.2,0.001,0.002,0.0002,0) = 0.714650878526, 0.000776532638958
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `OBLIQUE_SHOCK_WAVE_ANGLE`.

### `PRANDTL_MEYER_ANGLE_U`

**In plain words:** Gives the same result as [prandtl_meyer_angle](#prandtl_meyer_angle) (the Prandtl-Meyer angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.PRANDTL_MEYER_ANGLE_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `PRANDTL_MEYER_ANGLE`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.PRANDTL_MEYER_ANGLE_U(1.4,2,0.001,0.002) = 0.460413682083, 0.00103008103565
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `PRANDTL_MEYER_ANGLE`.

### `PRANDTL_MEYER_MACH_U`

**In plain words:** Gives the same result as [prandtl_meyer_mach](#prandtl_meyer_mach) (the Mach number for a Prandtl-Meyer angle) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, nu are measured numbers.

- **Call:** `=COMPRESSIBLE.PRANDTL_MEYER_MACH_U(gamma, nu, gamma_std_dev, nu_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `nu` | number | radians | The Prandtl-Meyer angle. | finite, at least 0 and below prandtl_meyer_max_angle. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `nu_std_dev` | number | same as `nu` | The standard deviation of `nu`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `PRANDTL_MEYER_MACH`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.PRANDTL_MEYER_MACH_U(1.4,0.5,0.001,0.0005) = 2.08326364916, 0.00138037521074
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `PRANDTL_MEYER_MACH`.

### `PRANDTL_MEYER_MAX_ANGLE_U`

**In plain words:** Gives the same result as [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) (the largest Prandtl-Meyer angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma are measured numbers.

- **Call:** `=COMPRESSIBLE.PRANDTL_MEYER_MAX_ANGLE_U(gamma, gamma_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `PRANDTL_MEYER_MAX_ANGLE`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.PRANDTL_MEYER_MAX_ANGLE_U(1.4,0.001) = 2.27685316369, 0.00400796821926
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `PRANDTL_MEYER_MAX_ANGLE`.

### `RAYLEIGH_DENSITY_RATIO_U`

**In plain words:** Gives the same result as [rayleigh_density_ratio](#rayleigh_density_ratio) (the density ratio rho/rho*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_DENSITY_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and greater than 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `RAYLEIGH_DENSITY_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_DENSITY_RATIO_U(1.4,2,0.001,0.002) = 0.687500000000, 0.000245676591981
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `RAYLEIGH_DENSITY_RATIO`.

### `RAYLEIGH_MACH_FROM_PRESSURE_RATIO_U`

**In plain words:** Gives the same result as [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) (the Mach number from the pressure ratio p/p*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_MACH_FROM_PRESSURE_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P/p*, the pressure over that at Mach 1. | finite, 0 < ratio <= gamma + 1. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `RAYLEIGH_MACH_FROM_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_MACH_FROM_PRESSURE_RATIO_U(1.4,0.8,0.001,0.0008) = 1.19522860933, 0.000898008101056
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `RAYLEIGH_MACH_FROM_PRESSURE_RATIO`.

### `RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO_U`

**In plain words:** Gives the same result as [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) (the Mach number from the total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev, regime)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | P0/p0*, the stagnation pressure over that at Mach 1. | finite, at least 1; subsonic: at most the ratio at Mach 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |
  | `regime` | whole number | no unit | Which of the two possible answers you want. | 0 subsonic, 1 supersonic; finite whole number. |

- **Result:** One row of three cells: the value (the same number as `RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO_U(1.4,1.1,0.001,0.001,0) = 0.534675752211, 0.00251803466675
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO`.

### `RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO_U`

**In plain words:** Gives the same result as [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) (the Mach number from the total temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO_U(gamma, ratio, gamma_std_dev, ratio_std_dev, regime)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `ratio` | number | no unit | T0/T0*, the stagnation temperature over that at Mach 1. | finite, in [0, 1]; supersonic: ((gamma^2 - 1)/gamma^2, 1]. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `ratio_std_dev` | number | same as `ratio` | The standard deviation of `ratio`. An empty cell counts as 0. | finite and at least 0. |
  | `regime` | whole number | no unit | Which of the two possible answers you want. | 0 subsonic, 1 supersonic; finite whole number. |

- **Result:** One row of three cells: the value (the same number as `RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO_U(1.4,0.8,0.001,0.0008,0) = 0.583049169070, 0.000700790337393
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO`.

### `RAYLEIGH_PRESSURE_RATIO_U`

**In plain words:** Gives the same result as [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) (the pressure ratio p/p*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_PRESSURE_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `RAYLEIGH_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_PRESSURE_RATIO_U(1.4,2,0.001,0.002) = 0.363636363636, 0.000620911217003
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `RAYLEIGH_PRESSURE_RATIO`.

### `RAYLEIGH_TEMPERATURE_RATIO_U`

**In plain words:** Gives the same result as [rayleigh_temperature_ratio](#rayleigh_temperature_ratio) (the temperature ratio T/T*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_TEMPERATURE_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `RAYLEIGH_TEMPERATURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_TEMPERATURE_RATIO_U(1.4,2,0.001,0.002) = 0.528925619835, 0.000764027023625
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `RAYLEIGH_TEMPERATURE_RATIO`.

### `RAYLEIGH_TOTAL_PRESSURE_RATIO_U`

**In plain words:** Gives the same result as [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) (the total pressure ratio p0/p0*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_TOTAL_PRESSURE_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `RAYLEIGH_TOTAL_PRESSURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_TOTAL_PRESSURE_RATIO_U(1.4,2,0.001,0.002) = 1.50309597853, 0.00217073403027
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `RAYLEIGH_TOTAL_PRESSURE_RATIO`.

### `RAYLEIGH_TOTAL_TEMPERATURE_RATIO_U`

**In plain words:** Gives the same result as [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) (the total temperature ratio T0/T0*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_TOTAL_TEMPERATURE_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `RAYLEIGH_TOTAL_TEMPERATURE_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_TOTAL_TEMPERATURE_RATIO_U(1.4,2,0.001,0.002) = 0.793388429752, 0.000472525977063
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `RAYLEIGH_TOTAL_TEMPERATURE_RATIO`.

### `RAYLEIGH_VELOCITY_RATIO_U`

**In plain words:** Gives the same result as [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) (the velocity ratio V/V*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

- **Call:** `=COMPRESSIBLE.RAYLEIGH_VELOCITY_RATIO_U(gamma, mach, gamma_std_dev, mach_std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | no unit | The ratio of specific heats of the gas. | finite and greater than 1. |
  | `mach` | number | no unit | The flow speed divided by the speed of sound. | finite and at least 0. |
  | `gamma_std_dev` | number | same as `gamma` | The standard deviation of `gamma`. An empty cell counts as 0. | finite and at least 0. |
  | `mach_std_dev` | number | same as `mach` | The standard deviation of `mach`. An empty cell counts as 0. | finite and at least 0. |

- **Result:** One row of three cells: the value (the same number as `RAYLEIGH_VELOCITY_RATIO`), the standard deviation of the value (std_dev) and a note. The note is empty, or it says `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. If an output cannot be given, the first two cells are `#N/A` and the note gives the reason.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
  - A std_dev is negative, infinite or not a number (cell `#NUM!`). The text names std_dev.
- **Example:**

  ```text
  =COMPRESSIBLE.RAYLEIGH_VELOCITY_RATIO_U(1.4,2,0.001,0.002) = 1.45454545455, 0.000519778574769
  ```

- **Method:** First-order propagation of the standard deviations with the partial derivatives of `RAYLEIGH_VELOCITY_RATIO`.

<!-- uncertain:end -->
=======
  | `formula` | text | no unit | The name of the pipeline formula, as text. | one of weymouth, panhandle_a, panhandle_b, spitzglass_high, oliphant, fritzsche, muller, igt. |
  | `sg` | number | no unit | The gas density relative to air. | finite and greater than 0. |
  | `t_avg` | number | kelvin | The mean gas temperature. | finite and greater than 0. |
  | `length` | number | metre | The length of the pipe. | finite and greater than 0. |
  | `diameter` | number | metre | The inner diameter of the pipe. | finite and greater than 0. |
  | `p1` | number | pascal | The pressure at the inlet. | finite and greater than 0. |
  | `p2` | number | pascal | The absolute pressure at the outlet. | finite, greater than 0 and below p1. |
  | `z_avg` | number | no unit | The mean compressibility factor. | finite and greater than 0. |
  | `efficiency` | number | no unit | The efficiency factor of the pipeline. | finite and greater than 0. |
  | `viscosity` | number | Pa s | The gas viscosity. | finite and greater than 0. |
  | `t_std` | number | kelvin | The standard temperature (288.7 for the usual state). | finite and greater than 0. |
  | `p_std` | number | pascal | The standard pressure (101325 for the usual state). | finite and greater than 0. |
  | `q` | number | m^3 s^-1 | The volume flow at the standard state. | finite and greater than 0. |

- **Result:** The inner diameter in m.
- **Errors:**
  - An input is outside its allowed range (cell `#NUM!`). Change the input so that it is inside its limits.
- **Example:**

  ```text
  =COMPRESSIBLE.PIPELINE_DIAMETER("weymouth",0.693,277.15,160000,0.34,9000000,2000000,1,1,0.00001,288.7,101325,34.86661992053716) = 0.340000000000
  ```

- **Method:** Solves the formula for the inner diameter with a bisection.
>>>>>>> origin/dev-002

## Errors

A formula that fails shows an error code in the cell. Hover over the cell to read the message.

| Cause | Cell |
| --- | --- |
| An input is out of range (`invalid_input`) | `#NUM!` |
| No physical value exists, or the result is too large (`no_value`) | `#NUM!` |
| The solver did not finish (`no_convergence`) | `#VALUE!` |
| `regime` or `branch` is not 0 or 1, or the call is bad (`bad_call`) | `#VALUE!` |

The XLL add-in shows `#NUM!` for a wrong `regime` or `branch`, and it does not show the message text. Excel itself can show `#VALUE!` before the call, for example when a cell holds text instead of a number.

## Number types

- Excel functions use double precision (`f64`) only. The single precision (`f32`) functions of the library are not in Excel.
- Inputs are numbers in cells. `regime` and `branch` are whole numbers.
- Excel shows a number with the format of the cell. The examples in this page show 12 significant digits.

## Accuracy

The library results were compared with the same formulas computed by the mpmath tool at 70 digits, and with numpy and scipy. The report has 6,653 rows for `f64` over the 50 functions. The Excel add-ins use the same Rust code as the other languages, so they give the same numbers. The largest measured error is 127.9, for `OBLIQUE_SHOCK_WAVE_ANGLE`. It is measured in units of the machine epsilon times a scale that each row defines. It is not a bound on the relative error. See the [validation report](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/validation-report.json).

The batch functions and `batch_kernel` are in the Rust library only.

<<<<<<< HEAD
Not in this language: mass_flow_parameter, choked_flow_parameter, mass_flow, choked_mass_flow, throat_area_for_mass_flow, critical_pressure_ratio, discharge_mass_flow, nozzle_pressure_ratios, nozzle_regime, nozzle_shock_location, thrust_coefficient, thrust, characteristic_velocity, specific_impulse, isothermal_work_compression, isentropic_work_compression, isentropic_t_rise_compression, polytropic_exponent, polytropic_efficiency_from_exponent, isentropic_efficiency_from_polytropic, polytropic_efficiency_from_isentropic, compression_power, compression_power_mass. The add-in gets these 23 functions, and the pipeline formulas, after the WebAssembly module, in a later release.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_propagate, isentropic_density_ratio_propagate, isentropic_area_ratio_propagate, fanno_temperature_ratio_propagate, fanno_pressure_ratio_propagate, fanno_density_ratio_propagate, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_density_ratio_propagate, normal_shock_density_ratio_propagate, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_propagate, normal_shock_pitot_ratio_propagate, normal_shock_pressure_ratio_propagate, normal_shock_temperature_ratio_propagate, normal_shock_total_pressure_ratio_propagate, oblique_shock_deflection_propagate, oblique_shock_downstream_mach_propagate, oblique_shock_max_deflection_propagate, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_propagate, expansion_fan_mach_propagate, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate
=======
Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, isentropic_temperature_ratio_u, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_u, isentropic_pressure_ratio_propagate, isentropic_density_ratio_u, isentropic_density_ratio_propagate, isentropic_area_ratio_u, isentropic_area_ratio_propagate, fanno_temperature_ratio_u, fanno_temperature_ratio_propagate, fanno_pressure_ratio_u, fanno_pressure_ratio_propagate, fanno_density_ratio_u, fanno_density_ratio_propagate, fanno_velocity_ratio_u, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_u, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_u, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_u, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_u, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_u, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_u, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_u, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_propagate, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate, normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_propagate, oblique_shock_deflection_u, oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u, rayleigh_pressure_ratio_u, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_u, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_u, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_u, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_u, prandtl_meyer_mach_propagate, expansion_fan_mach_u, expansion_fan_mach_propagate, mach_angle_u, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_u, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_u, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_u, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_u, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_u, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_u, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate
>>>>>>> origin/dev-002

The six pipe-flow functions are in the Office add-in (rows above): `ISOTHERMAL_MASS_FLUX` and `ADIABATIC_MASS_FLUX` give one row of numbers (the last number is 1 for a choked flow). The XLL add-in (C library) does not have them yet.

The nozzle-flow, compressor-work and pipeline-formula functions (29 functions) are in the Office add-in too: `NOZZLE_*`, `PIPELINE_*` and the compression names. The pipeline formula is chosen by its name as text, and `PIPELINE_FLOW_ALL` gives the eight flows in one row. The forms with uncertainty (`_u`) are not in the add-in. The XLL add-in does not have them yet.

## Release notes

- **Unreleased:** The library can be used from Excel. There is an Office add-in and an XLL add-in. Both are in this repository and in no package registry. Build them from a checkout.
- Releases of other languages: see the [full CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-compressible/issues).

## Technical notes

### Status
The five Office.js parts are implemented: dispatch, forward functions, inverse functions,
metadata and runtime build, and this checked guide and example. Nothing is published to
AppSource or npm. The Excel XLL chain follows; see [the XLL guide](excel-xll.md) for that binding.

### How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and the compiled
`register.js` module. On `Office.onReady`, registration fetches the wasm asset, calls
`setEngine`, installs the Excel error factory, then associates every uppercase function id.
`excel/generated/functions.json` supplies descriptions and parameter information to Excel;
`excel/tools/addin.mjs` generates it from the JSDoc of `excel/src/functions.ts` and checks for
drift. Do not edit the generated metadata by hand.

Each worksheet function calls the `f64` object in `wasm/js/compressible.js`. That wrapper
calls the plain ABI in `wasm/`, which uses `capi/` and the core Rust crate. There is no
runtime npm dependency. The manifest declares the `COMPRESSIBLE` namespace and a shared
runtime with long lifetime. One wasm instance serves that runtime.

### Build and sideload

These are owner steps; the gate does not run them as a sideload or install anything.
The gate does check the build separately. Run from the repository root with the Rust wasm
target and the host JavaScript tools installed:

```sh
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-fluid-compressible-wasm
node excel/tools/addin.mjs build target/excel/dist
```

The output preserves `excel/src/`, `excel/generated/` and `wasm/js/`, and puts `manifest.xml`
at the build root. The wasm asset is copied beside `register.js`; build the module first
so the add-in build does not report it as skipped.

1. Serve `target/excel/dist` over HTTPS on `localhost:3000`, using a certificate trusted by
   the Excel host. The repository does not start an HTTPS server.
2. The manifest URLs `https://localhost:3000/excel/src/functions.html` and
   `https://localhost:3000/excel/generated/functions.json` are sideload placeholders.
   Keep the served paths consistent with them, or update the owner's deployment copy.
3. In a host with custom functions and shared runtime support, choose **Insert > Add-ins >
   Upload My Add-in**, then select `target/excel/dist/manifest.xml`.
4. Enter `=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2)` in a cell and compare with the
   checked example below.

The online `office-addin-manifest validate target/excel/dist/manifest.xml` command is an
owner check, separate from the offline gate. The gate checks XML, resources and namespace
locally; it does not prove Excel host compatibility or perform a real sideload.

### Lint and tests

Install host tools once as an owner step (the gate never runs `npm install`):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate uses that prefix by default; `RICEMATH_JS_TOOLS` can select another host tool
prefix. No package installation is needed in `excel/`. Run the repository gate:

```sh
nice -n 10 tools/gate.sh
```

Its Excel steps check `functions.json` against JSDoc, run `tsc --strict --noEmit`, run
ESLint with typescript-eslint strict rules and Prettier, check the manifest, run all
`excel/tests/*.test.ts` under Node over the wasm module, and build `target/excel/dist`.
Lint exceptions must use exactly `// eslint-disable-next-line <rule> -- <reason>`.
TypeScript must remain erasable; tests await each `node:test` call and type their callbacks.

The Node tests need no Excel. They cover dispatch and error mapping, fixture replay,
inverse branches and edge cases, metadata and manifest rejection, registration ordering,
build outputs, and this guide's source and output. `excel/tests/docs.test.ts` compares
output line by line and names the document line if it differs; it also tests altered,
missing and extra output lines, every metadata id and argument, and the required sections.
A green gate exits zero and ends with `GATE GREEN`.

To run only the documentation tests after building the wasm module:

```sh
RICEMATH_FLUID_COMPRESSIBLE_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_fluid_compressible_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

### Example

Run the checked Node example from the repository root, passing the module path as its
first argument. It prints five formulas from different flow modules with 12 significant
digits, followed by a `#NUM!` cell with its message and a `#VALUE!` cell for an invalid branch.
Excel displays the error code in the cell and its explanatory message on hover; Node prints
both together. Excel's numeric display depends on the cell's number format.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_fluid_compressible_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->

```text
=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2) = 7.82444906687
=COMPRESSIBLE.NORMAL_SHOCK_MACH(1.4,2) = 0.577350269190
=COMPRESSIBLE.FANNO_FRICTION_PARAMETER(1.4,2) = 0.304996502581
=COMPRESSIBLE.PRANDTL_MEYER_ANGLE(1.4,2) = 0.460413682083
=COMPRESSIBLE.RAYLEIGH_TEMPERATURE_RATIO(1.4,2) = 0.528925619835
=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1,2) = #NUM!: invalid_input (status 1): gamma: must be finite and greater than 1
=COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE(1.4,2,0.2,2) = #VALUE!: bad_call (status 100): an explicit valid branch is required
```

Source (`excel/examples/example.ts`):

```ts
// Example for docs/excel.md.
// Usage: node --experimental-strip-types excel/examples/example.ts <wasm module>
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/compressible.js";
import { setEngine } from "../src/engine.ts";
import * as flow from "../src/functions.ts";

function wasmPath(): string {
  const path = process.argv[2];
  if (path === undefined || path.length === 0) {
    throw new Error(
      "usage: node --experimental-strip-types excel/examples/example.ts <wasm module>",
    );
  }
  return path;
}

function show(formula: string, value: () => number): void {
  try {
    console.log(`${formula} = ${value().toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} = ${error.message}`);
  }
}

setEngine(await load(readFileSync(wasmPath())));

show("=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2)", (): number =>
  flow.isentropic_pressure_ratio(1.4, 2),
);
show("=COMPRESSIBLE.NORMAL_SHOCK_MACH(1.4,2)", (): number => flow.normal_shock_mach(1.4, 2));
show("=COMPRESSIBLE.FANNO_FRICTION_PARAMETER(1.4,2)", (): number =>
  flow.fanno_friction_parameter(1.4, 2),
);
show("=COMPRESSIBLE.PRANDTL_MEYER_ANGLE(1.4,2)", (): number => flow.prandtl_meyer_angle(1.4, 2));
show("=COMPRESSIBLE.RAYLEIGH_TEMPERATURE_RATIO(1.4,2)", (): number =>
  flow.rayleigh_temperature_ratio(1.4, 2),
);
show("=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1,2)", (): number =>
  flow.isentropic_pressure_ratio(1, 2),
);
show("=COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE(1.4,2,0.2,2)", (): number =>
  flow.oblique_shock_wave_angle(1.4, 2, 0.2, 2),
);
```

The page [Excel XLL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel-xll.md) holds the install and technical text of the XLL add-in.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

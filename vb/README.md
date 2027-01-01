# fluidcompressible, for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/vb/README.md)


This library calculates high-speed gas flow. It handles one-dimensional perfect-gas flow with a constant ratio of specific heats, `gamma`. It covers nozzles, normal and oblique shocks, expansion fans, Fanno flow and Rayleigh flow, and pipe and compression functions.

This page is for VB.NET on .NET 10 or newer. Visual Basic has no wrapper of its own: a Visual Basic program calls the assembly `RiceMath.FluidCompressible` of the [C# and .NET](../csharp/README.md) page. VBA in Office is not covered: for Excel, read the [Excel](../docs/excel.md) page.

## Install

You need the .NET 10 SDK and Rust. Build the C library from the repository root:

```text
cargo build --release -p ricemath-fluid-compressible-capi
export RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so"
```

Add a project reference to the C# project in the `.vbproj` file of your program. Give the path of the project file in this repository:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/csharp/src/RiceMath.FluidCompressible.csproj" />
</ItemGroup>
```

The variable `RICEMATH_FLUID_COMPRESSIBLE_LIB` names the built C library. On macOS the file is a `.dylib`. On Windows the file is `ricemath_fluid_compressible_capi.dll`.

## Complete example

Save this as `Program.vb`:

```vb
Imports RiceMath.FluidCompressible

Module Example
    Sub Main()
        Console.WriteLine(Compressible.IsentropicTemperatureRatio(1.4, 0.0))
        Console.WriteLine(Compressible.NormalShockPressureRatio(1.4, 2.0))
        Dim result As Uncertain = Compressible.IsentropicTemperatureRatio(Measured.Exact(1.4), New Measured(2.0, 0.1))
        Console.WriteLine($"value {result.Value}, standard deviation {result.StdDev}")
        Try
            Compressible.IsentropicTemperatureRatio(1.0, 2.0)
        Catch ex As FluidCompressibleException
            Console.WriteLine($"{ex.Kind} {ex.Field}")
        End Try
    End Sub
End Module
```

Output:

```text
1
4.5
value 1.7999999999999998, standard deviation 0.07999999999999999
InvalidInput gamma
```

## Read an error

A function returns a value or throws `FluidCompressibleException`. Catch it with `Catch ex As FluidCompressibleException`. `Kind` is `ErrorKind.InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`. `Field` names the input that was rejected. `Reason` explains the fault. `Position` is the zero-based place of the argument, or -1 if there is none. A rejected input does not stop the process, and later calls work.

## Read a result with a standard deviation

A call with `Measured` inputs returns an `Uncertain`. Make an input with `New Measured(value, stdDev)`, or `Measured.Exact(value)` when the input is exact. `Value` is the result, the same number as the plain call. `StdDev` is its standard deviation. `Gradient` gives the change of the result for each input. `Warnings` is the list of notes. The note `near_limit: mach` means that the value plus or minus 2 standard deviations of an input leaves its allowed range. You still get the full result.

When a result has no correct standard deviation, `IsAvailable` is `False`. Reading `StdDev` then throws `FluidCompressibleException`. A function with several results returns an array of `Uncertain`. The `Propagate` form takes arrays of values and standard deviations, and an optional correlation matrix (`Nothing` for none).

## Functions

Each function is a `Shared` method of `RiceMath.FluidCompressible.Compressible`. It has a `Double` form and a `Single` form. A `regime` or `branch` argument is an `Integer`. Angles are in radians. The functions without a row below have no separate method: the `Measured` form uses the name of the plain function.

<!-- BEGIN FUNCTION TABLE: written by tools/gen_vb_page.py, do not edit -->

| Function | C function |
| --- | --- |
| `FannoDensityRatio` | `fanno_density_ratio` |
| `FannoDensityRatioPropagate` | `fanno_density_ratio_propagate` |
| `FannoFrictionParameter` | `fanno_friction_parameter` |
| `FannoFrictionParameterPropagate` | `fanno_friction_parameter_propagate` |
| `FannoPressureRatio` | `fanno_pressure_ratio` |
| `FannoPressureRatioPropagate` | `fanno_pressure_ratio_propagate` |
| `FannoTemperatureRatio` | `fanno_temperature_ratio` |
| `FannoTemperatureRatioPropagate` | `fanno_temperature_ratio_propagate` |
| `FannoTotalPressureRatio` | `fanno_total_pressure_ratio` |
| `FannoTotalPressureRatioPropagate` | `fanno_total_pressure_ratio_propagate` |
| `FannoVelocityRatio` | `fanno_velocity_ratio` |
| `FannoVelocityRatioPropagate` | `fanno_velocity_ratio_propagate` |
| `FannoMachFromFrictionParameter` | `fanno_mach_from_friction_parameter` |
| `FannoMachFromFrictionParameterPropagate` | `fanno_mach_from_friction_parameter_propagate` |
| `FannoMachFromPressureRatio` | `fanno_mach_from_pressure_ratio` |
| `FannoMachFromPressureRatioPropagate` | `fanno_mach_from_pressure_ratio_propagate` |
| `FannoMachFromTemperatureRatio` | `fanno_mach_from_temperature_ratio` |
| `FannoMachFromTemperatureRatioPropagate` | `fanno_mach_from_temperature_ratio_propagate` |
| `FannoMachFromTotalPressureRatio` | `fanno_mach_from_total_pressure_ratio` |
| `FannoMachFromTotalPressureRatioPropagate` | `fanno_mach_from_total_pressure_ratio_propagate` |
| `IsentropicAreaRatio` | `isentropic_area_ratio` |
| `IsentropicAreaRatioPropagate` | `isentropic_area_ratio_propagate` |
| `IsentropicDensityRatio` | `isentropic_density_ratio` |
| `IsentropicDensityRatioPropagate` | `isentropic_density_ratio_propagate` |
| `IsentropicPressureRatio` | `isentropic_pressure_ratio` |
| `IsentropicPressureRatioPropagate` | `isentropic_pressure_ratio_propagate` |
| `IsentropicTemperatureRatio` | `isentropic_temperature_ratio` |
| `IsentropicTemperatureRatioPropagate` | `isentropic_temperature_ratio_propagate` |
| `IsentropicMachFromAreaRatio` | `isentropic_mach_from_area_ratio` |
| `IsentropicMachFromDensityRatio` | `isentropic_mach_from_density_ratio` |
| `IsentropicMachFromPressureRatio` | `isentropic_mach_from_pressure_ratio` |
| `IsentropicMachFromPressureRatioPropagate` | `isentropic_mach_from_pressure_ratio_propagate` |
| `IsentropicMachFromTemperatureRatio` | `isentropic_mach_from_temperature_ratio` |
| `IsentropicMachFromTemperatureRatioPropagate` | `isentropic_mach_from_temperature_ratio_propagate` |
| `NormalShockDensityRatio` | `normal_shock_density_ratio` |
| `NormalShockMach` | `normal_shock_mach` |
| `NormalShockPitotRatio` | `normal_shock_pitot_ratio` |
| `NormalShockPressureRatio` | `normal_shock_pressure_ratio` |
| `NormalShockTemperatureRatio` | `normal_shock_temperature_ratio` |
| `NormalShockTotalPressureRatio` | `normal_shock_total_pressure_ratio` |
| `NormalShockMachFromDensityRatio` | `normal_shock_mach_from_density_ratio` |
| `NormalShockMachFromDownstreamMach` | `normal_shock_mach_from_downstream_mach` |
| `NormalShockMachFromPressureRatio` | `normal_shock_mach_from_pressure_ratio` |
| `NormalShockMachFromTemperatureRatio` | `normal_shock_mach_from_temperature_ratio` |
| `NormalShockMachFromTotalPressureRatio` | `normal_shock_mach_from_total_pressure_ratio` |
| `ObliqueShockDeflection` | `oblique_shock_deflection` |
| `ObliqueShockDownstreamMach` | `oblique_shock_downstream_mach` |
| `ObliqueShockMaxDeflection` | `oblique_shock_max_deflection` |
| `ObliqueShockMaxDeflectionWaveAngle` | `oblique_shock_max_deflection_wave_angle` |
| `ObliqueShockSonicDeflection` | `oblique_shock_sonic_deflection` |
| `ObliqueShockSonicWaveAngle` | `oblique_shock_sonic_wave_angle` |
| `ObliqueShockWaveAngle` | `oblique_shock_wave_angle` |
| `ExpansionFanMach` | `expansion_fan_mach` |
| `MachAngle` | `mach_angle` |
| `PrandtlMeyerAngle` | `prandtl_meyer_angle` |
| `PrandtlMeyerMach` | `prandtl_meyer_mach` |
| `PrandtlMeyerMaxAngle` | `prandtl_meyer_max_angle` |
| `RayleighDensityRatio` | `rayleigh_density_ratio` |
| `RayleighPressureRatio` | `rayleigh_pressure_ratio` |
| `RayleighTemperatureRatio` | `rayleigh_temperature_ratio` |
| `RayleighTotalPressureRatio` | `rayleigh_total_pressure_ratio` |
| `RayleighTotalTemperatureRatio` | `rayleigh_total_temperature_ratio` |
| `RayleighVelocityRatio` | `rayleigh_velocity_ratio` |
| `RayleighMachFromPressureRatio` | `rayleigh_mach_from_pressure_ratio` |
| `RayleighMachFromTotalPressureRatio` | `rayleigh_mach_from_total_pressure_ratio` |
| `RayleighMachFromTotalTemperatureRatio` | `rayleigh_mach_from_total_temperature_ratio` |
| `ConicalShockFlowTaylorMaccollPropagate` | `conical_shock_flow_taylor_maccoll_propagate` |
| `ConicalShockMaxConeAngleTaylorMaccollPropagate` | `conical_shock_max_cone_angle_taylor_maccoll_propagate` |
| `ConicalShockWaveAngleTaylorMaccollPropagate` | `conical_shock_wave_angle_taylor_maccoll_propagate` |
| `ExpansionFanMachPropagate` | `expansion_fan_mach_propagate` |
| `MachAnglePropagate` | `mach_angle_propagate` |
| `PrandtlMeyerAnglePropagate` | `prandtl_meyer_angle_propagate` |
| `PrandtlMeyerMachPropagate` | `prandtl_meyer_mach_propagate` |
| `PrandtlMeyerMaxAnglePropagate` | `prandtl_meyer_max_angle_propagate` |
| `RayleighDensityRatioPropagate` | `rayleigh_density_ratio_propagate` |
| `RayleighPressureRatioPropagate` | `rayleigh_pressure_ratio_propagate` |
| `RayleighTemperatureRatioPropagate` | `rayleigh_temperature_ratio_propagate` |
| `RayleighVelocityRatioPropagate` | `rayleigh_velocity_ratio_propagate` |
| `EndWallReflectedShockPressureRatioPropagate` | `end_wall_reflected_shock_pressure_ratio_propagate` |
| `ObliqueShockRegularReflectionPropagate` | `oblique_shock_regular_reflection_propagate` |
| `RayleighMachFromPressureRatioPropagate` | `rayleigh_mach_from_pressure_ratio_propagate` |
| `RayleighMachFromTotalPressureRatioPropagate` | `rayleigh_mach_from_total_pressure_ratio_propagate` |
| `RayleighMachFromTotalTemperatureRatioPropagate` | `rayleigh_mach_from_total_temperature_ratio_propagate` |
| `RayleighTotalPressureRatioPropagate` | `rayleigh_total_pressure_ratio_propagate` |
| `RayleighTotalTemperatureRatioPropagate` | `rayleigh_total_temperature_ratio_propagate` |
| `ShockPolarPressurePropagate` | `shock_polar_pressure_propagate` |
| `ShockPolarVelocityPropagate` | `shock_polar_velocity_propagate` |
| `VibrationalGammaPropagate` | `vibrational_gamma_propagate` |
| `VibrationalIsentropicMachPropagate` | `vibrational_isentropic_mach_propagate` |
| `VibrationalIsentropicPressureRatioPropagate` | `vibrational_isentropic_pressure_ratio_propagate` |
| `VibrationalNormalShockPropagate` | `vibrational_normal_shock_propagate` |
| `IsentropicMachFromAreaRatioPropagate` | `isentropic_mach_from_area_ratio_propagate` |
| `IsentropicMachFromDensityRatioPropagate` | `isentropic_mach_from_density_ratio_propagate` |
| `NormalShockDensityRatioPropagate` | `normal_shock_density_ratio_propagate` |
| `NormalShockMachFromDensityRatioPropagate` | `normal_shock_mach_from_density_ratio_propagate` |
| `NormalShockMachFromDownstreamMachPropagate` | `normal_shock_mach_from_downstream_mach_propagate` |
| `NormalShockMachFromPressureRatioPropagate` | `normal_shock_mach_from_pressure_ratio_propagate` |
| `NormalShockMachFromTemperatureRatioPropagate` | `normal_shock_mach_from_temperature_ratio_propagate` |
| `NormalShockMachFromTotalPressureRatioPropagate` | `normal_shock_mach_from_total_pressure_ratio_propagate` |
| `NormalShockMachPropagate` | `normal_shock_mach_propagate` |
| `NormalShockPitotRatioPropagate` | `normal_shock_pitot_ratio_propagate` |
| `NormalShockPressureRatioPropagate` | `normal_shock_pressure_ratio_propagate` |
| `NormalShockTemperatureRatioPropagate` | `normal_shock_temperature_ratio_propagate` |
| `NormalShockTotalPressureRatioPropagate` | `normal_shock_total_pressure_ratio_propagate` |
| `ObliqueShockDeflectionPropagate` | `oblique_shock_deflection_propagate` |
| `ObliqueShockDownstreamMachPropagate` | `oblique_shock_downstream_mach_propagate` |
| `ObliqueShockMaxDeflectionPropagate` | `oblique_shock_max_deflection_propagate` |
| `ObliqueShockMaxDeflectionWaveAnglePropagate` | `oblique_shock_max_deflection_wave_angle_propagate` |
| `ObliqueShockSonicDeflectionPropagate` | `oblique_shock_sonic_deflection_propagate` |
| `ObliqueShockSonicWaveAnglePropagate` | `oblique_shock_sonic_wave_angle_propagate` |
| `ObliqueShockWaveAnglePropagate` | `oblique_shock_wave_angle_propagate` |

## Function details

### FannoDensityRatio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

### FannoDensityRatioPropagate

**In plain words:** Gives the same density ratio as [fanno_density_ratio](#fanno_density_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### FannoFrictionParameter

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

### FannoFrictionParameterPropagate

**In plain words:** Gives the same friction parameter as [fanno_friction_parameter](#fanno_friction_parameter) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### FannoPressureRatio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

### FannoPressureRatioPropagate

**In plain words:** Gives the same pressure ratio as [fanno_pressure_ratio](#fanno_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### FannoTemperatureRatio

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

### FannoTemperatureRatioPropagate

**In plain words:** Gives the same temperature ratio as [fanno_temperature_ratio](#fanno_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### FannoTotalPressureRatio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

### FannoTotalPressureRatioPropagate

**In plain words:** Gives the same total pressure ratio as [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### FannoVelocityRatio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

### FannoVelocityRatioPropagate

**In plain words:** Gives the same velocity ratio as [fanno_velocity_ratio](#fanno_velocity_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### FannoMachFromFrictionParameter

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

### FannoMachFromFrictionParameterPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### FannoMachFromPressureRatio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

### FannoMachFromPressureRatioPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### FannoMachFromTemperatureRatio

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

### FannoMachFromTemperatureRatioPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### FannoMachFromTotalPressureRatio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

### FannoMachFromTotalPressureRatioPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### IsentropicAreaRatio

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

### IsentropicAreaRatioPropagate

**In plain words:** Gives the same area ratio as [isentropic_area_ratio](#isentropic_area_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### IsentropicDensityRatio

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

### IsentropicDensityRatioPropagate

**In plain words:** Gives the same density ratio as [isentropic_density_ratio](#isentropic_density_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### IsentropicPressureRatio

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

### IsentropicPressureRatioPropagate

**In plain words:** Gives the same pressure ratio as [isentropic_pressure_ratio](#isentropic_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### IsentropicTemperatureRatio

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

### IsentropicTemperatureRatioPropagate

**In plain words:** Gives the same temperature ratio as [isentropic_temperature_ratio](#isentropic_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### IsentropicMachFromAreaRatio

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

### IsentropicMachFromDensityRatio

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

### IsentropicMachFromPressureRatio

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

### IsentropicMachFromPressureRatioPropagate

**In plain words:** Gives the same Mach number as [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) (isentropic mach from pressure ratio) from arrays of values and standard deviations of gamma and of the pressure ratio p0/p, with an optional correlation. The slope is not finite at ratio = 1, where the call gives an error.

### IsentropicMachFromTemperatureRatio

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

### IsentropicMachFromTemperatureRatioPropagate

**In plain words:** Gives the same Mach number as [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### NormalShockDensityRatio

**In plain words:** Tells you how much denser the gas gets across a straight shock.

### NormalShockMach

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

### NormalShockPitotRatio

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

### NormalShockPressureRatio

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

### NormalShockTemperatureRatio

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

### NormalShockTotalPressureRatio

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

### NormalShockMachFromDensityRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

### NormalShockMachFromDownstreamMach

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

### NormalShockMachFromPressureRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

### NormalShockMachFromTemperatureRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

### NormalShockMachFromTotalPressureRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

### ObliqueShockDeflection

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

### ObliqueShockDownstreamMach

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

### ObliqueShockMaxDeflection

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

### ObliqueShockMaxDeflectionWaveAngle

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

### ObliqueShockSonicDeflection

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

### ObliqueShockSonicWaveAngle

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

### ObliqueShockWaveAngle

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

### ExpansionFanMach

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

### MachAngle

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

### PrandtlMeyerAngle

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

### PrandtlMeyerMach

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

### PrandtlMeyerMaxAngle

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

### RayleighDensityRatio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

### RayleighPressureRatio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

### RayleighTemperatureRatio

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

### RayleighTotalPressureRatio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

### RayleighTotalTemperatureRatio

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

### RayleighVelocityRatio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

### RayleighMachFromPressureRatio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

### RayleighMachFromTotalPressureRatio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

### RayleighMachFromTotalTemperatureRatio

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

### ConicalShockFlowTaylorMaccollPropagate

**In plain words:** Gives the same result as [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll) (the cone angle, surface Mach number and surface pressure ratio of a conical shock) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ConicalShockMaxConeAngleTaylorMaccollPropagate

**In plain words:** Gives the same result as [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll) (the largest attached cone half angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ConicalShockWaveAngleTaylorMaccollPropagate

**In plain words:** Gives the same result as [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll) (the wave angle of a conical shock (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ExpansionFanMachPropagate

**In plain words:** Gives the same result as [expansion_fan_mach](#expansion_fan_mach) (the Mach number after an expansion turn) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### MachAnglePropagate

**In plain words:** Gives the same result as [mach_angle](#mach_angle) (the Mach angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### PrandtlMeyerAnglePropagate

**In plain words:** Gives the same result as [prandtl_meyer_angle](#prandtl_meyer_angle) (the Prandtl-Meyer angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### PrandtlMeyerMachPropagate

**In plain words:** Gives the same result as [prandtl_meyer_mach](#prandtl_meyer_mach) (the Mach number for a Prandtl-Meyer angle) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### PrandtlMeyerMaxAnglePropagate

**In plain words:** Gives the same result as [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) (the largest Prandtl-Meyer angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### RayleighDensityRatioPropagate

**In plain words:** Gives the same result as [rayleigh_density_ratio](#rayleigh_density_ratio) (the density ratio rho/rho*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### RayleighPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) (the pressure ratio p/p*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### RayleighTemperatureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_temperature_ratio](#rayleigh_temperature_ratio) (the temperature ratio T/T*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### RayleighVelocityRatioPropagate

**In plain words:** Gives the same result as [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) (the velocity ratio V/V*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### EndWallReflectedShockPressureRatioPropagate

**In plain words:** Gives the same result as [end_wall_reflected_shock_pressure_ratio](#end_wall_reflected_shock_pressure_ratio) (the pressure ratio at the closed end of a tube) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ObliqueShockRegularReflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_regular_reflection](#oblique_shock_regular_reflection) (the state after a regular reflection of an oblique shock) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### RayleighMachFromPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) (the Mach number from the pressure ratio p/p*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### RayleighMachFromTotalPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) (the Mach number from the total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### RayleighMachFromTotalTemperatureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) (the Mach number from the total temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### RayleighTotalPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) (the total pressure ratio p0/p0*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### RayleighTotalTemperatureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) (the total temperature ratio T0/T0*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ShockPolarPressurePropagate

**In plain words:** Gives the same result as [shock_polar_pressure](#shock_polar_pressure) (the deflection and the pressure ratio of the shock polar) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ShockPolarVelocityPropagate

**In plain words:** Gives the same result as [shock_polar_velocity](#shock_polar_velocity) (the two velocity values of the shock polar) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### VibrationalGammaPropagate

**In plain words:** Gives the same result as [vibrational_gamma](#vibrational_gamma) (the ratio of specific heats of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### VibrationalIsentropicMachPropagate

**In plain words:** Gives the same result as [vibrational_isentropic_mach](#vibrational_isentropic_mach) (the Mach number from the static and the total temperature of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### VibrationalIsentropicPressureRatioPropagate

**In plain words:** Gives the same result as [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio) (the isentropic pressure ratio of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### VibrationalNormalShockPropagate

**In plain words:** Gives the same result as [vibrational_normal_shock](#vibrational_normal_shock) (the three ratios across a normal shock in the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### IsentropicMachFromAreaRatioPropagate

**In plain words:** Gives the same result as [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) (isentropic mach from area ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### IsentropicMachFromDensityRatioPropagate

**In plain words:** Gives the same result as [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio) (isentropic mach from density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### NormalShockDensityRatioPropagate

**In plain words:** Gives the same result as [normal_shock_density_ratio](#normal_shock_density_ratio) (density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### NormalShockMachFromDensityRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) (normal shock mach from density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### NormalShockMachFromDownstreamMachPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) (normal shock mach from downstream mach) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### NormalShockMachFromPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) (normal shock mach from pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### NormalShockMachFromTemperatureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) (normal shock mach from temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### NormalShockMachFromTotalPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) (normal shock mach from total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### NormalShockMachPropagate

**In plain words:** Gives the same result as [normal_shock_mach](#normal_shock_mach) (downstream Mach number) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### NormalShockPitotRatioPropagate

**In plain words:** Gives the same result as [normal_shock_pitot_ratio](#normal_shock_pitot_ratio) (Pitot pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### NormalShockPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) (static pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### NormalShockTemperatureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) (temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### NormalShockTotalPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) (total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ObliqueShockDeflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_deflection](#oblique_shock_deflection) (deflection) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ObliqueShockDownstreamMachPropagate

**In plain words:** Gives the same result as [oblique_shock_downstream_mach](#oblique_shock_downstream_mach) (downstream mach) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ObliqueShockMaxDeflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_max_deflection](#oblique_shock_max_deflection) (largest attached deflection (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ObliqueShockMaxDeflectionWaveAnglePropagate

**In plain words:** Gives the same result as [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) (the wave angle of the largest attached deflection (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ObliqueShockSonicDeflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) (the deflection at which the flow behind the shock is at Mach 1 (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ObliqueShockSonicWaveAnglePropagate

**In plain words:** Gives the same result as [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) (the wave angle at which the flow behind the shock is at Mach 1 (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### ObliqueShockWaveAnglePropagate

**In plain words:** Gives the same result as [oblique_shock_wave_angle](#oblique_shock_wave_angle) (the wave angle (radians) for a deflection) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, fanno_density_ratio_ratio, fanno_density_ratio_u, fanno_friction_parameter_ratio, fanno_friction_parameter_u, fanno_pressure_ratio_ratio, fanno_pressure_ratio_u, fanno_temperature_ratio_ratio, fanno_temperature_ratio_u, fanno_total_pressure_ratio_ratio, fanno_total_pressure_ratio_u, fanno_velocity_ratio_ratio, fanno_velocity_ratio_u, fanno_mach_from_friction_parameter_ratio, fanno_mach_from_friction_parameter_u, fanno_mach_from_pressure_ratio_ratio, fanno_mach_from_pressure_ratio_u, fanno_mach_from_temperature_ratio_ratio, fanno_mach_from_temperature_ratio_u, fanno_mach_from_total_pressure_ratio_ratio, fanno_mach_from_total_pressure_ratio_u, isentropic_area_ratio_ratio, isentropic_area_ratio_u, isentropic_density_ratio_ratio, isentropic_density_ratio_u, isentropic_pressure_ratio_ratio, isentropic_pressure_ratio_u, isentropic_temperature_ratio_ratio, isentropic_temperature_ratio_u, isentropic_mach_from_density_ratio_ratio, isentropic_mach_from_pressure_ratio_ratio, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_temperature_ratio_ratio, isentropic_mach_from_temperature_ratio_u, normal_shock_density_ratio_ratio, normal_shock_mach_ratio, normal_shock_pitot_ratio_ratio, normal_shock_pressure_ratio_ratio, normal_shock_temperature_ratio_ratio, normal_shock_total_pressure_ratio_ratio, normal_shock_mach_from_density_ratio_ratio, normal_shock_mach_from_downstream_mach_ratio, normal_shock_mach_from_pressure_ratio_ratio, normal_shock_mach_from_temperature_ratio_ratio, normal_shock_mach_from_total_pressure_ratio_ratio, oblique_shock_deflection_ratio, oblique_shock_downstream_mach_ratio, oblique_shock_max_deflection_ratio, oblique_shock_max_deflection_wave_angle_ratio, oblique_shock_sonic_deflection_ratio, oblique_shock_sonic_wave_angle_ratio, expansion_fan_mach_ratio, mach_angle_ratio, prandtl_meyer_angle_ratio, prandtl_meyer_mach_ratio, prandtl_meyer_max_angle_ratio, rayleigh_density_ratio_ratio, rayleigh_pressure_ratio_ratio, rayleigh_temperature_ratio_ratio, rayleigh_total_pressure_ratio_ratio, rayleigh_total_temperature_ratio_ratio, rayleigh_velocity_ratio_ratio, rayleigh_mach_from_pressure_ratio_ratio, rayleigh_mach_from_total_pressure_ratio_ratio, rayleigh_mach_from_total_temperature_ratio_ratio, conical_shock_flow_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_u, expansion_fan_mach_u, mach_angle_u, prandtl_meyer_angle_u, prandtl_meyer_mach_u, prandtl_meyer_max_angle_u, rayleigh_density_ratio_u, rayleigh_pressure_ratio_u, rayleigh_temperature_ratio_u, rayleigh_velocity_ratio_u, end_wall_reflected_shock_pressure_ratio_u, oblique_shock_regular_reflection_u, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_total_pressure_ratio_u, rayleigh_total_temperature_ratio_u, shock_polar_pressure_u, shock_polar_velocity_u, vibrational_gamma_u, vibrational_isentropic_mach_u, vibrational_isentropic_pressure_ratio_u, vibrational_normal_shock_u, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_u, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_u, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_u, oblique_shock_max_deflection_wave_angle_u, oblique_shock_sonic_deflection_u, oblique_shock_sonic_wave_angle_u, oblique_shock_wave_angle_u

<!-- END FUNCTION TABLE -->

## Release notes

Build and install from this checkout with the steps above when the registry does not have this version.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

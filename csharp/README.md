# RiceMath.FluidCompressible, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#vb)

This library calculates high-speed gas flow. It handles one-dimensional perfect-gas flow with a constant ratio of specific heats, `gamma`. It covers nozzles, normal and oblique shocks, expansion fans, Fanno flow and Rayleigh flow.

The assembly is `RiceMath.FluidCompressible` for `net10.0`. It uses source-generated P/Invoke (`LibraryImport`) over the ricemath C library. It needs no third-party package. All functions are static methods of `RiceMath.FluidCompressible.Compressible`.

## Install

Until then, build it from the source. You need the .NET 10 SDK and Rust. Run these commands from the repository root:

```text
cargo build --release -p ricemath-fluid-compressible-capi
dotnet build csharp/src/RiceMath.FluidCompressible.csproj -c Release
dotnet add reference csharp/src/RiceMath.FluidCompressible.csproj
export RICEMATH_FLUID_COMPRESSIBLE_LIB="$PWD/target/release/libricemath_fluid_compressible_capi.so"
```

Run `dotnet add reference` in the folder of your own project. Give the path of the project file in this repository. On macOS the file is a `.dylib`. On Windows the file is `ricemath_fluid_compressible_capi.dll`.

When the package is on NuGet, this command installs it. The package holds the C library for each platform, so you install no library:

```text
dotnet add package RiceMath.FluidCompressible
```

The package name is `RiceMath.FluidCompressible`. The assembly has no package dependency. The package targets `net10.0` and holds the C library in `runtimes/<rid>/native/` for these platforms:

| Runtime identifier | Platform |
| --- | --- |
| `linux-x64` | Linux, x86-64 |
| `linux-arm64` | Linux, ARM64 |
| `osx-x64` | macOS, Intel |
| `osx-arm64` | macOS, Apple silicon |
| `win-x64` | Windows, x86-64 |

The package has no library for `win-arm64`: the release workflows do not build that platform. On it, build the C library yourself and set the environment variable `RICEMATH_FLUID_COMPRESSIBLE_LIB` to its full path.

The loader tries these places in order. A missing file falls through to the next:

1. The file named by the environment variable `RICEMATH_FLUID_COMPRESSIBLE_LIB`.
2. The library of the package, in `runtimes/<rid>/native/` or next to the assembly.
3. The system library search path.

The file name is `libricemath_fluid_compressible_capi.so` on Linux, `libricemath_fluid_compressible_capi.dylib` on macOS and `ricemath_fluid_compressible_capi.dll` on Windows. If none works, the `DllNotFoundException` message names the variable and the file name.

## Complete example

Save this as `Program.cs`:

```csharp
using RiceMath.FluidCompressible;

Console.WriteLine(Compressible.IsentropicTemperatureRatio(1.4, 0.0));
Console.WriteLine(Compressible.IsentropicTemperatureRatio(1.4, 2.0));
Console.WriteLine(Compressible.NormalShockPressureRatio(1.4, 2.0));
```

Output:

```text
1
1.8
4.5
```

### Example in F#

```fsharp
open RiceMath.FluidCompressible

printfn "%g" (Compressible.IsentropicTemperatureRatio(1.4, 2.0))
```

### Example in Visual Basic

```vb
Imports RiceMath.FluidCompressible

Module Example
    Sub Main()
        Console.WriteLine(Compressible.IsentropicTemperatureRatio(1.4, 2.0))
    End Sub
End Module
```

Both print `1.8`.

## Read an error

Every compute method returns a value or throws `FluidCompressibleException`. A method never returns a numeric status. This example calls a method with `gamma` of 1, which is not allowed:

```csharp
using RiceMath.FluidCompressible;

try
{
    Compressible.IsentropicTemperatureRatio(1.0, 2.0);
}
catch (FluidCompressibleException error)
{
    Console.WriteLine($"{error.Kind} {error.Field} {error.Position}");
}
```

Output:

```text
InvalidInput gamma 0
```

`Kind` is the enum `ErrorKind`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`. `Field` names the input and `Reason` explains the failure. `Position` is the zero-based C argument position, or -1 if absent. `Message` includes the kind, the reason and the field.

The exception copies every field of the native detail. `Code` is the encoded code for diagnostics. `Set` is the validity mask: bit 1 marks `Expected`, bit 2 marks `Found`, bit 4 marks `Index`, bit 8 marks `ExpectedValue` and bit 16 marks `FoundValue`. Read those values only when their bit is set. A rejected input does not stop the process, and later calls work.

## Inputs and results

`gamma` is finite and greater than 1; air is about 1.4. Mach numbers and all ratios have no unit. All angles are in radians. A star (`*`) means the sonic state of the same flow. A zero index means stagnation, the state at rest. The friction parameter uses the Fanning factor, one quarter of the Darcy factor.

Each compute function has two overloads: `double` arguments return `double`; `float` arguments return `float`. A `regime` or `branch` argument is an `int`. Choose `Compressible.Subsonic` or `Compressible.Supersonic` for a regime, and `Compressible.Weak` or `Compressible.Strong` for a shock branch. An invalid code throws an exception. The caller chooses the branch.

Calls can run on many threads. The library keeps no state between calls.

### IsentropicTemperatureRatio

`IsentropicTemperatureRatio(double gamma, double mach)` → `double`.

`IsentropicTemperatureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T0/T, the stagnation temperature over the local temperature (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### IsentropicPressureRatio

`IsentropicPressureRatio(double gamma, double mach)` → `double`.

`IsentropicPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p0/p, the stagnation pressure over the local pressure (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### IsentropicDensityRatio

`IsentropicDensityRatio(double gamma, double mach)` → `double`.

`IsentropicDensityRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio rho0/rho, the stagnation density over the local density (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### IsentropicAreaRatio

`IsentropicAreaRatio(double gamma, double mach)` → `double`.

`IsentropicAreaRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio A/A*, the flow area over the throat area (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### IsentropicMachFromTemperatureRatio

`IsentropicMachFromTemperatureRatio(double gamma, double ratio)` → `double`.

`IsentropicMachFromTemperatureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T0/T, the stagnation temperature over the local temperature. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio below 1 gives `ErrorKind.NoValue`.

**Method:** Inverts the closed formula of the temperature ratio.


### IsentropicMachFromPressureRatio

`IsentropicMachFromPressureRatio(double gamma, double ratio)` → `double`.

`IsentropicMachFromPressureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p, the stagnation pressure over the local pressure. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio below 1 gives `ErrorKind.NoValue`.

**Method:** Inverts the closed formula of the pressure ratio.


### IsentropicMachFromDensityRatio

`IsentropicMachFromDensityRatio(double gamma, double ratio)` → `double`.

`IsentropicMachFromDensityRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): rho0/rho, the stagnation density over the local density. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio below 1 gives `ErrorKind.NoValue`.

**Method:** Inverts the closed formula of the density ratio.


### IsentropicMachFromAreaRatio

`IsentropicMachFromAreaRatio(double gamma, double ratio, int regime)` → `double`.

`IsentropicMachFromAreaRatio(float gamma, float ratio, int regime)` → `float`.

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): A/A*, the flow area over the throat area. It is finite and at least 1.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio below 1 gives `ErrorKind.NoValue`.
- The solver does not finish (`ErrorKind.NoConvergence`).

**Method:** Finds the root of the area ratio formula with a bracketing solver on the chosen branch.


### NormalShockMach

`NormalShockMach(double gamma, double mach)` → `double`.

`NormalShockMach(float gamma, float mach)` → `float`.

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio the Mach number after the shock (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number before the shock and gamma.


### NormalShockPressureRatio

`NormalShockPressureRatio(double gamma, double mach)` → `double`.

`NormalShockPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p2/p1, the pressure after the shock over the pressure before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number before the shock and gamma.


### NormalShockDensityRatio

`NormalShockDensityRatio(double gamma, double mach)` → `double`.

`NormalShockDensityRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much denser the gas gets across a straight shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio rho2/rho1, the density after the shock over the density before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number before the shock and gamma.


### NormalShockTemperatureRatio

`NormalShockTemperatureRatio(double gamma, double mach)` → `double`.

`NormalShockTemperatureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio T2/T1, the temperature after the shock over the temperature before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula, the pressure ratio divided by the density ratio.


### NormalShockTotalPressureRatio

`NormalShockTotalPressureRatio(double gamma, double mach)` → `double`.

`NormalShockTotalPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number before the shock and gamma. A very small result becomes zero.


### NormalShockPitotRatio

`NormalShockPitotRatio(double gamma, double mach)` → `double`.

`NormalShockPitotRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number before the shock and gamma.


### ObliqueShockDeflection

`ObliqueShockDeflection(double gamma, double mach, double beta)` → `double`.

`ObliqueShockDeflection(float gamma, float mach, float beta)` → `float`.

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** The flow turning angle (radian).

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`).
- The shock angle is below the Mach angle, so no shock exists (`ErrorKind.NoValue`).

**Method:** Closed formula that links the shock angle, the Mach number and the turning angle.


### ObliqueShockDownstreamMach

`ObliqueShockDownstreamMach(double gamma, double mach, double beta)` → `double`.

`ObliqueShockDownstreamMach(float gamma, float mach, float beta)` → `float`.

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** The Mach number after the shock (no unit).

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`).
- The shock angle is below the Mach angle, so no shock exists (`ErrorKind.NoValue`).

**Method:** Closed formula from the part of the Mach number normal to the shock and the turning angle.


### ObliqueShockMaxDeflection

`ObliqueShockMaxDeflection(double gamma, double mach)` → `double`.

`ObliqueShockMaxDeflection(float gamma, float mach)` → `float`.

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The largest turning angle (radian).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula for the maximum of the turning angle.


### ObliqueShockMaxDeflectionWaveAngle

`ObliqueShockMaxDeflectionWaveAngle(double gamma, double mach)` → `double`.

`ObliqueShockMaxDeflectionWaveAngle(float gamma, float mach)` → `float`.

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The shock angle (radian) at the largest turn.

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula for the shock angle at the maximum turn.


### ObliqueShockSonicWaveAngle

`ObliqueShockSonicWaveAngle(double gamma, double mach)` → `double`.

`ObliqueShockSonicWaveAngle(float gamma, float mach)` → `float`.

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The shock angle (radian) at which the Mach number after the shock is 1.

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula for the shock angle where the Mach number after the shock is 1.


### ObliqueShockSonicDeflection

`ObliqueShockSonicDeflection(double gamma, double mach)` → `double`.

`ObliqueShockSonicDeflection(float gamma, float mach)` → `float`.

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The turning angle (radian) at which the Mach number after the shock is 1.

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula for the turning angle where the Mach number after the shock is 1.


### PrandtlMeyerAngle

`PrandtlMeyerAngle(double gamma, double mach)` → `double`.

`PrandtlMeyerAngle(float gamma, float mach)` → `float`.

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The Prandtl-Meyer angle (radian). It is 0 at Mach 1.

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### PrandtlMeyerMaxAngle

`PrandtlMeyerMaxAngle(double gamma)` → `double`.

`PrandtlMeyerMaxAngle(float gamma)` → `float`.

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.

**Result:** The limit angle (radian).

**It fails when:**
- `gamma` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is not finite (`ErrorKind.NoValue`).

**Method:** Closed formula of gamma: the angle at infinite Mach number.


### PrandtlMeyerMach

`PrandtlMeyerMach(double gamma, double nu)` → `double`.

`PrandtlMeyerMach(float gamma, float nu)` → `float`.

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `nu` (radian): the Prandtl-Meyer angle. It is finite, at least 0 and below the limit angle.

**Result:** The Mach number (no unit), at least 1.

**It fails when:**
- `gamma` or `nu` is outside its allowed range (`ErrorKind.InvalidInput`).
- `nu` is at or above the limit angle (`ErrorKind.NoValue`).
- The solver does not finish (`ErrorKind.NoConvergence`).

**Method:** Finds the root of the Prandtl-Meyer formula with a bracketing solver.


### ExpansionFanMach

`ExpansionFanMach(double gamma, double mach, double turn)` → `double`.

`ExpansionFanMach(float gamma, float mach, float turn)` → `float`.

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the Mach number before the corner. It is finite and at least 1.
- `turn` (radian): the angle of the corner. It is finite and at least 0.

**Result:** The Mach number after the corner (no unit).

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`).
- The sum of the Prandtl-Meyer angle and the turn reaches the limit angle (`ErrorKind.NoValue`).
- The solver does not finish (`ErrorKind.NoConvergence`).

**Method:** Adds the turn to the Prandtl-Meyer angle, then inverts the formula.


### MachAngle

`MachAngle(double mach)` → `double`.

`MachAngle(float mach)` → `float`.

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

**Inputs:**
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The Mach angle (radian). It is pi / 2 at Mach 1.

**It fails when:**
- `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is not finite (`ErrorKind.NoValue`).

**Method:** The arcsine of one over the Mach number.


### FannoTemperatureRatio

`FannoTemperatureRatio(double gamma, double mach)` → `double`.

`FannoTemperatureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### FannoPressureRatio

`FannoPressureRatio(double gamma, double mach)` → `double`.

`FannoPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### FannoDensityRatio

`FannoDensityRatio(double gamma, double mach)` → `double`.

`FannoDensityRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### FannoVelocityRatio

`FannoVelocityRatio(double gamma, double mach)` → `double`.

`FannoVelocityRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### FannoTotalPressureRatio

`FannoTotalPressureRatio(double gamma, double mach)` → `double`.

`FannoTotalPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### FannoFrictionParameter

`FannoFrictionParameter(double gamma, double mach)` → `double`.

`FannoFrictionParameter(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### RayleighPressureRatio

`RayleighPressureRatio(double gamma, double mach)` → `double`.

`RayleighPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### RayleighTemperatureRatio

`RayleighTemperatureRatio(double gamma, double mach)` → `double`.

`RayleighTemperatureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### RayleighDensityRatio

`RayleighDensityRatio(double gamma, double mach)` → `double`.

`RayleighDensityRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### RayleighVelocityRatio

`RayleighVelocityRatio(double gamma, double mach)` → `double`.

`RayleighVelocityRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### RayleighTotalTemperatureRatio

`RayleighTotalTemperatureRatio(double gamma, double mach)` → `double`.

`RayleighTotalTemperatureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### RayleighTotalPressureRatio

`RayleighTotalPressureRatio(double gamma, double mach)` → `double`.

`RayleighTotalPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`ErrorKind.InvalidInput`).
- The result is too large for the number type (`ErrorKind.NoValue`).

**Method:** Closed formula of the Mach number and gamma.


### NormalShockMachFromPressureRatio

`NormalShockMachFromPressureRatio(double gamma, double ratio)` → `double`.

`NormalShockMachFromPressureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p2/p1, the pressure after the shock over that before it. It is finite and at least 1.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio below 1 gives `ErrorKind.NoValue`.

**Method:** Inverts the closed formula of the pressure ratio.


### NormalShockMachFromDensityRatio

`NormalShockMachFromDensityRatio(double gamma, double ratio)` → `double`.

`NormalShockMachFromDensityRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): rho2/rho1, the density after the shock over that before it. It is finite, at least 1 and below (gamma + 1) / (gamma - 1).

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio outside the range gives `ErrorKind.NoValue`.

**Method:** Inverts the closed formula of the density ratio.


### NormalShockMachFromTemperatureRatio

`NormalShockMachFromTemperatureRatio(double gamma, double ratio)` → `double`.

`NormalShockMachFromTemperatureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T2/T1, the temperature after the shock over that before it (absolute temperatures). It is finite and at least 1.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio below 1 gives `ErrorKind.NoValue`.

**Method:** Inverts the closed formula of the temperature ratio.


### NormalShockMachFromTotalPressureRatio

`NormalShockMachFromTotalPressureRatio(double gamma, double ratio)` → `double`.

`NormalShockMachFromTotalPressureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p02/p01, the stagnation pressure after the shock over that before it. It is finite, above 0 and at most 1.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio of 0 or above 1 gives `ErrorKind.NoValue`.
- The solver does not finish (`ErrorKind.NoConvergence`).

**Method:** Finds the root of the total pressure ratio formula with a bracketing solver.


### NormalShockMachFromDownstreamMach

`NormalShockMachFromDownstreamMach(double gamma, double mach2)` → `double`.

`NormalShockMachFromDownstreamMach(float gamma, float mach2)` → `float`.

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach2` (no unit): the Mach number after the shock. It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `mach2` is outside its allowed range (`ErrorKind.InvalidInput`). A `mach2` outside the interval gives `ErrorKind.NoValue`.

**Method:** Inverts the closed formula of the downstream Mach number.


### FannoMachFromTemperatureRatio

`FannoMachFromTemperatureRatio(double gamma, double ratio)` → `double`.

`FannoMachFromTemperatureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T/T*, the temperature over that at Mach 1. It is finite, above 0 and below (gamma + 1) / 2.

**Result:** The Mach number (no unit).

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio of 0 or above (gamma + 1) / 2 gives `ErrorKind.NoValue`.

**Method:** Inverts the closed formula of the temperature ratio.


### FannoMachFromPressureRatio

`FannoMachFromPressureRatio(double gamma, double ratio)` → `double`.

`FannoMachFromPressureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite and above 0.

**Result:** The Mach number (no unit).

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio of 0 gives `ErrorKind.NoValue`.

**Method:** Inverts the closed formula of the pressure ratio.


### RayleighMachFromPressureRatio

`RayleighMachFromPressureRatio(double gamma, double ratio)` → `double`.

`RayleighMachFromPressureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite, above 0 and below gamma + 1.

**Result:** The Mach number (no unit).

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio of 0 or at least gamma + 1 gives `ErrorKind.NoValue`.

**Method:** Inverts the closed formula of the pressure ratio.


### FannoMachFromFrictionParameter

`FannoMachFromFrictionParameter(double gamma, double value, int regime)` → `double`.

`FannoMachFromFrictionParameter(float gamma, float value, int regime)` → `float`.

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `value` (no unit): the friction parameter. It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or the input value is outside its allowed range (`ErrorKind.InvalidInput`). A supersonic value at or above the limit gives `ErrorKind.NoValue`.
- The solver does not finish (`ErrorKind.NoConvergence`).

**Method:** Finds the root of the friction parameter formula with a bracketing solver.


### FannoMachFromTotalPressureRatio

`FannoMachFromTotalPressureRatio(double gamma, double ratio, int regime)` → `double`.

`FannoMachFromTotalPressureRatio(float gamma, float ratio, int regime)` → `float`.

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 1.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio below 1 gives `ErrorKind.NoValue`.
- The solver does not finish (`ErrorKind.NoConvergence`).

**Method:** Finds the root of the total pressure formula with a bracketing solver.


### RayleighMachFromTotalTemperatureRatio

`RayleighMachFromTotalTemperatureRatio(double gamma, double ratio, int regime)` → `double`.

`RayleighMachFromTotalTemperatureRatio(float gamma, float ratio, int regime)` → `float`.

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T0/T0*, the stagnation temperature over that at Mach 1. It is finite and at least 0. The branch gives the upper limit.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio outside the range of the branch gives `ErrorKind.NoValue`.
- The solver does not finish (`ErrorKind.NoConvergence`).

**Method:** Finds the root of the total temperature formula with a bracketing solver.


### RayleighMachFromTotalPressureRatio

`RayleighMachFromTotalPressureRatio(double gamma, double ratio, int regime)` → `double`.

`RayleighMachFromTotalPressureRatio(float gamma, float ratio, int regime)` → `float`.

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 0. The branch gives the range.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`ErrorKind.InvalidInput`). A ratio outside the range of the branch gives `ErrorKind.NoValue`.
- The solver does not finish (`ErrorKind.NoConvergence`).

**Method:** Finds the root of the total pressure formula with a bracketing solver.


### ObliqueShockWaveAngle

`ObliqueShockWaveAngle(double gamma, double mach, double theta, int branch)` → `double`.

`ObliqueShockWaveAngle(float gamma, float mach, float theta, int branch)` → `float`.

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `theta` (radian): the angle by which the flow turns. It is finite and at least 0.
- `branch` (`ShockBranch::Weak` or `ShockBranch::Strong`): which of the two possible shocks you want. The weak shock is the usual one.

**Result:** The shock angle (radian) of the branch that you chose.

**It fails when:**
- `gamma`, `mach` or `theta` is outside its allowed range (`ErrorKind.InvalidInput`).
- `theta` is above the largest turn, so the shock is detached (`ErrorKind.NoValue`).
- The solver does not finish (`ErrorKind.NoConvergence`).

**Method:** Finds the root of the turn formula with a bracketing solver on the chosen branch.


## Pipe flow and shock functions

Each function below has a `double` method and a `float` method. A function with more than one result returns an array of numbers in the order that the result line gives. A flag such as `choked` is `1` or `0`. The C library has no uncertain form for the pipe flow functions. The X28 functions have an uncertain form (see "Measured inputs and uncertainty"; the `_u` and `_propagate` names in the list at the end of this page follow the convention of the other pages).

### ConicalShockFlowTaylorMaccoll

`ConicalShockFlowTaylorMaccoll(double gamma, double mach, double beta)` → `double[]`.

`ConicalShockFlowTaylorMaccoll(float gamma, float mach, float beta)` → `float[]`.

**In plain words:** Tells you the cone shape and surface flow that fit a known shock angle around a sharp cone pointed into the flow.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.
- `beta` (radian): the shock wave angle.

**Result:** An array of 3 numbers: cone angle (radian), surface Mach number, pressure ratio p_cone/p1.

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.
- No value exists, or the solver does not finish (`ErrorKind.NoValue`, `ErrorKind.NoConvergence`).

### ConicalShockMaxConeAngleTaylorMaccoll

`ConicalShockMaxConeAngleTaylorMaccoll(double gamma, double mach)` → `double`.

`ConicalShockMaxConeAngleTaylorMaccoll(float gamma, float mach)` → `float`.

**In plain words:** Tells you the widest sharp cone whose shock can remain attached at the given speed.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.

**Result:** Largest cone angle (radian) with an attached shock.

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.
- No value exists, or the solver does not finish (`ErrorKind.NoValue`, `ErrorKind.NoConvergence`).

### ConicalShockWaveAngleTaylorMaccoll

`ConicalShockWaveAngleTaylorMaccoll(double gamma, double mach, double theta, int branch)` → `double`.

`ConicalShockWaveAngleTaylorMaccoll(float gamma, float mach, float theta, int branch)` → `float`.

**In plain words:** Tells you the shock angle that a sharp cone of a known angle makes.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.
- `theta` (radian): the cone angle.
- `branch` (code): which of the two possible shocks you want (`WEAK` or `STRONG`).

**Result:** Shock wave angle (radian).

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.
- No value exists, or the solver does not finish (`ErrorKind.NoValue`, `ErrorKind.NoConvergence`).

### ShockPolarVelocity

`ShockPolarVelocity(double gamma, double mach, double beta)` → `double[]`.

`ShockPolarVelocity(float gamma, float mach, float beta)` → `float[]`.

**In plain words:** Tells you the speed components of the flow behind an oblique shock of a known angle.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.
- `beta` (radian): the shock wave angle.

**Result:** An array of 2 numbers: u/V1, v/V1.

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.
- No value exists, or the solver does not finish (`ErrorKind.NoValue`, `ErrorKind.NoConvergence`).

### ShockPolarPressure

`ShockPolarPressure(double gamma, double mach, double beta)` → `double[]`.

`ShockPolarPressure(float gamma, float mach, float beta)` → `float[]`.

**In plain words:** Tells you the flow turn and pressure rise of an oblique shock of a known angle.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.
- `beta` (radian): the shock wave angle.

**Result:** An array of 2 numbers: deflection (radian), pressure ratio p2/p1.

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.
- No value exists, or the solver does not finish (`ErrorKind.NoValue`, `ErrorKind.NoConvergence`).

### ObliqueShockRegularReflection

`ObliqueShockRegularReflection(double gamma, double mach, double beta, int branch)` → `double[]`.

`ObliqueShockRegularReflection(float gamma, float mach, float beta, int branch)` → `float[]`.

**In plain words:** Tells you the flow after an oblique shock hits a wall and reflects.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.
- `beta` (radian): the shock wave angle.
- `branch` (code): which of the two possible shocks you want (`WEAK` or `STRONG`).

**Result:** An array of 6 numbers: deflection (radian), intermediate Mach number, reflected wave angle (radian), wall angle (radian), downstream Mach number, pressure ratio p3/p1.

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.
- No value exists, or the solver does not finish (`ErrorKind.NoValue`, `ErrorKind.NoConvergence`).

### EndWallReflectedShockPressureRatio

`EndWallReflectedShockPressureRatio(double gamma, double mach)` → `double`.

`EndWallReflectedShockPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much the pressure rises when a shock reflects from a closed end.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.

**Result:** Pressure ratio of the shock after it reflects from a closed end.

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.
- No value exists, or the solver does not finish (`ErrorKind.NoValue`, `ErrorKind.NoConvergence`).

### VibrationalGamma

`VibrationalGamma(double gamma, double thetaV, double temperature)` → `double`.

`VibrationalGamma(float gamma, float thetaV, float temperature)` → `float`.

**In plain words:** Tells you the ratio of specific heats of a gas whose molecules vibrate.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `thetaV` (K): the vibrational temperature of the gas.
- `temperature` (K): the temperature.

**Result:** Ratio of specific heats of the vibrating gas.

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.
- No value exists, or the solver does not finish (`ErrorKind.NoValue`, `ErrorKind.NoConvergence`).

### VibrationalIsentropicMach

`VibrationalIsentropicMach(double gamma, double thetaV, double totalTemperature, double temperature)` → `double`.

`VibrationalIsentropicMach(float gamma, float thetaV, float totalTemperature, float temperature)` → `float`.

**In plain words:** Tells you the Mach number of a vibrating gas in a smooth flow.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `thetaV` (K): the vibrational temperature of the gas.
- `totalTemperature` (K): the total temperature.
- `temperature` (K): the temperature.

**Result:** Mach number of the vibrating gas.

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.
- No value exists, or the solver does not finish (`ErrorKind.NoValue`, `ErrorKind.NoConvergence`).

### VibrationalIsentropicPressureRatio

`VibrationalIsentropicPressureRatio(double gamma, double thetaV, double totalTemperature, double temperature)` → `double`.

`VibrationalIsentropicPressureRatio(float gamma, float thetaV, float totalTemperature, float temperature)` → `float`.

**In plain words:** Tells you the pressure ratio of a vibrating gas in a smooth flow.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `thetaV` (K): the vibrational temperature of the gas.
- `totalTemperature` (K): the total temperature.
- `temperature` (K): the temperature.

**Result:** Pressure ratio of the vibrating gas.

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.
- No value exists, or the solver does not finish (`ErrorKind.NoValue`, `ErrorKind.NoConvergence`).

### VibrationalNormalShock

`VibrationalNormalShock(double gamma, double thetaV, double mach, double temperature)` → `double[]`.

`VibrationalNormalShock(float gamma, float thetaV, float mach, float temperature)` → `float[]`.

**In plain words:** Tells you the jump over a normal shock in a vibrating gas.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `thetaV` (K): the vibrational temperature of the gas.
- `mach` (no unit): the flow speed divided by the speed of sound.
- `temperature` (K): the temperature.

**Result:** An array of 3 numbers: pressure ratio, density ratio, temperature ratio.

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.
- No value exists, or the solver does not finish (`ErrorKind.NoValue`, `ErrorKind.NoConvergence`).

### IsothermalChokePressureRatio

`IsothermalChokePressureRatio(double loss)` → `double`.

`IsothermalChokePressureRatio(float loss)` → `float`.

**In plain words:** Tells you how far the pressure can fall along a long pipe at constant temperature before the flow reaches its maximum.

**Inputs:**
- `loss` (no unit): the friction loss number f L / D. It is finite and at least 0.

**Result:** Ratio p1 / p2* (no unit).

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.

### IsothermalMassFlux

`IsothermalMassFlux(double p1, double p2, double temperature, double gasConstant, double frictionFactor, double length, double diameter)` → `double[]`.

`IsothermalMassFlux(float p1, float p2, float temperature, float gasConstant, float frictionFactor, float length, float diameter)` → `float[]`.

**In plain words:** Tells you how much gas per area flows through a long pipe at constant temperature when you know the pressure at both ends.

**Inputs:**
- `p1` (Pa): the inlet pressure.
- `p2` (Pa): the outlet pressure.
- `temperature` (K): the temperature.
- `gasConstant` (J/(kg K)): the gas constant of the gas.
- `frictionFactor` (no unit): the Darcy friction factor.
- `length` (m): the pipe length.
- `diameter` (m): the pipe inner diameter.

**Result:** An array of 3 numbers: mass flux (kg/(m^2 s)), outlet pressure (Pa), choked (1.0 or 0.0).

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.

### IsothermalOutletPressure

`IsothermalOutletPressure(double p1, double massFlux, double temperature, double gasConstant, double frictionFactor, double length, double diameter)` → `double`.

`IsothermalOutletPressure(float p1, float massFlux, float temperature, float gasConstant, float frictionFactor, float length, float diameter)` → `float`.

**In plain words:** Tells you the pressure at the end of a long pipe at constant temperature.

**Inputs:**
- `p1` (Pa): the inlet pressure.
- `massFlux` (kg/(m^2 s)): the mass flow for each unit of pipe area.
- `temperature` (K): the temperature.
- `gasConstant` (J/(kg K)): the gas constant of the gas.
- `frictionFactor` (no unit): the Darcy friction factor.
- `length` (m): the pipe length.
- `diameter` (m): the pipe inner diameter.

**Result:** Outlet pressure (Pa).

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.

### IsothermalInletPressure

`IsothermalInletPressure(double p2, double massFlux, double temperature, double gasConstant, double frictionFactor, double length, double diameter)` → `double`.

`IsothermalInletPressure(float p2, float massFlux, float temperature, float gasConstant, float frictionFactor, float length, float diameter)` → `float`.

**In plain words:** Tells you the pressure at the start of a long pipe at constant temperature.

**Inputs:**
- `p2` (Pa): the outlet pressure.
- `massFlux` (kg/(m^2 s)): the mass flow for each unit of pipe area.
- `temperature` (K): the temperature.
- `gasConstant` (J/(kg K)): the gas constant of the gas.
- `frictionFactor` (no unit): the Darcy friction factor.
- `length` (m): the pipe length.
- `diameter` (m): the pipe inner diameter.

**Result:** Inlet pressure (Pa).

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.

### AdiabaticMassFlux

`AdiabaticMassFlux(double gamma, double p1, double t1, double p2, double gasConstant, double loss)` → `double[]`.

`AdiabaticMassFlux(float gamma, float p1, float t1, float p2, float gasConstant, float loss)` → `float[]`.

**In plain words:** Tells you how much gas per area flows through a pipe with friction and no heat exchange.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `p1` (Pa): the inlet pressure.
- `t1` (K): the inlet temperature.
- `p2` (Pa): the outlet pressure.
- `gasConstant` (J/(kg K)): the gas constant of the gas.
- `loss` (no unit): the friction loss number f L / D. It is finite and at least 0.

**Result:** An array of 6 numbers: mass flux (kg/(m^2 s)), Mach 1, Mach 2, outlet temperature (K), outlet pressure (Pa), choked (1.0 or 0.0).

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.

### VolumetricFlowAtReference

`VolumetricFlowAtReference(double massFlow, double gasConstant, double referencePressure, double referenceTemperature)` → `double`.

`VolumetricFlowAtReference(float massFlow, float gasConstant, float referencePressure, float referenceTemperature)` → `float`.

**In plain words:** Tells you the volume of a gas flow at a chosen reference pressure and temperature.

**Inputs:**
- `massFlow` (kg/s): the mass flow.
- `gasConstant` (J/(kg K)): the gas constant of the gas.
- `referencePressure` (Pa): the pressure of the reference state.
- `referenceTemperature` (K): the temperature of the reference state.

**Result:** Volume flow (m^3/s) at the reference state.

**It fails when:**
- An input is outside its allowed range (`ErrorKind.InvalidInput`). Correct the input and call again.

## Native utility methods

### ErrorKind

`ErrorKind(int code)` returns the `ErrorKind` of an encoded C status. This is for reading C diagnostic codes; compute methods already throw typed exceptions.

### ErrorKindName

`ErrorKindName(int code)` returns the C error-kind name as a `string`.

### StatusName

`StatusName(int status)` returns the C status name as a `string`.

### Version

`Version()` returns the loaded C library version as a `string`.

## API boundary

Every function declared in `capi/include/ricemath_fluid_compressible.h` is callable from C#. There are no exceptions to that rule. The header declares no slice, callback or struct-result function, so no `ReadOnlySpan`, delegate or `record struct` adapter is needed.

## Measured inputs and uncertainty

The 11 X28 functions (conical shock, shock polar, regular reflection, end wall reflected shock, vibrational gas) have an uncertain form. Each has a method with one `Measured` argument per real input, in plain-call order (a branch code stays a plain `int`), and a method ending in `Propagate(double[] values, double[] stdDevs, double[,]? correlation)` (the code follows the matrix). A null matrix is the identity. Both call the C `_propagate` function; `tools/capi/gen_csharp_uncertain_x28.py` writes them.

A function with one result returns an `Uncertain`. A function with several results returns an `Uncertain[]` in the order of the plain result array. An `Uncertain` has `Value`, `StdDev`, `Gradient`, `Warnings` and `IsAvailable`. The C library finds the gradient of these functions by finite differences, so a result agrees with the reference to about 5 digits. An invalid input throws `FluidCompressibleException`. An array of the wrong length throws `ArgumentException`.

```csharp
Uncertain[] flow = Compressible.ShockPolarVelocity(new Measured(1.4, 0.01), new Measured(2.0, 0.05), Measured.Exact(0.7));
double u = flow[0].Value;
double uDeviation = flow[0].StdDev;
```

The other functions have no uncertain form in C# yet; the line below names them.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, conical_shock_flow_taylor_maccoll, conical_shock_max_cone_angle_taylor_maccoll, conical_shock_wave_angle_taylor_maccoll, shock_polar_velocity, shock_polar_pressure, oblique_shock_regular_reflection, end_wall_reflected_shock_pressure_ratio, vibrational_gamma, vibrational_isentropic_mach, vibrational_isentropic_pressure_ratio, vibrational_normal_shock, isentropic_temperature_ratio_u, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_u, isentropic_pressure_ratio_propagate, isentropic_density_ratio_u, isentropic_density_ratio_propagate, isentropic_area_ratio_u, isentropic_area_ratio_propagate, fanno_temperature_ratio_u, fanno_temperature_ratio_propagate, fanno_pressure_ratio_u, fanno_pressure_ratio_propagate, fanno_density_ratio_u, fanno_density_ratio_propagate, fanno_velocity_ratio_u, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_u, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_u, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_u, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_u, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_u, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_u, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_u, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_propagate, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate, normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_propagate, oblique_shock_deflection_u, oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u, rayleigh_pressure_ratio_u, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_u, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_u, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_u, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_u, prandtl_meyer_mach_propagate, expansion_fan_mach_u, expansion_fan_mach_propagate, mach_angle_u, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_u, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_u, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_u, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_u, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_u, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_u, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate, isothermal_choke_pressure_ratio, isothermal_mass_flux, isothermal_outlet_pressure, isothermal_inlet_pressure, adiabatic_mass_flux, volumetric_flow_at_reference

The X28 header (`ricemath_fluid_compressible_x28.h`) and the pipe flow header (`ricemath_fluid_compressible_pipe_flow.h`) are also covered: each plain function has a C# method for `double` and for `float`. `PipeFlowX28Tests` reads both headers and fails when a plain function has no method.

The Rust-only batch kernels have no exports in the C header.

## Release notes

- Initial C# API: source-generated P/Invoke calls for all 50 perfect-gas functions in `double` and `float` precision. Typed native errors and an ordered native-library loader.

For the source, see https://github.com/ricemath/ricemath-fluid-compressible/tree/main/csharp .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

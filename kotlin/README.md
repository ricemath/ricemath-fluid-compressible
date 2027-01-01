# fluidcompressible, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/vb/README.md)

This library calculates high-speed gas flow. It handles one-dimensional perfect-gas flow with a constant ratio of specific heats, `gamma`. It covers nozzles, normal and oblique shocks, expansion fans, Fanno flow and Rayleigh flow, and pipe and compression functions.

The Kotlin package is `com.ricemath.fluidcompressible.kotlin`. It is a thin layer over the Java classes of this library. It adds named and default arguments and results with field names. It makes no calculation and no native call itself. It works on the desktop and server JVM with Java 22 or later. It does not work on Android.

## Install

Build it from the source folder. You need JDK 22 or newer, Rust and `kotlinc`. Run these commands from the repository root:

```sh
cargo build --release -p ricemath-fluid-compressible-capi
mkdir -p build/java build/kotlin
javac --release 22 -d build/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp build/java -d build/kotlin \
  $(find kotlin/src/main/kotlin -name '*.kt')
```

Run your program with the folders `build/java` and `build/kotlin` and the Kotlin standard library on the class path. Enable native access with `--enable-native-access=ALL-UNNAMED`. The system property `ricemath.fluid-compressible.lib` names the C library, for example `target/release/libricemath_fluid_compressible_capi.so`. On macOS the file is a `.dylib`. On Windows the file is `ricemath_fluid_compressible_capi.dll`.

## Complete example

Save this as `Example.kt`:

```kotlin
import com.ricemath.fluidcompressible.kotlin.FluidCompressibleException
import com.ricemath.fluidcompressible.kotlin.Measured
import com.ricemath.fluidcompressible.kotlin.isentropicTemperatureRatio
import com.ricemath.fluidcompressible.kotlin.normalShockPressureRatio

fun main() {
    println(isentropicTemperatureRatio(gamma = 1.4, mach = 0.0))
    println(normalShockPressureRatio(mach = 2.0))
    val measured = isentropicTemperatureRatio(Measured(1.4, 0.0), Measured(2.0, 0.1))
    println("value ${measured.value()}, standard deviation ${measured.stdDev()}")
    try {
        isentropicTemperatureRatio(gamma = 1.0, mach = 2.0)
    } catch (error: FluidCompressibleException) {
        println("${error.kind()}: ${error.field()}")
    }
}
```

Compile and run it from the repository folder on Linux:

```sh
kotlinc -jvm-target 22 -cp build/java:build/kotlin -d build/example Example.kt
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.fluid-compressible.lib="$PWD/target/release/libricemath_fluid_compressible_capi.so" \
  -cp build/java:build/kotlin:build/example:KOTLIN_STDLIB ExampleKt
```

`KOTLIN_STDLIB` is the path of `kotlin-stdlib.jar`. It is in the `lib` folder of your Kotlin install. On Windows use `;` between class path entries.

Output:

```text
1.0
4.5
value 1.7999999999999998, standard deviation 0.07999999999999999
INVALID_INPUT: gamma
```

## Read an error

Every compute function returns a value or throws `FluidCompressibleException`, an unchecked exception. A compute function never returns a numeric status. `kind()` is `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. `field()` names the input. `reason()` explains the failure. `position()` is the zero-based position of the argument, or -1 when none applies.

## Read a result with a standard deviation

A call with `Measured` inputs, for example `Measured(1.4, 0.02)`, returns an `Uncertain`. `value()` is the result. `stdDev()` is its standard deviation. `gradient()` gives the partial derivatives by input. `warnings()` is the list of notes on the call. The note `near_limit` means that the value plus or minus two standard deviations leaves the range of an input. The result is still complete. A call that has no correct standard deviation returns an `Uncertain` where `isAvailable()` is false and `reason()` says why. Reading `value()` of it throws `FluidCompressibleException` of kind `UNAVAILABLE`. The functions with the suffix `Propagate` take arrays of values and standard deviations and an optional correlation matrix. A function with many results returns a data class with one field for each result, for example `.coneAngle`.

## Functions

All functions are top-level functions of the package. Each has a `Double` form and a `Float` form. A `Measured` form takes each number with its standard deviation. An angle is in radians. A `regime` or `branch` argument is an `Int`: use `SUBSONIC`, `SUPERSONIC`, `WEAK` or `STRONG`. The argument `gamma` has the default 1.4.

<!-- BEGIN FUNCTION TABLE: written by tools/gen_kotlin.py, do not edit -->

| Function | Inputs | Result | Forms |
| --- | --- | --- | --- |
| `isentropicTemperatureRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `isentropicPressureRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `isentropicDensityRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `isentropicAreaRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `isentropicMachFromTemperatureRatio` | `gamma` (no unit), `ratio` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `isentropicMachFromPressureRatio` | `gamma` (no unit), `ratio` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `isentropicMachFromDensityRatio` | `gamma` (no unit), `ratio` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `isentropicMachFromAreaRatio` | `gamma` (no unit), `ratio` (no unit), `regime` (no unit stated) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `normalShockMach` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `normalShockPressureRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `normalShockDensityRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `normalShockTemperatureRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `normalShockTotalPressureRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `normalShockPitotRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `obliqueShockDeflection` | `gamma` (no unit), `mach` (no unit), `beta` (radian) | angle in radians | `Double`, `Float`, `Measured` and `Propagate` |
| `obliqueShockDownstreamMach` | `gamma` (no unit), `mach` (no unit), `beta` (radian) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `obliqueShockMaxDeflection` | `gamma` (no unit), `mach` (no unit) | angle in radians | `Double`, `Float`, `Measured` and `Propagate` |
| `obliqueShockMaxDeflectionWaveAngle` | `gamma` (no unit), `mach` (no unit) | angle in radians | `Double`, `Float`, `Measured` and `Propagate` |
| `obliqueShockSonicWaveAngle` | `gamma` (no unit), `mach` (no unit) | angle in radians | `Double`, `Float`, `Measured` and `Propagate` |
| `obliqueShockSonicDeflection` | `gamma` (no unit), `mach` (no unit) | angle in radians | `Double`, `Float`, `Measured` and `Propagate` |
| `prandtlMeyerAngle` | `gamma` (no unit), `mach` (no unit) | angle in radians | `Double`, `Float`, `Measured` and `Propagate` |
| `prandtlMeyerMaxAngle` | `gamma` (no unit) | angle in radians | `Double`, `Float`, `Measured` and `Propagate` |
| `prandtlMeyerMach` | `gamma` (no unit), `nu` (radian) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `expansionFanMach` | `gamma` (no unit), `mach` (no unit), `turn` (radian) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `machAngle` | `mach` (no unit) | angle in radians | `Double`, `Float`, `Measured` and `Propagate` |
| `fannoTemperatureRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `fannoPressureRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `fannoDensityRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `fannoVelocityRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `fannoTotalPressureRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `fannoFrictionParameter` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `rayleighPressureRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `rayleighTemperatureRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `rayleighDensityRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `rayleighVelocityRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `rayleighTotalTemperatureRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `rayleighTotalPressureRatio` | `gamma` (no unit), `mach` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `normalShockMachFromPressureRatio` | `gamma` (no unit), `ratio` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `normalShockMachFromDensityRatio` | `gamma` (no unit), `ratio` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `normalShockMachFromTemperatureRatio` | `gamma` (no unit), `ratio` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `normalShockMachFromTotalPressureRatio` | `gamma` (no unit), `ratio` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `normalShockMachFromDownstreamMach` | `gamma` (no unit), `mach2` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `fannoMachFromTemperatureRatio` | `gamma` (no unit), `ratio` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `fannoMachFromPressureRatio` | `gamma` (no unit), `ratio` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `rayleighMachFromPressureRatio` | `gamma` (no unit), `ratio` (no unit) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `fannoMachFromFrictionParameter` | `gamma` (no unit), `value` (no unit), `regime` (no unit stated) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `fannoMachFromTotalPressureRatio` | `gamma` (no unit), `ratio` (no unit), `regime` (no unit stated) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `rayleighMachFromTotalTemperatureRatio` | `gamma` (no unit), `ratio` (no unit), `regime` (no unit stated) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `rayleighMachFromTotalPressureRatio` | `gamma` (no unit), `ratio` (no unit), `regime` (no unit stated) | computed value (no unit) | `Double`, `Float`, `Measured` and `Propagate` |
| `obliqueShockWaveAngle` | `gamma` (no unit), `mach` (no unit), `theta` (radian), `branch` (no unit stated) | angle in radians | `Double`, `Float`, `Measured` and `Propagate` |
| `errorKind` | `code` (code) | the error kind | `Double` |
| `errorKindName` | `code` (code) | static name copied to Java | `Double` |
| `statusName` | `status` (code) | static name copied to Java | `Double` |
| `version` | none | version text | `Double` |
| `conicalShockFlowTaylorMaccoll` | `gamma` (no unit), `mach` (no unit), `beta` (radian) | fields of `ConicalShockFlowTaylorMaccollResult`: coneAngle, surfaceMach, surfacePressureRatio | `Double`, `Float`, `Measured` and `Propagate` |
| `conicalShockMaxConeAngleTaylorMaccoll` | `gamma` (no unit), `mach` (no unit) | computed value | `Double`, `Float`, `Measured` and `Propagate` |
| `conicalShockWaveAngleTaylorMaccoll` | `gamma` (no unit), `mach` (no unit), `theta` (radian), `branch` (code) | computed value | `Double`, `Float`, `Measured` and `Propagate` |
| `shockPolarVelocity` | `gamma` (no unit), `mach` (no unit), `beta` (radian) | fields of `ShockPolarVelocityResult`: u, v | `Double`, `Float`, `Measured` and `Propagate` |
| `shockPolarPressure` | `gamma` (no unit), `mach` (no unit), `beta` (radian) | fields of `ShockPolarPressureResult`: deflection, pressureRatio | `Double`, `Float`, `Measured` and `Propagate` |
| `obliqueShockRegularReflection` | `gamma` (no unit), `mach` (no unit), `beta` (radian), `branch` (code) | fields of `ObliqueShockRegularReflectionResult`: deflection, intermediateMach, reflectedWaveAngle, wallAngle, downstreamMach, pressureRatio | `Double`, `Float`, `Measured` and `Propagate` |
| `endWallReflectedShockPressureRatio` | `gamma` (no unit), `mach` (no unit) | computed value | `Double`, `Float`, `Measured` and `Propagate` |
| `vibrationalGamma` | `gamma` (no unit), `thetaV` (K), `temperature` (K) | computed value | `Double`, `Float`, `Measured` and `Propagate` |
| `vibrationalIsentropicMach` | `gamma` (no unit), `thetaV` (K), `totalTemperature` (K), `temperature` (K) | computed value | `Double`, `Float`, `Measured` and `Propagate` |
| `vibrationalIsentropicPressureRatio` | `gamma` (no unit), `thetaV` (K), `totalTemperature` (K), `temperature` (K) | computed value | `Double`, `Float`, `Measured` and `Propagate` |
| `vibrationalNormalShock` | `gamma` (no unit), `thetaV` (K), `mach` (no unit), `temperature` (K) | fields of `VibrationalNormalShockResult`: pressureRatio, densityRatio, temperatureRatio | `Double`, `Float`, `Measured` and `Propagate` |
| `isothermalChokePressureRatio` | `loss` (no unit) | computed value | `Double`, `Float` |
| `isothermalMassFlux` | `p1` (Pa), `p2` (Pa), `temperature` (K), `gasConstant` (no unit stated), `frictionFactor` (no unit), `length` (m), `diameter` (m) | fields of `IsothermalMassFluxResult`: massFlux, outletPressure, choked | `Double`, `Float` |
| `isothermalOutletPressure` | `p1` (Pa), `massFlux` (no unit stated), `temperature` (K), `gasConstant` (no unit stated), `frictionFactor` (no unit), `length` (m), `diameter` (m) | computed value | `Double`, `Float` |
| `isothermalInletPressure` | `p2` (Pa), `massFlux` (no unit stated), `temperature` (K), `gasConstant` (no unit stated), `frictionFactor` (no unit), `length` (m), `diameter` (m) | computed value | `Double`, `Float` |
| `adiabaticMassFlux` | `gamma` (no unit), `p1` (Pa), `t1` (K), `p2` (Pa), `gasConstant` (no unit stated), `loss` (no unit) | fields of `AdiabaticMassFluxResult`: massFlux, mach1, mach2, outletTemperature, outletPressure, choked | `Double`, `Float` |
| `volumetricFlowAtReference` | `massFlow` (kg/s), `gasConstant` (no unit stated), `referencePressure` (Pa), `referenceTemperature` (K) | computed value | `Double`, `Float` |
| `nozzleMassFlowParameter` | `mach` (no unit), `k` (no unit) | the mass flow parameter at the Mach number (no unit) | `Double`, `Float` |
| `nozzleChokedFlowParameter` | `k` (no unit) | the mass flow parameter at Mach 1 (no unit) | `Double`, `Float` |
| `nozzleMassFlow` | `area` (m^2), `mach` (no unit), `p0` (Pa), `t0` (K), `k` (no unit), `r` (no unit stated) | the mass flow (kg/s) | `Double`, `Float` |
| `nozzleChokedMassFlow` | `throatArea` (m^2), `p0` (Pa), `t0` (K), `k` (no unit), `r` (no unit stated) | the mass flow of the choked throat (kg/s) | `Double`, `Float` |
| `nozzleThroatAreaForMassFlow` | `mdot` (kg/s), `p0` (Pa), `t0` (K), `k` (no unit), `r` (no unit stated) | the throat area that passes the mass flow when choked (m^2) | `Double`, `Float` |
| `nozzleCriticalPressureRatio` | `k` (no unit) | the critical pressure ratio, the throat pressure over the stagnation pressure at which the throat chokes (no unit) | `Double`, `Float` |
| `nozzleThrustCoefficient` | `areaRatio` (no unit), `ambientPressureRatio` (no unit), `k` (no unit) | the thrust coefficient (no unit) | `Double`, `Float` |
| `nozzleThrust` | `throatArea` (m^2), `p0` (Pa), `coefficient` (no unit) | the thrust (N) | `Double`, `Float` |
| `nozzleCharacteristicVelocity` | `t0` (K), `k` (no unit), `r` (no unit stated) | the characteristic velocity (m/s) | `Double`, `Float` |
| `nozzleSpecificImpulse` | `thrustCoefficient` (no unit), `characteristicVelocity` (m/s) | the specific impulse (s) | `Double`, `Float` |
| `nozzleDischargeMassFlow` | `area` (m^2), `p0` (Pa), `t0` (K), `backPressure` (Pa), `k` (no unit), `r` (no unit stated), `dischargeCoefficient` (no unit) | fields of `NozzleDischargeMassFlowResult`: massFlow, choked | `Double`, `Float` |
| `nozzlePressureRatios` | `areaRatio` (no unit), `k` (no unit) | fields of `NozzlePressureRatiosResult`: r1, r2, r3 | `Double`, `Float` |
| `nozzleShockLocation` | `areaRatio` (no unit), `backPressureRatio` (no unit), `k` (no unit) | fields of `NozzleShockLocationResult`: shockMach, shockAreaRatio, exitMach, totalPressureRatio | `Double`, `Float` |
| `isothermalWorkCompression` | `p1` (Pa), `p2` (Pa), `t` (K), `z` (no unit) | the isothermal work per mole (J/mol) | `Double`, `Float` |
| `isentropicWorkCompression` | `t1` (K), `k` (no unit), `p1` (Pa), `p2` (Pa), `z` (no unit), `eta` (no unit) | the isentropic work per mole (J/mol) | `Double`, `Float` |
| `isentropicTRiseCompression` | `t1` (K), `p1` (Pa), `p2` (Pa), `k` (no unit), `eta` (no unit) | the temperature rise (K) | `Double`, `Float` |
| `polytropicExponent` | `k` (no unit), `etaP` (no unit) | the polytropic exponent (no unit) | `Double`, `Float` |
| `polytropicEfficiencyFromExponent` | `k` (no unit), `n` (no unit) | the polytropic efficiency (no unit) | `Double`, `Float` |
| `isentropicEfficiencyFromPolytropic` | `pressureRatio` (no unit), `k` (no unit), `etaP` (no unit) | the isentropic efficiency (no unit) | `Double`, `Float` |
| `polytropicEfficiencyFromIsentropic` | `pressureRatio` (no unit), `k` (no unit), `etaS` (no unit) | the polytropic efficiency (no unit) | `Double`, `Float` |
| `compressionPower` | `workPerMol` (J/mol), `molarFlow` (mol/s) | the power (W) | `Double`, `Float` |
| `compressionPowerMass` | `workPerMol` (J/mol), `molarMass` (kg/mol), `massFlow` (kg/s) | the power (W) | `Double`, `Float` |
| `nozzleRegime` | `areaRatio` (no unit), `backPressureRatio` (no unit), `k` (no unit) | an int code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded | `Double`, `Float` |
| `pipelineFlow` | `formula` (code), `input` (see the record) | the volume flow at the standard state (m^3/s) | `Double`, `Float` |
| `pipelineFlowAll` | `input` (see the record) | fields of `PipelineFlowAllResult`: weymouth, panhandleA, panhandleB, spitzglassHighPressure, oliphant, fritzsche, muller, igt | `Double`, `Float` |
| `pipelineInletPressure` | `formula` (code), `input` (see the record), `q` (m^3/s) | the inlet pressure (Pa) | `Double`, `Float` |
| `pipelineOutletPressure` | `formula` (code), `input` (see the record), `q` (m^3/s) | the outlet pressure (Pa) | `Double`, `Float` |
| `pipelineLength` | `formula` (code), `input` (see the record), `q` (m^3/s) | the pipe length (m) | `Double`, `Float` |
| `pipelineDiameter` | `formula` (code), `input` (see the record), `q` (m^3/s) | the pipe inner diameter (m) | `Double`, `Float` |

## Function details

### fannoDensityRatio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

### fannoDensityRatioPropagate

**In plain words:** Gives the same density ratio as [fanno_density_ratio](#fanno_density_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoFrictionParameter

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

### fannoFrictionParameterPropagate

**In plain words:** Gives the same friction parameter as [fanno_friction_parameter](#fanno_friction_parameter) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoPressureRatio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

### fannoPressureRatioPropagate

**In plain words:** Gives the same pressure ratio as [fanno_pressure_ratio](#fanno_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoTemperatureRatio

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

### fannoTemperatureRatioPropagate

**In plain words:** Gives the same temperature ratio as [fanno_temperature_ratio](#fanno_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoTotalPressureRatio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

### fannoTotalPressureRatioPropagate

**In plain words:** Gives the same total pressure ratio as [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoVelocityRatio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

### fannoVelocityRatioPropagate

**In plain words:** Gives the same velocity ratio as [fanno_velocity_ratio](#fanno_velocity_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoMachFromFrictionParameter

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

### fannoMachFromFrictionParameterPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoMachFromPressureRatio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

### fannoMachFromPressureRatioPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoMachFromTemperatureRatio

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

### fannoMachFromTemperatureRatioPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoMachFromTotalPressureRatio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

### fannoMachFromTotalPressureRatioPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicAreaRatio

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

### isentropicAreaRatioPropagate

**In plain words:** Gives the same area ratio as [isentropic_area_ratio](#isentropic_area_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicDensityRatio

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

### isentropicDensityRatioPropagate

**In plain words:** Gives the same density ratio as [isentropic_density_ratio](#isentropic_density_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicPressureRatio

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

### isentropicPressureRatioPropagate

**In plain words:** Gives the same pressure ratio as [isentropic_pressure_ratio](#isentropic_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicTemperatureRatio

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

### isentropicTemperatureRatioPropagate

**In plain words:** Gives the same temperature ratio as [isentropic_temperature_ratio](#isentropic_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicMachFromAreaRatio

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

### isentropicMachFromDensityRatio

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

### isentropicMachFromPressureRatio

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

### isentropicMachFromPressureRatioPropagate

**In plain words:** Gives the same Mach number as [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) (isentropic mach from pressure ratio) from arrays of values and standard deviations of gamma and of the pressure ratio p0/p, with an optional correlation. The slope is not finite at ratio = 1, where the call gives an error.

### isentropicMachFromTemperatureRatio

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

### isentropicMachFromTemperatureRatioPropagate

**In plain words:** Gives the same Mach number as [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockDensityRatio

**In plain words:** Tells you how much denser the gas gets across a straight shock.

### normalShockMach

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

### normalShockPitotRatio

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

### normalShockPressureRatio

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

### normalShockTemperatureRatio

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

### normalShockTotalPressureRatio

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

### normalShockMachFromDensityRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

### normalShockMachFromDownstreamMach

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

### normalShockMachFromPressureRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

### normalShockMachFromTemperatureRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

### normalShockMachFromTotalPressureRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

### obliqueShockDeflection

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

### obliqueShockDownstreamMach

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

### obliqueShockMaxDeflection

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

### obliqueShockMaxDeflectionWaveAngle

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

### obliqueShockSonicDeflection

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

### obliqueShockSonicWaveAngle

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

### obliqueShockWaveAngle

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

### expansionFanMach

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

### machAngle

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

### prandtlMeyerAngle

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

### prandtlMeyerMach

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

### prandtlMeyerMaxAngle

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

### rayleighDensityRatio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

### rayleighPressureRatio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

### rayleighTemperatureRatio

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

### rayleighTotalPressureRatio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

### rayleighTotalTemperatureRatio

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

### rayleighVelocityRatio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

### rayleighMachFromPressureRatio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

### rayleighMachFromTotalPressureRatio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

### rayleighMachFromTotalTemperatureRatio

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

### conicalShockFlowTaylorMaccollPropagate

**In plain words:** Gives the same result as [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll) (the cone angle, surface Mach number and surface pressure ratio of a conical shock) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### conicalShockMaxConeAngleTaylorMaccollPropagate

**In plain words:** Gives the same result as [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll) (the largest attached cone half angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### conicalShockWaveAngleTaylorMaccollPropagate

**In plain words:** Gives the same result as [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll) (the wave angle of a conical shock (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### expansionFanMachPropagate

**In plain words:** Gives the same result as [expansion_fan_mach](#expansion_fan_mach) (the Mach number after an expansion turn) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### machAnglePropagate

**In plain words:** Gives the same result as [mach_angle](#mach_angle) (the Mach angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### prandtlMeyerAnglePropagate

**In plain words:** Gives the same result as [prandtl_meyer_angle](#prandtl_meyer_angle) (the Prandtl-Meyer angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### prandtlMeyerMachPropagate

**In plain words:** Gives the same result as [prandtl_meyer_mach](#prandtl_meyer_mach) (the Mach number for a Prandtl-Meyer angle) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### prandtlMeyerMaxAnglePropagate

**In plain words:** Gives the same result as [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) (the largest Prandtl-Meyer angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighDensityRatioPropagate

**In plain words:** Gives the same result as [rayleigh_density_ratio](#rayleigh_density_ratio) (the density ratio rho/rho*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) (the pressure ratio p/p*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighTemperatureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_temperature_ratio](#rayleigh_temperature_ratio) (the temperature ratio T/T*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighVelocityRatioPropagate

**In plain words:** Gives the same result as [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) (the velocity ratio V/V*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### endWallReflectedShockPressureRatioPropagate

**In plain words:** Gives the same result as [end_wall_reflected_shock_pressure_ratio](#end_wall_reflected_shock_pressure_ratio) (the pressure ratio at the closed end of a tube) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockRegularReflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_regular_reflection](#oblique_shock_regular_reflection) (the state after a regular reflection of an oblique shock) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighMachFromPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) (the Mach number from the pressure ratio p/p*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighMachFromTotalPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) (the Mach number from the total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighMachFromTotalTemperatureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) (the Mach number from the total temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighTotalPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) (the total pressure ratio p0/p0*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighTotalTemperatureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) (the total temperature ratio T0/T0*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### shockPolarPressurePropagate

**In plain words:** Gives the same result as [shock_polar_pressure](#shock_polar_pressure) (the deflection and the pressure ratio of the shock polar) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### shockPolarVelocityPropagate

**In plain words:** Gives the same result as [shock_polar_velocity](#shock_polar_velocity) (the two velocity values of the shock polar) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### vibrationalGammaPropagate

**In plain words:** Gives the same result as [vibrational_gamma](#vibrational_gamma) (the ratio of specific heats of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### vibrationalIsentropicMachPropagate

**In plain words:** Gives the same result as [vibrational_isentropic_mach](#vibrational_isentropic_mach) (the Mach number from the static and the total temperature of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### vibrationalIsentropicPressureRatioPropagate

**In plain words:** Gives the same result as [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio) (the isentropic pressure ratio of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### vibrationalNormalShockPropagate

**In plain words:** Gives the same result as [vibrational_normal_shock](#vibrational_normal_shock) (the three ratios across a normal shock in the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicMachFromAreaRatioPropagate

**In plain words:** Gives the same result as [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) (isentropic mach from area ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicMachFromDensityRatioPropagate

**In plain words:** Gives the same result as [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio) (isentropic mach from density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockDensityRatioPropagate

**In plain words:** Gives the same result as [normal_shock_density_ratio](#normal_shock_density_ratio) (density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockMachFromDensityRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) (normal shock mach from density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockMachFromDownstreamMachPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) (normal shock mach from downstream mach) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockMachFromPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) (normal shock mach from pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockMachFromTemperatureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) (normal shock mach from temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockMachFromTotalPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) (normal shock mach from total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockMachPropagate

**In plain words:** Gives the same result as [normal_shock_mach](#normal_shock_mach) (downstream Mach number) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockPitotRatioPropagate

**In plain words:** Gives the same result as [normal_shock_pitot_ratio](#normal_shock_pitot_ratio) (Pitot pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) (static pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockTemperatureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) (temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockTotalPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) (total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockDeflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_deflection](#oblique_shock_deflection) (deflection) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockDownstreamMachPropagate

**In plain words:** Gives the same result as [oblique_shock_downstream_mach](#oblique_shock_downstream_mach) (downstream mach) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockMaxDeflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_max_deflection](#oblique_shock_max_deflection) (largest attached deflection (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockMaxDeflectionWaveAnglePropagate

**In plain words:** Gives the same result as [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) (the wave angle of the largest attached deflection (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockSonicDeflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) (the deflection at which the flow behind the shock is at Mach 1 (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockSonicWaveAnglePropagate

**In plain words:** Gives the same result as [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) (the wave angle at which the flow behind the shock is at Mach 1 (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockWaveAnglePropagate

**In plain words:** Gives the same result as [oblique_shock_wave_angle](#oblique_shock_wave_angle) (the wave angle (radians) for a deflection) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, fanno_density_ratio_ratio, fanno_density_ratio_u, fanno_friction_parameter_ratio, fanno_friction_parameter_u, fanno_pressure_ratio_ratio, fanno_pressure_ratio_u, fanno_temperature_ratio_ratio, fanno_temperature_ratio_u, fanno_total_pressure_ratio_ratio, fanno_total_pressure_ratio_u, fanno_velocity_ratio_ratio, fanno_velocity_ratio_u, fanno_mach_from_friction_parameter_ratio, fanno_mach_from_friction_parameter_u, fanno_mach_from_pressure_ratio_ratio, fanno_mach_from_pressure_ratio_u, fanno_mach_from_temperature_ratio_ratio, fanno_mach_from_temperature_ratio_u, fanno_mach_from_total_pressure_ratio_ratio, fanno_mach_from_total_pressure_ratio_u, isentropic_area_ratio_ratio, isentropic_area_ratio_u, isentropic_density_ratio_ratio, isentropic_density_ratio_u, isentropic_pressure_ratio_ratio, isentropic_pressure_ratio_u, isentropic_temperature_ratio_ratio, isentropic_temperature_ratio_u, isentropic_mach_from_density_ratio_ratio, isentropic_mach_from_pressure_ratio_ratio, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_temperature_ratio_ratio, isentropic_mach_from_temperature_ratio_u, normal_shock_density_ratio_ratio, normal_shock_mach_ratio, normal_shock_pitot_ratio_ratio, normal_shock_pressure_ratio_ratio, normal_shock_temperature_ratio_ratio, normal_shock_total_pressure_ratio_ratio, normal_shock_mach_from_density_ratio_ratio, normal_shock_mach_from_downstream_mach_ratio, normal_shock_mach_from_pressure_ratio_ratio, normal_shock_mach_from_temperature_ratio_ratio, normal_shock_mach_from_total_pressure_ratio_ratio, oblique_shock_deflection_ratio, oblique_shock_downstream_mach_ratio, oblique_shock_max_deflection_ratio, oblique_shock_max_deflection_wave_angle_ratio, oblique_shock_sonic_deflection_ratio, oblique_shock_sonic_wave_angle_ratio, expansion_fan_mach_ratio, mach_angle_ratio, prandtl_meyer_angle_ratio, prandtl_meyer_mach_ratio, prandtl_meyer_max_angle_ratio, rayleigh_density_ratio_ratio, rayleigh_pressure_ratio_ratio, rayleigh_temperature_ratio_ratio, rayleigh_total_pressure_ratio_ratio, rayleigh_total_temperature_ratio_ratio, rayleigh_velocity_ratio_ratio, rayleigh_mach_from_pressure_ratio_ratio, rayleigh_mach_from_total_pressure_ratio_ratio, rayleigh_mach_from_total_temperature_ratio_ratio, conical_shock_flow_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_u, expansion_fan_mach_u, mach_angle_u, prandtl_meyer_angle_u, prandtl_meyer_mach_u, prandtl_meyer_max_angle_u, rayleigh_density_ratio_u, rayleigh_pressure_ratio_u, rayleigh_temperature_ratio_u, rayleigh_velocity_ratio_u, end_wall_reflected_shock_pressure_ratio_u, oblique_shock_regular_reflection_u, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_total_pressure_ratio_u, rayleigh_total_temperature_ratio_u, shock_polar_pressure_u, shock_polar_velocity_u, vibrational_gamma_u, vibrational_isentropic_mach_u, vibrational_isentropic_pressure_ratio_u, vibrational_normal_shock_u, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_u, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_u, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_u, oblique_shock_max_deflection_wave_angle_u, oblique_shock_sonic_deflection_u, oblique_shock_sonic_wave_angle_u, oblique_shock_wave_angle_u

<!-- END FUNCTION TABLE -->

## Release notes

Build and install from this checkout with the Gradle steps above when the registry does not have this version.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

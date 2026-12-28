# fluidcompressible, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/vb/README.md)

## What it does

This package lets a Swift 6 program on Linux call the gas flow formulas of the ricemath fluid compressible library. It does the arithmetic of gas that moves at high speed: nozzles, shock fronts, expansion fans, friction in ducts, heating in ducts, pipelines and compressors. It calls the C library of this project. The Swift code has no other dependency.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release. The package is not in a package index: you build it from this repository.

## Install

1. Build the C library with cargo. In the root folder of this repository run:

   ```
   cargo build --release -p ricemath-fluid-compressible-capi
   ```

   This makes `target/release/libricemath_fluid_compressible_capi.so`.

2. In the `Package.swift` of your program, add a path dependency on the `swift/` folder of this repository:

   ```swift
   .package(path: "../ricemath-fluid-compressible/swift")
   ```

   Add the product to your target:

   ```swift
   .product(name: "RiceMathFluidCompressible", package: "swift")
   ```

   The name of the package is the name of its folder, `swift`, unless you give another name to the folder.

3. Tell the linker where the C library is. Build and run with the folder of the library, for example:

   ```
   swift build -Xlinker -L -Xlinker /path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release
   ```

The package has no unsafe build flag. The tests of this package run with `bash swift/gate.sh`.

## Complete example

This program is in `swift/Sources/RiceMathFluidCompressibleExample/main.swift`. It finds a temperature ratio, a pressure ratio and a Mach number, then a result with a standard deviation, then an error.

<!-- example: source -->
```swift
import Foundation
import RiceMathFluidCompressible

func show(_ value: Double) -> String {
    String(format: "%.4f", value)
}

do {
    let temperature = try isentropicTemperatureRatio(1.4, 2.0)
    print("temperature ratio T0/T at Mach 2: \(show(temperature))")
    let pressure = try normalShockPressureRatio(1.4, 2.0)
    print("pressure ratio across a normal shock at Mach 2: \(show(pressure))")
    let after = try normalShockMach(1.4, 2.0)
    print("Mach number after the shock: \(show(after))")

    let measured = try isentropicTemperatureRatio(Measured(1.4), Measured(2.0, stdDev: 0.05))
    print("measured ratio: \(show(measured.value)) +/- \(show(measured.stdDev)), "
        + "note: \(measured.noteKind)")

    _ = try isentropicTemperatureRatio(1.0, 2.0)
} catch let error as FluidCompressibleError {
    print("error kind: \(error.kind), input: \(error.field), position: \(error.position)")
}
```

The program prints this:

<!-- example: output -->
```
temperature ratio T0/T at Mach 2: 1.8000
pressure ratio across a normal shock at Mach 2: 4.5000
Mach number after the shock: 0.5774
measured ratio: 1.8000 +/- 0.0400, note: none
error kind: invalidInput, input: gamma, position: 0
```

## Read an error

A function that can fail has `throws`. It never returns a status code. The error is a `FluidCompressibleError`:

- `kind` is an `ErrorKind`: `invalidInput` (an input is outside its range), `noValue` (no finite result exists), `noConvergence`, `nullPointer`, `panic`, `unknownError`, `badStdDev`, `badCorrelation` or `unavailable`.
- `field` is the name of the input that caused the error, for example `gamma`.
- `position` is the zero-based place of that input in the call, or -1 when there is none.
- `reason` is a short text that explains the error.
- `code` is the C status code. The other fields `detailMask`, `expected`, `found`, `index`, `expectedValue` and `foundValue` copy the detail of the C library. Read a value only when its bit is set in `detailMask`.

You can also read a code with `errorKind(_:)`, `errorKindName(_:)` and `statusName(_:)`. Calls can run on many threads at the same time. An error keeps its text after the call.

## Read a result with a standard deviation

Give a `Measured` for each real input: `Measured(2.0, stdDev: 0.05)` is the number 2.0 with a standard deviation of 0.05. `Measured(1.4)` is an exact number. A `Float` form is `MeasuredF32`. A regime or branch code stays a plain `Int32`.

The call gives a `MeasuredOut` with `value`, `stdDev` and `note`. The inputs are independent, and the library uses a first order method. A call with a note returns a result, not an error: read `note` also when the call works.

- `noteKind` is `none` when there is nothing to report.
- `nearLimit` means that an input plus or minus 2 standard deviations is outside its range.
- `unavailable` means that the result has no correct standard deviation. `value` and `stdDev` are then not a number.
- `noteInput` is the zero-based place of the input that caused the note, and `noteDescription` is the text of the note.

When the inputs are linked, call the function with the name that ends in `Propagate`. It takes `values`, `stdDevs` and an optional `correlation` (a matrix by rows, one row for each input). It returns a `Propagation` with the `outputs`, the `gradient` (one row for each output, one number for each input) and, for the functions with several results, the `covariance`.

A length that is wrong gives an `invalidInput` error. A standard deviation that is negative gives `badStdDev`.

## Inputs and results

`gamma` is the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4. Mach numbers and all ratios have no unit. All angles are in radians. All other numbers are in SI units: Pa, K, m, kg and s.

Each function has a form for `Double` and a form for `Float`. A `Float` call gives a `Float`. A function with an uncertain form takes `Measured` or `MeasuredF32` inputs, and has a second function with `Propagate` at the end of its name. A regime or branch argument is an `Int32`: use `Regime.subsonic`, `Regime.supersonic`, `Branch.weak` or `Branch.strong`. A function with more than one result gives an array. The pipeline functions take a `PipelineInput` (or `PipelineInputF32`) and a formula code from `PipelineFormula`.

## Functions

<!-- functions:begin -->
| Swift call | Forms | Inputs | Result |
| --- | --- | --- | --- |
| `isentropicTemperatureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `isentropicPressureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `isentropicDensityRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `isentropicAreaRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `isentropicMachFromTemperatureRatio(gamma, ratio)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit) | no unit |
| `isentropicMachFromPressureRatio(gamma, ratio)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit) | no unit |
| `isentropicMachFromDensityRatio(gamma, ratio)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit) | no unit |
| `isentropicMachFromAreaRatio(gamma, ratio, regime)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit), `regime` (code) | no unit |
| `normalShockMach(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `normalShockPressureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `normalShockDensityRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `normalShockTemperatureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `normalShockTotalPressureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `normalShockPitotRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `obliqueShockDeflection(gamma, mach, beta)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit), `beta` (rad) | angle (rad) |
| `obliqueShockDownstreamMach(gamma, mach, beta)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit), `beta` (rad) | no unit |
| `obliqueShockMaxDeflection(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | angle (rad) |
| `obliqueShockMaxDeflectionWaveAngle(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | angle (rad) |
| `obliqueShockSonicWaveAngle(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | angle (rad) |
| `obliqueShockSonicDeflection(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | angle (rad) |
| `prandtlMeyerAngle(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | angle (rad) |
| `prandtlMeyerMaxAngle(gamma)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit) | angle (rad) |
| `prandtlMeyerMach(gamma, nu)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `nu` (rad) | no unit |
| `expansionFanMach(gamma, mach, turn)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit), `turn` (rad) | no unit |
| `machAngle(mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `mach` (no unit) | angle (rad) |
| `fannoTemperatureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `fannoPressureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `fannoDensityRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `fannoVelocityRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `fannoTotalPressureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `fannoFrictionParameter(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `rayleighPressureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `rayleighTemperatureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `rayleighDensityRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `rayleighVelocityRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `rayleighTotalTemperatureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `rayleighTotalPressureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `normalShockMachFromPressureRatio(gamma, ratio)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit) | no unit |
| `normalShockMachFromDensityRatio(gamma, ratio)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit) | no unit |
| `normalShockMachFromTemperatureRatio(gamma, ratio)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit) | no unit |
| `normalShockMachFromTotalPressureRatio(gamma, ratio)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit) | no unit |
| `normalShockMachFromDownstreamMach(gamma, mach2)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach2` (no unit) | no unit |
| `fannoMachFromTemperatureRatio(gamma, ratio)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit) | no unit |
| `fannoMachFromPressureRatio(gamma, ratio)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit) | no unit |
| `rayleighMachFromPressureRatio(gamma, ratio)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit) | no unit |
| `fannoMachFromFrictionParameter(gamma, value, regime)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `value` (no unit), `regime` (code) | no unit |
| `fannoMachFromTotalPressureRatio(gamma, ratio, regime)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit), `regime` (code) | no unit |
| `rayleighMachFromTotalTemperatureRatio(gamma, ratio, regime)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit), `regime` (code) | no unit |
| `rayleighMachFromTotalPressureRatio(gamma, ratio, regime)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `ratio` (no unit), `regime` (code) | no unit |
| `obliqueShockWaveAngle(gamma, mach, theta, branch)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit), `theta` (rad), `branch` (code) | angle (rad) |
| `nozzleMassFlowParameter(mach, k)` | `Double`, `Float` | `mach` (no unit), `k` (no unit) | no unit |
| `nozzleChokedFlowParameter(k)` | `Double`, `Float` | `k` (no unit) | no unit |
| `nozzleMassFlow(area, mach, p0, t0, k, r)` | `Double`, `Float` | `area` (m^2), `mach` (no unit), `p0` (Pa), `t0` (K), `k` (no unit), `r` (J/(kg K)) | mass flow (kg/s) |
| `nozzleChokedMassFlow(throatArea, p0, t0, k, r)` | `Double`, `Float` | `throatArea` (m^2), `p0` (Pa), `t0` (K), `k` (no unit), `r` (J/(kg K)) | mass flow (kg/s) |
| `nozzleThroatAreaForMassFlow(mdot, p0, t0, k, r)` | `Double`, `Float` | `mdot` (kg/s), `p0` (Pa), `t0` (K), `k` (no unit), `r` (J/(kg K)) | area (m^2) |
| `nozzleCriticalPressureRatio(k)` | `Double`, `Float` | `k` (no unit) | no unit |
| `nozzleThrustCoefficient(areaRatio, ambientPressureRatio, k)` | `Double`, `Float` | `areaRatio` (no unit), `ambientPressureRatio` (no unit), `k` (no unit) | no unit |
| `nozzleThrust(throatArea, p0, coefficient)` | `Double`, `Float` | `throatArea` (m^2), `p0` (Pa), `coefficient` (no unit) | thrust (N) |
| `nozzleCharacteristicVelocity(t0, k, r)` | `Double`, `Float` | `t0` (K), `k` (no unit), `r` (J/(kg K)) | velocity (m/s) |
| `nozzleSpecificImpulse(thrustCoefficient, characteristicVelocity)` | `Double`, `Float` | `thrustCoefficient` (no unit), `characteristicVelocity` (m/s) | time (s) |
| `nozzleDischargeMassFlow(area, p0, t0, backPressure, k, r, dischargeCoefficient)` | `Double`, `Float` | `area` (m^2), `p0` (Pa), `t0` (K), `backPressure` (Pa), `k` (no unit), `r` (J/(kg K)), `dischargeCoefficient` (no unit) | mass flow (kg/s), choked (1 or 0) |
| `nozzlePressureRatios(areaRatio, k)` | `Double`, `Float` | `areaRatio` (no unit), `k` (no unit) | three pressure ratios (no unit) |
| `nozzleShockLocation(areaRatio, backPressureRatio, k)` | `Double`, `Float` | `areaRatio` (no unit), `backPressureRatio` (no unit), `k` (no unit) | shock Mach, shock area ratio, exit Mach, total pressure ratio (no unit) |
| `isothermalWorkCompression(p1, p2, t, z)` | `Double`, `Float` | `p1` (Pa), `p2` (Pa), `t` (K), `z` (no unit) | work per mole (J/mol) |
| `isentropicWorkCompression(t1, k, p1, p2, z, eta)` | `Double`, `Float` | `t1` (K), `k` (no unit), `p1` (Pa), `p2` (Pa), `z` (no unit), `eta` (no unit) | work per mole (J/mol) |
| `isentropicTRiseCompression(t1, p1, p2, k, eta)` | `Double`, `Float` | `t1` (K), `p1` (Pa), `p2` (Pa), `k` (no unit), `eta` (no unit) | temperature rise (K) |
| `polytropicExponent(k, etaP)` | `Double`, `Float` | `k` (no unit), `etaP` (no unit) | no unit |
| `polytropicEfficiencyFromExponent(k, n)` | `Double`, `Float` | `k` (no unit), `n` (no unit) | no unit |
| `isentropicEfficiencyFromPolytropic(pressureRatio, k, etaP)` | `Double`, `Float` | `pressureRatio` (no unit), `k` (no unit), `etaP` (no unit) | no unit |
| `polytropicEfficiencyFromIsentropic(pressureRatio, k, etaS)` | `Double`, `Float` | `pressureRatio` (no unit), `k` (no unit), `etaS` (no unit) | no unit |
| `compressionPower(workPerMol, molarFlow)` | `Double`, `Float` | `workPerMol` (J/mol), `molarFlow` (mol/s) | power (W) |
| `compressionPowerMass(workPerMol, molarMass, massFlow)` | `Double`, `Float` | `workPerMol` (J/mol), `molarMass` (kg/mol), `massFlow` (kg/s) | power (W) |
| `nozzleRegime(areaRatio, backPressureRatio, k)` | `Double`, `Float` | `areaRatio` (no unit), `backPressureRatio` (no unit), `k` (no unit) | regime code, 0 to 4 (no unit) |
| `pipelineFlow(formula, input)` | `Double`, `Float` | `formula` (code), `input` (SI units) | volume flow (m^3/s) |
| `pipelineFlowAll(input)` | `Double`, `Float` | `input` (SI units) | eight flows (m^3/s) in the order of the formula codes |
| `pipelineInletPressure(formula, input, q)` | `Double`, `Float` | `formula` (code), `input` (SI units), `q` (m^3/s) | pressure (Pa) |
| `pipelineOutletPressure(formula, input, q)` | `Double`, `Float` | `formula` (code), `input` (SI units), `q` (m^3/s) | pressure (Pa) |
| `pipelineLength(formula, input, q)` | `Double`, `Float` | `formula` (code), `input` (SI units), `q` (m^3/s) | length (m) |
| `pipelineDiameter(formula, input, q)` | `Double`, `Float` | `formula` (code), `input` (SI units), `q` (m^3/s) | diameter (m) |
| `isothermalChokePressureRatio(loss)` | `Double`, `Float` | `loss` (no unit) | no unit |
| `isothermalMassFlux(p1, p2, temperature, gasConstant, frictionFactor, length, diameter)` | `Double`, `Float` | `p1` (Pa), `p2` (Pa), `temperature` (K), `gasConstant` (J/(kg K)), `frictionFactor` (no unit), `length` (m), `diameter` (m) | mass flux (kg/(m^2 s)), outlet pressure (Pa), choked (1 or 0) |
| `isothermalOutletPressure(p1, massFlux, temperature, gasConstant, frictionFactor, length, diameter)` | `Double`, `Float` | `p1` (Pa), `massFlux` (kg/(m^2 s)), `temperature` (K), `gasConstant` (J/(kg K)), `frictionFactor` (no unit), `length` (m), `diameter` (m) | pressure (Pa) |
| `isothermalInletPressure(p2, massFlux, temperature, gasConstant, frictionFactor, length, diameter)` | `Double`, `Float` | `p2` (Pa), `massFlux` (kg/(m^2 s)), `temperature` (K), `gasConstant` (J/(kg K)), `frictionFactor` (no unit), `length` (m), `diameter` (m) | pressure (Pa) |
| `adiabaticMassFlux(gamma, p1, t1, p2, gasConstant, loss)` | `Double`, `Float` | `gamma` (no unit), `p1` (Pa), `t1` (K), `p2` (Pa), `gasConstant` (J/(kg K)), `loss` (no unit) | mass flux (kg/(m^2 s)), Mach 1, Mach 2 (no unit), T2 (K), outlet pressure (Pa), choked (1 or 0) |
| `volumetricFlowAtReference(massFlow, gasConstant, referencePressure, referenceTemperature)` | `Double`, `Float` | `massFlow` (kg/s), `gasConstant` (J/(kg K)), `referencePressure` (Pa), `referenceTemperature` (K) | volume flow (m^3/s) |
| `conicalShockFlowTaylorMaccoll(gamma, mach, beta)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit), `beta` (rad) | cone angle (rad), surface Mach (no unit), cone pressure ratio (no unit) |
| `conicalShockMaxConeAngleTaylorMaccoll(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | angle (rad) |
| `conicalShockWaveAngleTaylorMaccoll(gamma, mach, theta, branch)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit), `theta` (rad), `branch` (code) | angle (rad) |
| `shockPolarVelocity(gamma, mach, beta)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit), `beta` (rad) | u/V1 and v/V1 (no unit) |
| `shockPolarPressure(gamma, mach, beta)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit), `beta` (rad) | deflection (rad), p2/p1 (no unit) |
| `obliqueShockRegularReflection(gamma, mach, beta, branch)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit), `beta` (rad), `branch` (code) | deflection (rad), intermediate Mach (no unit), reflected wave angle (rad), wall angle (rad), downstream Mach (no unit), p3/p1 (no unit) |
| `endWallReflectedShockPressureRatio(gamma, mach)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `mach` (no unit) | no unit |
| `vibrationalGamma(gamma, thetaV, temperature)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `thetaV` (K), `temperature` (K) | no unit |
| `vibrationalIsentropicMach(gamma, thetaV, totalTemperature, temperature)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `thetaV` (K), `totalTemperature` (K), `temperature` (K) | no unit |
| `vibrationalIsentropicPressureRatio(gamma, thetaV, totalTemperature, temperature)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `thetaV` (K), `totalTemperature` (K), `temperature` (K) | no unit |
| `vibrationalNormalShock(gamma, thetaV, mach, temperature)` | `Double`, `Float`, `Measured`, `MeasuredF32`, `...Propagate` | `gamma` (no unit), `thetaV` (K), `mach` (no unit), `temperature` (K) | pressure, density and temperature ratios (no unit) |
| `errorKind(code)` | `rm_comp_error_kind` | code | the error kind of a status code |
| `errorKindName(code)` | `rm_comp_error_kind_name` | code | the name of the error kind, text |
| `statusName(status)` | `rm_comp_status_name` | status | the name of a status code, text |
| `version()` | `rm_comp_version` | none | the version of the C library, text |
| `noteText(note)` | `rm_fluid_compressible_note_text` | note | the text of a note of an uncertain result |
| `uncertainStatusName(status)` | `rm_fluid_compressible_u_status_name` | status | the name of a status of an uncertain call, text |

### isentropicTemperatureRatio

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

### isentropicPressureRatio

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

### isentropicDensityRatio

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

### isentropicAreaRatio

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

### isentropicMachFromTemperatureRatio

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

### isentropicMachFromPressureRatio

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

### isentropicMachFromDensityRatio

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

### isentropicMachFromAreaRatio

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

### normalShockMach

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

### normalShockPressureRatio

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

### normalShockDensityRatio

**In plain words:** Tells you how much denser the gas gets across a straight shock.

### normalShockTemperatureRatio

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

### normalShockTotalPressureRatio

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

### normalShockPitotRatio

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

### obliqueShockDeflection

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

### obliqueShockDownstreamMach

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

### obliqueShockMaxDeflection

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

### obliqueShockMaxDeflectionWaveAngle

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

### obliqueShockSonicWaveAngle

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

### obliqueShockSonicDeflection

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

### prandtlMeyerAngle

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

### prandtlMeyerMaxAngle

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

### prandtlMeyerMach

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

### expansionFanMach

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

### machAngle

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

### fannoTemperatureRatio

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

### fannoPressureRatio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

### fannoDensityRatio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

### fannoVelocityRatio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

### fannoTotalPressureRatio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

### fannoFrictionParameter

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

### rayleighPressureRatio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

### rayleighTemperatureRatio

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

### rayleighDensityRatio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

### rayleighVelocityRatio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

### rayleighTotalTemperatureRatio

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

### rayleighTotalPressureRatio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

### normalShockMachFromPressureRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

### normalShockMachFromDensityRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

### normalShockMachFromTemperatureRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

### normalShockMachFromTotalPressureRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

### normalShockMachFromDownstreamMach

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

### fannoMachFromTemperatureRatio

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

### fannoMachFromPressureRatio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

### rayleighMachFromPressureRatio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

### fannoMachFromFrictionParameter

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

### fannoMachFromTotalPressureRatio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

### rayleighMachFromTotalTemperatureRatio

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

### rayleighMachFromTotalPressureRatio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

### obliqueShockWaveAngle

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

### nozzlePressureRatios

**In plain words:** Gives the three exit pressure ratios p/p0 that mark the regimes of a convergent-divergent nozzle.

### nozzleShockLocation

**In plain words:** Finds the normal shock inside the divergent part of a choked nozzle.

### isothermalWorkCompression

**In plain words:** Gives the work to compress a gas at constant temperature.

### isentropicWorkCompression

**In plain words:** Gives the work to compress a gas along an isentrope, with the compressor efficiency.

### isentropicTRiseCompression

**In plain words:** Gives the outlet temperature of a compressor.

### polytropicExponent

**In plain words:** Gives the polytropic exponent from the polytropic efficiency.

### polytropicEfficiencyFromExponent

**In plain words:** Gives the polytropic efficiency from the exponent (inverse of `polytropic_exponent`).

### isentropicEfficiencyFromPolytropic

**In plain words:** Gives the isentropic efficiency of a compressor from its polytropic efficiency.

### polytropicEfficiencyFromIsentropic

**In plain words:** Gives the polytropic efficiency from the isentropic efficiency.

### compressionPower

**In plain words:** Gives the compressor power from the work per mole and the molar flow.

### compressionPowerMass

**In plain words:** Gives the compressor power from the work per mole, the molar mass and the mass flow.

### nozzleRegime

**In plain words:** Tells how a convergent-divergent nozzle runs at a given back pressure: subsonic, shock inside, overexpanded, design or underexpanded.

### pipelineFlow

**In plain words:** Gives the gas flow in a long pipeline from the named formula (Weymouth, Panhandle A and B, Spitzglass high pressure, Oliphant, Fritzsche, Muller or IGT).

### pipelineFlowAll

**In plain words:** Gives the flow of all eight formulas at once, in the order of the enum, so you see how far they differ.

### pipelineInletPressure

**In plain words:** Gives the inlet pressure that carries a given flow with a given outlet pressure.

### pipelineOutletPressure

**In plain words:** Gives the outlet pressure that results from a given flow and inlet pressure.

### pipelineLength

**In plain words:** Gives the pipe length that carries a given flow between two pressures.

### pipelineDiameter

**In plain words:** Gives the inner diameter that carries a given flow between two pressures.

### isothermalChokePressureRatio

**In plain words:** Tells you how far the pressure can fall along a long pipe at constant temperature before the flow reaches its maximum.

### isothermalMassFlux

**In plain words:** Tells you how much gas per area flows through a long pipe at constant temperature when you know the pressure at both ends.

### isothermalOutletPressure

**In plain words:** Tells you the pressure at the end of a long pipe at constant temperature when you know the inlet pressure and the mass flux.

### isothermalInletPressure

**In plain words:** Tells you the pressure at the start of a long pipe at constant temperature when you know the outlet pressure and the mass flux.

### adiabaticMassFlux

**In plain words:** Tells you how much gas per area flows through a long insulated pipe when you know the pressure at both ends and the gas state at the start. It also gives the Mach numbers at both ends. Only the subsonic branch is solved.

### volumetricFlowAtReference

**In plain words:** Turns a mass flow of gas into the volume flow at a pressure and temperature that you choose.

### isentropicTemperatureRatioU

**In plain words:** Gives the same temperature ratio as [isentropic_temperature_ratio](#isentropic_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

### isentropicTemperatureRatioPropagate

**In plain words:** Gives the same temperature ratio as [isentropic_temperature_ratio](#isentropic_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicPressureRatioU

**In plain words:** Gives the same pressure ratio as [isentropic_pressure_ratio](#isentropic_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

### isentropicPressureRatioPropagate

**In plain words:** Gives the same pressure ratio as [isentropic_pressure_ratio](#isentropic_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicDensityRatioU

**In plain words:** Gives the same density ratio as [isentropic_density_ratio](#isentropic_density_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

### isentropicDensityRatioPropagate

**In plain words:** Gives the same density ratio as [isentropic_density_ratio](#isentropic_density_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicAreaRatioU

**In plain words:** Gives the same area ratio as [isentropic_area_ratio](#isentropic_area_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

### isentropicAreaRatioPropagate

**In plain words:** Gives the same area ratio as [isentropic_area_ratio](#isentropic_area_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicMachFromTemperatureRatioU

**In plain words:** Gives the same Mach number as [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the stagnation temperature ratio is a measured number.

### isentropicMachFromTemperatureRatioPropagate

**In plain words:** Gives the same Mach number as [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicMachFromPressureRatioU

**In plain words:** Gives the same Mach number as [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) (isentropic mach from pressure ratio) and also the standard deviation from the standard deviations of gamma and of the pressure ratio p0/p. The slope is exact and is not finite at ratio = 1, where the call gives an error.

### isentropicMachFromPressureRatioPropagate

**In plain words:** Gives the same Mach number as [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) (isentropic mach from pressure ratio) from arrays of values and standard deviations of gamma and of the pressure ratio p0/p, with an optional correlation. The slope is not finite at ratio = 1, where the call gives an error.

### isentropicMachFromDensityRatioU

**In plain words:** Gives the same result as [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio) (isentropic mach from density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

### isentropicMachFromDensityRatioPropagate

**In plain words:** Gives the same result as [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio) (isentropic mach from density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### isentropicMachFromAreaRatioU

**In plain words:** Gives the same result as [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) (isentropic mach from area ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

### isentropicMachFromAreaRatioPropagate

**In plain words:** Gives the same result as [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) (isentropic mach from area ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockMachU

**In plain words:** Gives the same result as [normal_shock_mach](#normal_shock_mach) (downstream Mach number) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### normalShockMachPropagate

**In plain words:** Gives the same result as [normal_shock_mach](#normal_shock_mach) (downstream Mach number) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockPressureRatioU

**In plain words:** Gives the same result as [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) (static pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### normalShockPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) (static pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockDensityRatioU

**In plain words:** Gives the same result as [normal_shock_density_ratio](#normal_shock_density_ratio) (density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### normalShockDensityRatioPropagate

**In plain words:** Gives the same result as [normal_shock_density_ratio](#normal_shock_density_ratio) (density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockTemperatureRatioU

**In plain words:** Gives the same result as [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) (temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### normalShockTemperatureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) (temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockTotalPressureRatioU

**In plain words:** Gives the same result as [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) (total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### normalShockTotalPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) (total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockPitotRatioU

**In plain words:** Gives the same result as [normal_shock_pitot_ratio](#normal_shock_pitot_ratio) (Pitot pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### normalShockPitotRatioPropagate

**In plain words:** Gives the same result as [normal_shock_pitot_ratio](#normal_shock_pitot_ratio) (Pitot pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockDeflectionU

**In plain words:** Gives the same result as [oblique_shock_deflection](#oblique_shock_deflection) (deflection) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

### obliqueShockDeflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_deflection](#oblique_shock_deflection) (deflection) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockDownstreamMachU

**In plain words:** Gives the same result as [oblique_shock_downstream_mach](#oblique_shock_downstream_mach) (downstream mach) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

### obliqueShockDownstreamMachPropagate

**In plain words:** Gives the same result as [oblique_shock_downstream_mach](#oblique_shock_downstream_mach) (downstream mach) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockMaxDeflectionU

**In plain words:** Gives the same result as [oblique_shock_max_deflection](#oblique_shock_max_deflection) (largest attached deflection (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### obliqueShockMaxDeflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_max_deflection](#oblique_shock_max_deflection) (largest attached deflection (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockMaxDeflectionWaveAngleU

**In plain words:** Gives the same result as [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) (the wave angle of the largest attached deflection (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### obliqueShockMaxDeflectionWaveAnglePropagate

**In plain words:** Gives the same result as [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) (the wave angle of the largest attached deflection (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockSonicWaveAngleU

**In plain words:** Gives the same result as [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) (the wave angle at which the flow behind the shock is at Mach 1 (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### obliqueShockSonicWaveAnglePropagate

**In plain words:** Gives the same result as [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) (the wave angle at which the flow behind the shock is at Mach 1 (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockSonicDeflectionU

**In plain words:** Gives the same result as [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) (the deflection at which the flow behind the shock is at Mach 1 (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### obliqueShockSonicDeflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) (the deflection at which the flow behind the shock is at Mach 1 (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### prandtlMeyerAngleU

**In plain words:** Gives the same result as [prandtl_meyer_angle](#prandtl_meyer_angle) (the Prandtl-Meyer angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### prandtlMeyerAnglePropagate

**In plain words:** Gives the same result as [prandtl_meyer_angle](#prandtl_meyer_angle) (the Prandtl-Meyer angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### prandtlMeyerMaxAngleU

**In plain words:** Gives the same result as [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) (the largest Prandtl-Meyer angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma are measured numbers.

### prandtlMeyerMaxAnglePropagate

**In plain words:** Gives the same result as [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) (the largest Prandtl-Meyer angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### prandtlMeyerMachU

**In plain words:** Gives the same result as [prandtl_meyer_mach](#prandtl_meyer_mach) (the Mach number for a Prandtl-Meyer angle) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, nu are measured numbers.

### prandtlMeyerMachPropagate

**In plain words:** Gives the same result as [prandtl_meyer_mach](#prandtl_meyer_mach) (the Mach number for a Prandtl-Meyer angle) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### expansionFanMachU

**In plain words:** Gives the same result as [expansion_fan_mach](#expansion_fan_mach) (the Mach number after an expansion turn) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, turn are measured numbers.

### expansionFanMachPropagate

**In plain words:** Gives the same result as [expansion_fan_mach](#expansion_fan_mach) (the Mach number after an expansion turn) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### machAngleU

**In plain words:** Gives the same result as [mach_angle](#mach_angle) (the Mach angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when mach are measured numbers.

### machAnglePropagate

**In plain words:** Gives the same result as [mach_angle](#mach_angle) (the Mach angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoTemperatureRatioU

**In plain words:** Gives the same temperature ratio as [fanno_temperature_ratio](#fanno_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

### fannoTemperatureRatioPropagate

**In plain words:** Gives the same temperature ratio as [fanno_temperature_ratio](#fanno_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoPressureRatioU

**In plain words:** Gives the same pressure ratio as [fanno_pressure_ratio](#fanno_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

### fannoPressureRatioPropagate

**In plain words:** Gives the same pressure ratio as [fanno_pressure_ratio](#fanno_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoDensityRatioU

**In plain words:** Gives the same density ratio as [fanno_density_ratio](#fanno_density_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

### fannoDensityRatioPropagate

**In plain words:** Gives the same density ratio as [fanno_density_ratio](#fanno_density_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoVelocityRatioU

**In plain words:** Gives the same velocity ratio as [fanno_velocity_ratio](#fanno_velocity_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

### fannoVelocityRatioPropagate

**In plain words:** Gives the same velocity ratio as [fanno_velocity_ratio](#fanno_velocity_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoTotalPressureRatioU

**In plain words:** Gives the same total pressure ratio as [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

### fannoTotalPressureRatioPropagate

**In plain words:** Gives the same total pressure ratio as [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoFrictionParameterU

**In plain words:** Gives the same friction parameter as [fanno_friction_parameter](#fanno_friction_parameter) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

### fannoFrictionParameterPropagate

**In plain words:** Gives the same friction parameter as [fanno_friction_parameter](#fanno_friction_parameter) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighPressureRatioU

**In plain words:** Gives the same result as [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) (the pressure ratio p/p*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### rayleighPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) (the pressure ratio p/p*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighTemperatureRatioU

**In plain words:** Gives the same result as [rayleigh_temperature_ratio](#rayleigh_temperature_ratio) (the temperature ratio T/T*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### rayleighTemperatureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_temperature_ratio](#rayleigh_temperature_ratio) (the temperature ratio T/T*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighDensityRatioU

**In plain words:** Gives the same result as [rayleigh_density_ratio](#rayleigh_density_ratio) (the density ratio rho/rho*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### rayleighDensityRatioPropagate

**In plain words:** Gives the same result as [rayleigh_density_ratio](#rayleigh_density_ratio) (the density ratio rho/rho*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighVelocityRatioU

**In plain words:** Gives the same result as [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) (the velocity ratio V/V*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### rayleighVelocityRatioPropagate

**In plain words:** Gives the same result as [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) (the velocity ratio V/V*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighTotalTemperatureRatioU

**In plain words:** Gives the same result as [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) (the total temperature ratio T0/T0*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### rayleighTotalTemperatureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) (the total temperature ratio T0/T0*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighTotalPressureRatioU

**In plain words:** Gives the same result as [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) (the total pressure ratio p0/p0*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

### rayleighTotalPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) (the total pressure ratio p0/p0*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockMachFromPressureRatioU

**In plain words:** Gives the same result as [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) (normal shock mach from pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

### normalShockMachFromPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) (normal shock mach from pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockMachFromDensityRatioU

**In plain words:** Gives the same result as [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) (normal shock mach from density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

### normalShockMachFromDensityRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) (normal shock mach from density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockMachFromTemperatureRatioU

**In plain words:** Gives the same result as [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) (normal shock mach from temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

### normalShockMachFromTemperatureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) (normal shock mach from temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockMachFromTotalPressureRatioU

**In plain words:** Gives the same result as [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) (normal shock mach from total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

### normalShockMachFromTotalPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) (normal shock mach from total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### normalShockMachFromDownstreamMachU

**In plain words:** Gives the same result as [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) (normal shock mach from downstream mach) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach2 are measured numbers.

### normalShockMachFromDownstreamMachPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) (normal shock mach from downstream mach) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoMachFromTemperatureRatioU

**In plain words:** Gives the same Mach number as [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the temperature ratio is a measured number.

### fannoMachFromTemperatureRatioPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoMachFromPressureRatioU

**In plain words:** Gives the same Mach number as [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the pressure ratio is a measured number.

### fannoMachFromPressureRatioPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighMachFromPressureRatioU

**In plain words:** Gives the same result as [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) (the Mach number from the pressure ratio p/p*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

### rayleighMachFromPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) (the Mach number from the pressure ratio p/p*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoMachFromFrictionParameterU

**In plain words:** Gives the same Mach number as [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the friction parameter is a measured number.

### fannoMachFromFrictionParameterPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### fannoMachFromTotalPressureRatioU

**In plain words:** Gives the same Mach number as [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the total pressure ratio is a measured number.

### fannoMachFromTotalPressureRatioPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighMachFromTotalTemperatureRatioU

**In plain words:** Gives the same result as [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) (the Mach number from the total temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

### rayleighMachFromTotalTemperatureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) (the Mach number from the total temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### rayleighMachFromTotalPressureRatioU

**In plain words:** Gives the same result as [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) (the Mach number from the total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

### rayleighMachFromTotalPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) (the Mach number from the total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockWaveAngleU

**In plain words:** Gives the same result as [oblique_shock_wave_angle](#oblique_shock_wave_angle) (the wave angle (radians) for a deflection) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, theta are measured numbers.

### obliqueShockWaveAnglePropagate

**In plain words:** Gives the same result as [oblique_shock_wave_angle](#oblique_shock_wave_angle) (the wave angle (radians) for a deflection) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### conicalShockFlowTaylorMaccollU

**In plain words:** Gives the same result as [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll) (the cone angle, surface Mach number and surface pressure ratio of a conical shock) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

### conicalShockFlowTaylorMaccollPropagate

**In plain words:** Gives the same result as [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll) (the cone angle, surface Mach number and surface pressure ratio of a conical shock) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### conicalShockMaxConeAngleTaylorMaccollU

**In plain words:** Gives the same result as [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll) (the largest attached cone half angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

### conicalShockMaxConeAngleTaylorMaccollPropagate

**In plain words:** Gives the same result as [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll) (the largest attached cone half angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### conicalShockWaveAngleTaylorMaccollU

**In plain words:** Gives the same result as [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll) (the wave angle of a conical shock (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

### conicalShockWaveAngleTaylorMaccollPropagate

**In plain words:** Gives the same result as [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll) (the wave angle of a conical shock (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### shockPolarVelocityU

**In plain words:** Gives the same result as [shock_polar_velocity](#shock_polar_velocity) (the two velocity values of the shock polar) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

### shockPolarVelocityPropagate

**In plain words:** Gives the same result as [shock_polar_velocity](#shock_polar_velocity) (the two velocity values of the shock polar) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### shockPolarPressureU

**In plain words:** Gives the same result as [shock_polar_pressure](#shock_polar_pressure) (the deflection and the pressure ratio of the shock polar) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

### shockPolarPressurePropagate

**In plain words:** Gives the same result as [shock_polar_pressure](#shock_polar_pressure) (the deflection and the pressure ratio of the shock polar) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### obliqueShockRegularReflectionU

**In plain words:** Gives the same result as [oblique_shock_regular_reflection](#oblique_shock_regular_reflection) (the state after a regular reflection of an oblique shock) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, incident_beta are measured numbers.

### obliqueShockRegularReflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_regular_reflection](#oblique_shock_regular_reflection) (the state after a regular reflection of an oblique shock) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### endWallReflectedShockPressureRatioU

**In plain words:** Gives the same result as [end_wall_reflected_shock_pressure_ratio](#end_wall_reflected_shock_pressure_ratio) (the pressure ratio at the closed end of a tube) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, incident_mach are measured numbers.

### endWallReflectedShockPressureRatioPropagate

**In plain words:** Gives the same result as [end_wall_reflected_shock_pressure_ratio](#end_wall_reflected_shock_pressure_ratio) (the pressure ratio at the closed end of a tube) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### vibrationalGammaU

**In plain words:** Gives the same result as [vibrational_gamma](#vibrational_gamma) (the ratio of specific heats of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, temperature are measured numbers.

### vibrationalGammaPropagate

**In plain words:** Gives the same result as [vibrational_gamma](#vibrational_gamma) (the ratio of specific heats of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### vibrationalIsentropicMachU

**In plain words:** Gives the same result as [vibrational_isentropic_mach](#vibrational_isentropic_mach) (the Mach number from the static and the total temperature of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, total_temperature, temperature are measured numbers.

### vibrationalIsentropicMachPropagate

**In plain words:** Gives the same result as [vibrational_isentropic_mach](#vibrational_isentropic_mach) (the Mach number from the static and the total temperature of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### vibrationalIsentropicPressureRatioU

**In plain words:** Gives the same result as [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio) (the isentropic pressure ratio of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, total_temperature, temperature are measured numbers.

### vibrationalIsentropicPressureRatioPropagate

**In plain words:** Gives the same result as [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio) (the isentropic pressure ratio of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### vibrationalNormalShockU

**In plain words:** Gives the same result as [vibrational_normal_shock](#vibrational_normal_shock) (the three ratios across a normal shock in the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, mach, temperature are measured numbers.

### vibrationalNormalShockPropagate

**In plain words:** Gives the same result as [vibrational_normal_shock](#vibrational_normal_shock) (the three ratios across a normal shock in the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

### conicalShockFlowTaylorMaccoll

**In plain words:** Tells you the cone shape and surface flow that fit a known shock angle around a sharp cone pointed into the flow.

### conicalShockMaxConeAngleTaylorMaccoll

**In plain words:** Tells you the widest sharp cone whose shock can remain attached at the given speed.

### conicalShockWaveAngleTaylorMaccoll

**In plain words:** Tells you the shock angle around a sharp cone when you know the cone half angle.

### shockPolarVelocity

**In plain words:** Tells you the two parts of the speed behind a slanted shock so you can draw how the flow changes direction.

### shockPolarPressure

**In plain words:** Tells you the turn and pressure rise behind a slanted shock so you can draw the possible downstream states.

### obliqueShockRegularReflection

**In plain words:** Tells you the flow state after a slanted shock hits a flat wall and a second shock turns the flow back along the wall.

### endWallReflectedShockPressureRatio

**In plain words:** Tells you how much a moving shock raises the pressure again when it reflects from the closed end of a tube.

### vibrationalGamma

**In plain words:** Tells you how molecular vibration changes the way a hot gas stores heat.

### vibrationalIsentropicMach

**In plain words:** Tells you the speed of a hot gas from its temperature drop while allowing the molecules to store energy in vibration.

### vibrationalIsentropicPressureRatio

**In plain words:** Tells you how pressure changes between a hot gas at rest and the moving gas while allowing molecular vibration.

### vibrationalNormalShock

**In plain words:** Tells you the pressure, density and temperature rise across a normal shock when hot molecules can vibrate.

<!-- functions:end -->

## Not in this package

The C library has no whole-column (`bulk` or `batch`) call, so this package has none.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch

These three functions are for Rust code only. They are not in the C library.

## Release notes

- First release of the Swift package: Swift 6 on Linux, over the C library. Functions that throw, `Double` and `Float` forms, results with a standard deviation and a note, and typed errors. The parts for iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

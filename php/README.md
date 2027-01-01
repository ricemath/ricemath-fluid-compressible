# fluidcompressible, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/vb/README.md)

This library calculates high-speed gas flow. It handles one-dimensional perfect-gas flow with a constant ratio of specific heats, `gamma`. It covers nozzles, normal and oblique shocks, expansion fans, Fanno flow and Rayleigh flow, and pipe flow.

The package is `ricemath/fluid-compressible`, namespace `RiceMath\FluidCompressible`. It needs PHP 8.2 or newer with the `ffi` extension. It calls the C library of this project. It needs no other PHP package.

## Install

Build the C library and copy the `php/` folder. You need Rust (the `cargo` tool) and PHP 8.2 or newer. Run these commands from the repository root:

```sh
cargo build --release -p ricemath-fluid-compressible-capi
mkdir -p php/lib
cp target/release/libricemath_fluid_compressible_capi.so php/lib/
```

On macOS the file is a `.dylib`. On Windows the file is `ricemath_fluid_compressible_capi.dll`.

To use the package in your project, copy the `php/` folder into it and add a Composer path repository to your `composer.json`:

```json
{
    "repositories": [{"type": "path", "url": "./php"}],
    "require": {"ricemath/fluid-compressible": "*"}
}
```

Then run `composer update ricemath/fluid-compressible`. Without Composer, load the classes with `require 'php/src/autoload.php';`.

The loader looks for the C library in this order:

1. The file that the environment variable `RICEMATH_FLUID_COMPRESSIBLE_LIB` names.
2. The folder `php/lib/` of the package.
3. The search of the system (for example `LD_LIBRARY_PATH`).

When no place works, the exception lists each place that the loader tried.

### Enable FFI

The command line (CLI) of PHP enables the `ffi` extension by default. A web server does not: the default value of `ffi.enable` is `preload`. With that value, FFI works only in a preloaded script. Use one of these ways:

- Set `ffi.enable=1` in `php.ini`. This lets every script of the server use FFI. Do this only on a server that you control.
- Keep `ffi.enable=preload` and make a preload script with `opcache.preload=/path/to/preload.php`. In the script, load the package: `require '/path/to/php/src/autoload.php';` and call `RiceMath\FluidCompressible\Native::ffi();`. The library stays loaded for every request.

On the command line, run a script with `php -d ffi.enable=1 script.php` when your `php.ini` turns FFI off.

## Complete example

Save this as `example.php` in the repository folder:

```php
<?php
declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\FluidCompressible\FluidCompressible;
use RiceMath\FluidCompressible\FluidCompressibleException;
use RiceMath\FluidCompressible\Measured;

// The temperature ratio T0/T of air at Mach 2.
printf("%.4f\n", FluidCompressible::isentropicTemperatureRatio(1.4, 2.0));

// The same ratio, when gamma and the Mach number have a standard deviation.
$result = FluidCompressible::isentropicTemperatureRatioU(
    new Measured(1.4, 0.01),
    new Measured(2.0, 0.05),
);
printf("%.4f +- %.4f, note %d\n", $result->value, $result->stdDev, $result->note);

// An input outside its range throws an exception.
try {
    FluidCompressible::isentropicTemperatureRatio(1.0, 2.0);
} catch (FluidCompressibleException $error) {
    echo $error->kind->name, ': ', $error->field, "\n";
}
```

Run it from the repository folder:

```sh
php -d ffi.enable=1 example.php
```

Output:

```text
1.8000
1.8000 +- 0.0447, note 0
INVALID_INPUT: gamma
```

## Read an error

Every call returns a value or throws `FluidCompressibleException`. A call never returns an error number. The exception has these read-only fields:

- `kind`: an `ErrorKind` value. It is `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `BAD_STD_DEV`, `BAD_CORRELATION` or `UNAVAILABLE`.
- `field`: the name of the input that caused the error, for example `gamma`.
- `position`: the zero-based position of that input in the call. It is -1 when no input is meant.
- `reason`: a short text that says what is wrong.
- `status`: the encoded status code of the C library, for diagnostics.
- `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`: the other fields of the C error detail. `set` is a bit mask: bit 1 marks `expected`, bit 2 marks `found`, bit 4 marks `index`, bit 8 marks `expectedValue` and bit 16 marks `foundValue`. Read a value only when its bit is set.

`INVALID_INPUT` means that an input is outside its range. `NO_VALUE` means that no finite result exists for the inputs. `NO_CONVERGENCE` means that the solver did not converge. After an error you can make the next call at once: the library keeps no state between calls.

A vector with the wrong length does not reach the library. The call throws an `INVALID_INPUT` exception that names the vector.

## Numbers with a standard deviation

A function with a name that ends in `U` takes each real input as a `Measured` object (a `value` and a `stdDev`, the standard deviation). It returns a `MeasuredResult` with these fields:

- `value`: the result. It is the same number as the plain call gives.
- `stdDev`: the standard deviation of the result. It is the first-order result of the standard deviations of the inputs. The inputs are independent.
- `note`: a number. 0 means that there is nothing to report. A note of kind 1 (`near_limit`) means that an input plus or minus 2 standard deviations is near the limit of its range, so the first-order result may be poor. A note of kind 2 (`unavailable`) means that the result has no correct standard deviation, and `value` and `stdDev` are NaN. The note is not an error: the status is 0. Always read `note`.
- `noteText`: the text of the note.

A function with a name that ends in `Propagate` takes `values`, `stdDevs` and an optional `correlation` matrix as lists of numbers. The matrix has N by N numbers in row-major order, where N is the number of real inputs. With `null` the inputs are independent. A `regime` or `branch` code follows the matrix. The call returns a `PropagateResult` with `outputs` (a list of `MeasuredResult`), `gradient` (the derivative of each result by each input, row-major) and `covariance` (the covariance of the results, or `null` for a function with one result). A function with several results (for example `shockPolarVelocity`) returns a list of `MeasuredResult` from its `U` form.

The `F32` forms (for example `isentropicTemperatureRatioF32U`) calculate in `float` (32 bits). PHP numbers are always 64 bits, so you give and get PHP floats; the library rounds the inputs to 32 bits.

## Inputs and results

`gamma` is finite and greater than 1. Air is about 1.4. Mach numbers and all ratios have no unit. All angles are in radians. Pressure is in Pa, temperature in K, length in m, gas constant in J/(kg K) and mass flow in kg/s. A `regime` or `branch` argument is an `int`: use 0 for subsonic (regime) or weak (branch), and 1 for supersonic or strong.

All functions are static methods of the class `FluidCompressible`. Each plain function has a `float` form with the suffix `F32`, a form with a standard deviation (suffix `U` and `F32U`) and a form with a matrix (suffix `Propagate` and `F32Propagate`). A function with several results returns a list of numbers. The pipeline functions take a `PipelineInput` object.

## Functions

One line for each function. The `float` form and the forms with a standard deviation share the line of the plain function. This table is made from the C headers.

<!-- BEGIN GENERATED: function table -->

| Method | Inputs (unit) | Result (unit) | Other forms |
|---|---|---|---|
| `isentropicTemperatureRatio` | `gamma` (none), `mach` (none) | none | `isentropicTemperatureRatioF32`, `isentropicTemperatureRatioU`, `isentropicTemperatureRatioF32U`, `isentropicTemperatureRatioPropagate`, `isentropicTemperatureRatioF32Propagate` |
| `isentropicPressureRatio` | `gamma` (none), `mach` (none) | none | `isentropicPressureRatioF32`, `isentropicPressureRatioU`, `isentropicPressureRatioF32U`, `isentropicPressureRatioPropagate`, `isentropicPressureRatioF32Propagate` |
| `isentropicDensityRatio` | `gamma` (none), `mach` (none) | none | `isentropicDensityRatioF32`, `isentropicDensityRatioU`, `isentropicDensityRatioF32U`, `isentropicDensityRatioPropagate`, `isentropicDensityRatioF32Propagate` |
| `isentropicAreaRatio` | `gamma` (none), `mach` (none) | none | `isentropicAreaRatioF32`, `isentropicAreaRatioU`, `isentropicAreaRatioF32U`, `isentropicAreaRatioPropagate`, `isentropicAreaRatioF32Propagate` |
| `isentropicMachFromTemperatureRatio` | `gamma` (none), `ratio` (none) | none | `isentropicMachFromTemperatureRatioF32`, `isentropicMachFromTemperatureRatioU`, `isentropicMachFromTemperatureRatioF32U`, `isentropicMachFromTemperatureRatioPropagate`, `isentropicMachFromTemperatureRatioF32Propagate` |
| `isentropicMachFromPressureRatio` | `gamma` (none), `ratio` (none) | none | `isentropicMachFromPressureRatioF32`, `isentropicMachFromPressureRatioU`, `isentropicMachFromPressureRatioF32U`, `isentropicMachFromPressureRatioPropagate`, `isentropicMachFromPressureRatioF32Propagate` |
| `isentropicMachFromDensityRatio` | `gamma` (none), `ratio` (none) | none | `isentropicMachFromDensityRatioF32`, `isentropicMachFromDensityRatioU`, `isentropicMachFromDensityRatioF32U`, `isentropicMachFromDensityRatioPropagate`, `isentropicMachFromDensityRatioF32Propagate` |
| `isentropicMachFromAreaRatio` | `gamma` (none), `ratio` (none), `regime` (code) | none | `isentropicMachFromAreaRatioF32`, `isentropicMachFromAreaRatioU`, `isentropicMachFromAreaRatioF32U`, `isentropicMachFromAreaRatioPropagate`, `isentropicMachFromAreaRatioF32Propagate` |
| `normalShockMach` | `gamma` (none), `mach` (none) | none | `normalShockMachF32`, `normalShockMachU`, `normalShockMachF32U`, `normalShockMachPropagate`, `normalShockMachF32Propagate` |
| `normalShockPressureRatio` | `gamma` (none), `mach` (none) | none | `normalShockPressureRatioF32`, `normalShockPressureRatioU`, `normalShockPressureRatioF32U`, `normalShockPressureRatioPropagate`, `normalShockPressureRatioF32Propagate` |
| `normalShockDensityRatio` | `gamma` (none), `mach` (none) | none | `normalShockDensityRatioF32`, `normalShockDensityRatioU`, `normalShockDensityRatioF32U`, `normalShockDensityRatioPropagate`, `normalShockDensityRatioF32Propagate` |
| `normalShockTemperatureRatio` | `gamma` (none), `mach` (none) | none | `normalShockTemperatureRatioF32`, `normalShockTemperatureRatioU`, `normalShockTemperatureRatioF32U`, `normalShockTemperatureRatioPropagate`, `normalShockTemperatureRatioF32Propagate` |
| `normalShockTotalPressureRatio` | `gamma` (none), `mach` (none) | none | `normalShockTotalPressureRatioF32`, `normalShockTotalPressureRatioU`, `normalShockTotalPressureRatioF32U`, `normalShockTotalPressureRatioPropagate`, `normalShockTotalPressureRatioF32Propagate` |
| `normalShockPitotRatio` | `gamma` (none), `mach` (none) | none | `normalShockPitotRatioF32`, `normalShockPitotRatioU`, `normalShockPitotRatioF32U`, `normalShockPitotRatioPropagate`, `normalShockPitotRatioF32Propagate` |
| `obliqueShockDeflection` | `gamma` (none), `mach` (none), `beta` (rad) | rad | `obliqueShockDeflectionF32`, `obliqueShockDeflectionU`, `obliqueShockDeflectionF32U`, `obliqueShockDeflectionPropagate`, `obliqueShockDeflectionF32Propagate` |
| `obliqueShockDownstreamMach` | `gamma` (none), `mach` (none), `beta` (rad) | none | `obliqueShockDownstreamMachF32`, `obliqueShockDownstreamMachU`, `obliqueShockDownstreamMachF32U`, `obliqueShockDownstreamMachPropagate`, `obliqueShockDownstreamMachF32Propagate` |
| `obliqueShockMaxDeflection` | `gamma` (none), `mach` (none) | rad | `obliqueShockMaxDeflectionF32`, `obliqueShockMaxDeflectionU`, `obliqueShockMaxDeflectionF32U`, `obliqueShockMaxDeflectionPropagate`, `obliqueShockMaxDeflectionF32Propagate` |
| `obliqueShockMaxDeflectionWaveAngle` | `gamma` (none), `mach` (none) | rad | `obliqueShockMaxDeflectionWaveAngleF32`, `obliqueShockMaxDeflectionWaveAngleU`, `obliqueShockMaxDeflectionWaveAngleF32U`, `obliqueShockMaxDeflectionWaveAnglePropagate`, `obliqueShockMaxDeflectionWaveAngleF32Propagate` |
| `obliqueShockSonicWaveAngle` | `gamma` (none), `mach` (none) | rad | `obliqueShockSonicWaveAngleF32`, `obliqueShockSonicWaveAngleU`, `obliqueShockSonicWaveAngleF32U`, `obliqueShockSonicWaveAnglePropagate`, `obliqueShockSonicWaveAngleF32Propagate` |
| `obliqueShockSonicDeflection` | `gamma` (none), `mach` (none) | rad | `obliqueShockSonicDeflectionF32`, `obliqueShockSonicDeflectionU`, `obliqueShockSonicDeflectionF32U`, `obliqueShockSonicDeflectionPropagate`, `obliqueShockSonicDeflectionF32Propagate` |
| `prandtlMeyerAngle` | `gamma` (none), `mach` (none) | rad | `prandtlMeyerAngleF32`, `prandtlMeyerAngleU`, `prandtlMeyerAngleF32U`, `prandtlMeyerAnglePropagate`, `prandtlMeyerAngleF32Propagate` |
| `prandtlMeyerMaxAngle` | `gamma` (none) | rad | `prandtlMeyerMaxAngleF32`, `prandtlMeyerMaxAngleU`, `prandtlMeyerMaxAngleF32U`, `prandtlMeyerMaxAnglePropagate`, `prandtlMeyerMaxAngleF32Propagate` |
| `prandtlMeyerMach` | `gamma` (none), `nu` (rad) | none | `prandtlMeyerMachF32`, `prandtlMeyerMachU`, `prandtlMeyerMachF32U`, `prandtlMeyerMachPropagate`, `prandtlMeyerMachF32Propagate` |
| `expansionFanMach` | `gamma` (none), `mach` (none), `turn` (rad) | none | `expansionFanMachF32`, `expansionFanMachU`, `expansionFanMachF32U`, `expansionFanMachPropagate`, `expansionFanMachF32Propagate` |
| `machAngle` | `mach` (none) | rad | `machAngleF32`, `machAngleU`, `machAngleF32U`, `machAnglePropagate`, `machAngleF32Propagate` |
| `fannoTemperatureRatio` | `gamma` (none), `mach` (none) | none | `fannoTemperatureRatioF32`, `fannoTemperatureRatioU`, `fannoTemperatureRatioF32U`, `fannoTemperatureRatioPropagate`, `fannoTemperatureRatioF32Propagate` |
| `fannoPressureRatio` | `gamma` (none), `mach` (none) | none | `fannoPressureRatioF32`, `fannoPressureRatioU`, `fannoPressureRatioF32U`, `fannoPressureRatioPropagate`, `fannoPressureRatioF32Propagate` |
| `fannoDensityRatio` | `gamma` (none), `mach` (none) | none | `fannoDensityRatioF32`, `fannoDensityRatioU`, `fannoDensityRatioF32U`, `fannoDensityRatioPropagate`, `fannoDensityRatioF32Propagate` |
| `fannoVelocityRatio` | `gamma` (none), `mach` (none) | none | `fannoVelocityRatioF32`, `fannoVelocityRatioU`, `fannoVelocityRatioF32U`, `fannoVelocityRatioPropagate`, `fannoVelocityRatioF32Propagate` |
| `fannoTotalPressureRatio` | `gamma` (none), `mach` (none) | none | `fannoTotalPressureRatioF32`, `fannoTotalPressureRatioU`, `fannoTotalPressureRatioF32U`, `fannoTotalPressureRatioPropagate`, `fannoTotalPressureRatioF32Propagate` |
| `fannoFrictionParameter` | `gamma` (none), `mach` (none) | none | `fannoFrictionParameterF32`, `fannoFrictionParameterU`, `fannoFrictionParameterF32U`, `fannoFrictionParameterPropagate`, `fannoFrictionParameterF32Propagate` |
| `rayleighPressureRatio` | `gamma` (none), `mach` (none) | none | `rayleighPressureRatioF32`, `rayleighPressureRatioU`, `rayleighPressureRatioF32U`, `rayleighPressureRatioPropagate`, `rayleighPressureRatioF32Propagate` |
| `rayleighTemperatureRatio` | `gamma` (none), `mach` (none) | none | `rayleighTemperatureRatioF32`, `rayleighTemperatureRatioU`, `rayleighTemperatureRatioF32U`, `rayleighTemperatureRatioPropagate`, `rayleighTemperatureRatioF32Propagate` |
| `rayleighDensityRatio` | `gamma` (none), `mach` (none) | none | `rayleighDensityRatioF32`, `rayleighDensityRatioU`, `rayleighDensityRatioF32U`, `rayleighDensityRatioPropagate`, `rayleighDensityRatioF32Propagate` |
| `rayleighVelocityRatio` | `gamma` (none), `mach` (none) | none | `rayleighVelocityRatioF32`, `rayleighVelocityRatioU`, `rayleighVelocityRatioF32U`, `rayleighVelocityRatioPropagate`, `rayleighVelocityRatioF32Propagate` |
| `rayleighTotalTemperatureRatio` | `gamma` (none), `mach` (none) | none | `rayleighTotalTemperatureRatioF32`, `rayleighTotalTemperatureRatioU`, `rayleighTotalTemperatureRatioF32U`, `rayleighTotalTemperatureRatioPropagate`, `rayleighTotalTemperatureRatioF32Propagate` |
| `rayleighTotalPressureRatio` | `gamma` (none), `mach` (none) | none | `rayleighTotalPressureRatioF32`, `rayleighTotalPressureRatioU`, `rayleighTotalPressureRatioF32U`, `rayleighTotalPressureRatioPropagate`, `rayleighTotalPressureRatioF32Propagate` |
| `normalShockMachFromPressureRatio` | `gamma` (none), `ratio` (none) | none | `normalShockMachFromPressureRatioF32`, `normalShockMachFromPressureRatioU`, `normalShockMachFromPressureRatioF32U`, `normalShockMachFromPressureRatioPropagate`, `normalShockMachFromPressureRatioF32Propagate` |
| `normalShockMachFromDensityRatio` | `gamma` (none), `ratio` (none) | none | `normalShockMachFromDensityRatioF32`, `normalShockMachFromDensityRatioU`, `normalShockMachFromDensityRatioF32U`, `normalShockMachFromDensityRatioPropagate`, `normalShockMachFromDensityRatioF32Propagate` |
| `normalShockMachFromTemperatureRatio` | `gamma` (none), `ratio` (none) | none | `normalShockMachFromTemperatureRatioF32`, `normalShockMachFromTemperatureRatioU`, `normalShockMachFromTemperatureRatioF32U`, `normalShockMachFromTemperatureRatioPropagate`, `normalShockMachFromTemperatureRatioF32Propagate` |
| `normalShockMachFromTotalPressureRatio` | `gamma` (none), `ratio` (none) | none | `normalShockMachFromTotalPressureRatioF32`, `normalShockMachFromTotalPressureRatioU`, `normalShockMachFromTotalPressureRatioF32U`, `normalShockMachFromTotalPressureRatioPropagate`, `normalShockMachFromTotalPressureRatioF32Propagate` |
| `normalShockMachFromDownstreamMach` | `gamma` (none), `mach2` (none) | none | `normalShockMachFromDownstreamMachF32`, `normalShockMachFromDownstreamMachU`, `normalShockMachFromDownstreamMachF32U`, `normalShockMachFromDownstreamMachPropagate`, `normalShockMachFromDownstreamMachF32Propagate` |
| `fannoMachFromTemperatureRatio` | `gamma` (none), `ratio` (none) | none | `fannoMachFromTemperatureRatioF32`, `fannoMachFromTemperatureRatioU`, `fannoMachFromTemperatureRatioF32U`, `fannoMachFromTemperatureRatioPropagate`, `fannoMachFromTemperatureRatioF32Propagate` |
| `fannoMachFromPressureRatio` | `gamma` (none), `ratio` (none) | none | `fannoMachFromPressureRatioF32`, `fannoMachFromPressureRatioU`, `fannoMachFromPressureRatioF32U`, `fannoMachFromPressureRatioPropagate`, `fannoMachFromPressureRatioF32Propagate` |
| `rayleighMachFromPressureRatio` | `gamma` (none), `ratio` (none) | none | `rayleighMachFromPressureRatioF32`, `rayleighMachFromPressureRatioU`, `rayleighMachFromPressureRatioF32U`, `rayleighMachFromPressureRatioPropagate`, `rayleighMachFromPressureRatioF32Propagate` |
| `fannoMachFromFrictionParameter` | `gamma` (none), `value` (none), `regime` (code) | none | `fannoMachFromFrictionParameterF32`, `fannoMachFromFrictionParameterU`, `fannoMachFromFrictionParameterF32U`, `fannoMachFromFrictionParameterPropagate`, `fannoMachFromFrictionParameterF32Propagate` |
| `fannoMachFromTotalPressureRatio` | `gamma` (none), `ratio` (none), `regime` (code) | none | `fannoMachFromTotalPressureRatioF32`, `fannoMachFromTotalPressureRatioU`, `fannoMachFromTotalPressureRatioF32U`, `fannoMachFromTotalPressureRatioPropagate`, `fannoMachFromTotalPressureRatioF32Propagate` |
| `rayleighMachFromTotalTemperatureRatio` | `gamma` (none), `ratio` (none), `regime` (code) | none | `rayleighMachFromTotalTemperatureRatioF32`, `rayleighMachFromTotalTemperatureRatioU`, `rayleighMachFromTotalTemperatureRatioF32U`, `rayleighMachFromTotalTemperatureRatioPropagate`, `rayleighMachFromTotalTemperatureRatioF32Propagate` |
| `rayleighMachFromTotalPressureRatio` | `gamma` (none), `ratio` (none), `regime` (code) | none | `rayleighMachFromTotalPressureRatioF32`, `rayleighMachFromTotalPressureRatioU`, `rayleighMachFromTotalPressureRatioF32U`, `rayleighMachFromTotalPressureRatioPropagate`, `rayleighMachFromTotalPressureRatioF32Propagate` |
| `obliqueShockWaveAngle` | `gamma` (none), `mach` (none), `theta` (rad), `branch` (code) | rad | `obliqueShockWaveAngleF32`, `obliqueShockWaveAngleU`, `obliqueShockWaveAngleF32U`, `obliqueShockWaveAnglePropagate`, `obliqueShockWaveAngleF32Propagate` |
| `errorKind` | `code` | number | none |
| `errorKindName` | `code` | text | none |
| `statusName` | `status` | text | none |
| `version` | none | text | none |
| `nozzleMassFlowParameter` | `mach` (none), `k` (none) | see the functions page | `nozzleMassFlowParameterF32` |
| `nozzleChokedFlowParameter` | `k` (none) | see the functions page | `nozzleChokedFlowParameterF32` |
| `nozzleMassFlow` | `area` (m^2), `mach` (none), `p0` (Pa), `t0` (K), `k` (none), `r` (J/(kg K)) | kg/s | `nozzleMassFlowF32` |
| `nozzleChokedMassFlow` | `throat_area` (m^2), `p0` (Pa), `t0` (K), `k` (none), `r` (J/(kg K)) | kg/s | `nozzleChokedMassFlowF32` |
| `nozzleThroatAreaForMassFlow` | `mdot` (kg/s), `p0` (Pa), `t0` (K), `k` (none), `r` (J/(kg K)) | m^2 | `nozzleThroatAreaForMassFlowF32` |
| `nozzleCriticalPressureRatio` | `k` (none) | none | `nozzleCriticalPressureRatioF32` |
| `nozzleThrustCoefficient` | `area_ratio` (none), `ambient_pressure_ratio` (none), `k` (none) | see the functions page | `nozzleThrustCoefficientF32` |
| `nozzleThrust` | `throat_area` (m^2), `p0` (Pa), `coefficient` (none) | N | `nozzleThrustF32` |
| `nozzleCharacteristicVelocity` | `t0` (K), `k` (none), `r` (J/(kg K)) | m/s | `nozzleCharacteristicVelocityF32` |
| `nozzleSpecificImpulse` | `thrust_coefficient` (none), `characteristic_velocity` (m/s) | s | `nozzleSpecificImpulseF32` |
| `nozzleDischargeMassFlow` | `area` (m^2), `p0` (Pa), `t0` (K), `back_pressure` (Pa), `k` (none), `r` (J/(kg K)), `discharge_coefficient` (none) | kg/s and a flag | `nozzleDischargeMassFlowF32` |
| `nozzlePressureRatios` | `area_ratio` (none), `k` (none) | 3 ratios, no unit | `nozzlePressureRatiosF32` |
| `nozzleShockLocation` | `area_ratio` (none), `back_pressure_ratio` (none), `k` (none) | Mach, area ratio, Mach, pressure ratio: no unit | `nozzleShockLocationF32` |
| `isothermalWorkCompression` | `p1` (Pa), `p2` (Pa), `t` (K), `z` (none) | J/mol | `isothermalWorkCompressionF32` |
| `isentropicWorkCompression` | `t1` (K), `k` (none), `p1` (Pa), `p2` (Pa), `z` (none), `eta` (none) | J/mol | `isentropicWorkCompressionF32` |
| `isentropicTRiseCompression` | `t1` (K), `p1` (Pa), `p2` (Pa), `k` (none), `eta` (none) | K | `isentropicTRiseCompressionF32` |
| `polytropicExponent` | `k` (none), `eta_p` (none) | none | `polytropicExponentF32` |
| `polytropicEfficiencyFromExponent` | `k` (none), `n` (none) | none | `polytropicEfficiencyFromExponentF32` |
| `isentropicEfficiencyFromPolytropic` | `pressure_ratio` (none), `k` (none), `eta_p` (none) | none | `isentropicEfficiencyFromPolytropicF32` |
| `polytropicEfficiencyFromIsentropic` | `pressure_ratio` (none), `k` (none), `eta_s` (none) | none | `polytropicEfficiencyFromIsentropicF32` |
| `compressionPower` | `work_per_mol` (J/mol), `molar_flow` (mol/s) | W | `compressionPowerF32` |
| `compressionPowerMass` | `work_per_mol` (J/mol), `molar_mass` (kg/mol), `mass_flow` (kg/s) | W | `compressionPowerMassF32` |
| `nozzleRegime` | `area_ratio` (none), `back_pressure_ratio` (none), `k` (none) | code | `nozzleRegimeF32` |
| `pipelineFlow` | `formula` (code), `input` (pipeline input) | flow of the formula | `pipelineFlowF32` |
| `pipelineFlowAll` | `input` (pipeline input) | 8 flows of the formulas | `pipelineFlowAllF32` |
| `pipelineInletPressure` | `formula` (code), `input` (pipeline input), `q` (flow of the pipeline formula) | Pa | `pipelineInletPressureF32` |
| `pipelineOutletPressure` | `formula` (code), `input` (pipeline input), `q` (flow of the pipeline formula) | Pa | `pipelineOutletPressureF32` |
| `pipelineLength` | `formula` (code), `input` (pipeline input), `q` (flow of the pipeline formula) | m | `pipelineLengthF32` |
| `pipelineDiameter` | `formula` (code), `input` (pipeline input), `q` (flow of the pipeline formula) | m | `pipelineDiameterF32` |
| `isothermalChokePressureRatio` | `loss` (none) | none | `isothermalChokePressureRatioF32` |
| `isothermalMassFlux` | `p1` (Pa), `p2` (Pa), `temperature` (K), `gas_constant` (J/(kg K)), `friction_factor` (none), `length` (m), `diameter` (m) | kg/(m^2 s), Pa and a flag | `isothermalMassFluxF32` |
| `isothermalOutletPressure` | `p1` (Pa), `mass_flux` (kg/(m^2 s)), `temperature` (K), `gas_constant` (J/(kg K)), `friction_factor` (none), `length` (m), `diameter` (m) | Pa | `isothermalOutletPressureF32` |
| `isothermalInletPressure` | `p2` (Pa), `mass_flux` (kg/(m^2 s)), `temperature` (K), `gas_constant` (J/(kg K)), `friction_factor` (none), `length` (m), `diameter` (m) | Pa | `isothermalInletPressureF32` |
| `adiabaticMassFlux` | `gamma` (none), `p1` (Pa), `t1` (K), `p2` (Pa), `gas_constant` (J/(kg K)), `loss` (none) | kg/(m^2 s), Mach, Mach, K, Pa and a flag | `adiabaticMassFluxF32` |
| `volumetricFlowAtReference` | `mass_flow` (kg/s), `gas_constant` (J/(kg K)), `reference_pressure` (Pa), `reference_temperature` (K) | m^3/s | `volumetricFlowAtReferenceF32` |
| `noteText` | `note` | text | none |
| `uStatusName` | `status` | text | none |
| `conicalShockFlowTaylorMaccoll` | `gamma` (none), `mach` (none), `beta` (rad) | rad, Mach, ratio | `conicalShockFlowTaylorMaccollU`, `conicalShockFlowTaylorMaccollF32U`, `conicalShockFlowTaylorMaccollPropagate`, `conicalShockFlowTaylorMaccollF32Propagate`, `conicalShockFlowTaylorMaccollF32` |
| `conicalShockMaxConeAngleTaylorMaccoll` | `gamma` (none), `mach` (none) | rad | `conicalShockMaxConeAngleTaylorMaccollU`, `conicalShockMaxConeAngleTaylorMaccollF32U`, `conicalShockMaxConeAngleTaylorMaccollPropagate`, `conicalShockMaxConeAngleTaylorMaccollF32Propagate`, `conicalShockMaxConeAngleTaylorMaccollF32` |
| `conicalShockWaveAngleTaylorMaccoll` | `gamma` (none), `mach` (none), `theta` (rad), `branch` (code) | rad | `conicalShockWaveAngleTaylorMaccollU`, `conicalShockWaveAngleTaylorMaccollF32U`, `conicalShockWaveAngleTaylorMaccollPropagate`, `conicalShockWaveAngleTaylorMaccollF32Propagate`, `conicalShockWaveAngleTaylorMaccollF32` |
| `shockPolarVelocity` | `gamma` (none), `mach` (none), `beta` (rad) | 2 velocity ratios, no unit | `shockPolarVelocityU`, `shockPolarVelocityF32U`, `shockPolarVelocityPropagate`, `shockPolarVelocityF32Propagate`, `shockPolarVelocityF32` |
| `shockPolarPressure` | `gamma` (none), `mach` (none), `beta` (rad) | rad, ratio | `shockPolarPressureU`, `shockPolarPressureF32U`, `shockPolarPressurePropagate`, `shockPolarPressureF32Propagate`, `shockPolarPressureF32` |
| `obliqueShockRegularReflection` | `gamma` (none), `mach` (none), `beta` (rad), `branch` (code) | rad, Mach, rad, rad, Mach, ratio | `obliqueShockRegularReflectionU`, `obliqueShockRegularReflectionF32U`, `obliqueShockRegularReflectionPropagate`, `obliqueShockRegularReflectionF32Propagate`, `obliqueShockRegularReflectionF32` |
| `endWallReflectedShockPressureRatio` | `gamma` (none), `mach` (none) | none | `endWallReflectedShockPressureRatioU`, `endWallReflectedShockPressureRatioF32U`, `endWallReflectedShockPressureRatioPropagate`, `endWallReflectedShockPressureRatioF32Propagate`, `endWallReflectedShockPressureRatioF32` |
| `vibrationalGamma` | `gamma` (none), `theta_v` (K), `temperature` (K) | none | `vibrationalGammaU`, `vibrationalGammaF32U`, `vibrationalGammaPropagate`, `vibrationalGammaF32Propagate`, `vibrationalGammaF32` |
| `vibrationalIsentropicMach` | `gamma` (none), `theta_v` (K), `total_temperature` (K), `temperature` (K) | none | `vibrationalIsentropicMachU`, `vibrationalIsentropicMachF32U`, `vibrationalIsentropicMachPropagate`, `vibrationalIsentropicMachF32Propagate`, `vibrationalIsentropicMachF32` |
| `vibrationalIsentropicPressureRatio` | `gamma` (none), `theta_v` (K), `total_temperature` (K), `temperature` (K) | none | `vibrationalIsentropicPressureRatioU`, `vibrationalIsentropicPressureRatioF32U`, `vibrationalIsentropicPressureRatioPropagate`, `vibrationalIsentropicPressureRatioF32Propagate`, `vibrationalIsentropicPressureRatioF32` |
| `vibrationalNormalShock` | `gamma` (none), `theta_v` (K), `mach` (none), `temperature` (K) | 3 ratios, no unit | `vibrationalNormalShockU`, `vibrationalNormalShockF32U`, `vibrationalNormalShockPropagate`, `vibrationalNormalShockF32Propagate`, `vibrationalNormalShockF32` |

<!-- END GENERATED: function table -->

## Function descriptions

<!-- BEGIN GENERATED: functions -->

### fannoDensityRatio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

PHP method: `fannoDensityRatio`. The `float` form is `fannoDensityRatioF32`.

### fannoDensityRatioPropagate

**In plain words:** Gives the same density ratio as [fanno_density_ratio](#fanno_density_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `fannoDensityRatioPropagate`. The `float` form is `fannoDensityRatioF32Propagate`.

### fannoDensityRatioU

**In plain words:** Gives the same density ratio as [fanno_density_ratio](#fanno_density_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

PHP method: `fannoDensityRatioU`. The `float` form is `fannoDensityRatioF32U`.

### fannoFrictionParameter

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

PHP method: `fannoFrictionParameter`. The `float` form is `fannoFrictionParameterF32`.

### fannoFrictionParameterPropagate

**In plain words:** Gives the same friction parameter as [fanno_friction_parameter](#fanno_friction_parameter) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `fannoFrictionParameterPropagate`. The `float` form is `fannoFrictionParameterF32Propagate`.

### fannoFrictionParameterU

**In plain words:** Gives the same friction parameter as [fanno_friction_parameter](#fanno_friction_parameter) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

PHP method: `fannoFrictionParameterU`. The `float` form is `fannoFrictionParameterF32U`.

### fannoPressureRatio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

PHP method: `fannoPressureRatio`. The `float` form is `fannoPressureRatioF32`.

### fannoPressureRatioPropagate

**In plain words:** Gives the same pressure ratio as [fanno_pressure_ratio](#fanno_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `fannoPressureRatioPropagate`. The `float` form is `fannoPressureRatioF32Propagate`.

### fannoPressureRatioU

**In plain words:** Gives the same pressure ratio as [fanno_pressure_ratio](#fanno_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

PHP method: `fannoPressureRatioU`. The `float` form is `fannoPressureRatioF32U`.

### fannoTemperatureRatio

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

PHP method: `fannoTemperatureRatio`. The `float` form is `fannoTemperatureRatioF32`.

### fannoTemperatureRatioPropagate

**In plain words:** Gives the same temperature ratio as [fanno_temperature_ratio](#fanno_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `fannoTemperatureRatioPropagate`. The `float` form is `fannoTemperatureRatioF32Propagate`.

### fannoTemperatureRatioU

**In plain words:** Gives the same temperature ratio as [fanno_temperature_ratio](#fanno_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

PHP method: `fannoTemperatureRatioU`. The `float` form is `fannoTemperatureRatioF32U`.

### fannoTotalPressureRatio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

PHP method: `fannoTotalPressureRatio`. The `float` form is `fannoTotalPressureRatioF32`.

### fannoTotalPressureRatioPropagate

**In plain words:** Gives the same total pressure ratio as [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `fannoTotalPressureRatioPropagate`. The `float` form is `fannoTotalPressureRatioF32Propagate`.

### fannoTotalPressureRatioU

**In plain words:** Gives the same total pressure ratio as [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

PHP method: `fannoTotalPressureRatioU`. The `float` form is `fannoTotalPressureRatioF32U`.

### fannoVelocityRatio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

PHP method: `fannoVelocityRatio`. The `float` form is `fannoVelocityRatioF32`.

### fannoVelocityRatioPropagate

**In plain words:** Gives the same velocity ratio as [fanno_velocity_ratio](#fanno_velocity_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `fannoVelocityRatioPropagate`. The `float` form is `fannoVelocityRatioF32Propagate`.

### fannoVelocityRatioU

**In plain words:** Gives the same velocity ratio as [fanno_velocity_ratio](#fanno_velocity_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

PHP method: `fannoVelocityRatioU`. The `float` form is `fannoVelocityRatioF32U`.

### fannoMachFromFrictionParameter

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

PHP method: `fannoMachFromFrictionParameter`. The `float` form is `fannoMachFromFrictionParameterF32`.

### fannoMachFromFrictionParameterPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `fannoMachFromFrictionParameterPropagate`. The `float` form is `fannoMachFromFrictionParameterF32Propagate`.

### fannoMachFromFrictionParameterU

**In plain words:** Gives the same Mach number as [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the friction parameter is a measured number.

PHP method: `fannoMachFromFrictionParameterU`. The `float` form is `fannoMachFromFrictionParameterF32U`.

### fannoMachFromPressureRatio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

PHP method: `fannoMachFromPressureRatio`. The `float` form is `fannoMachFromPressureRatioF32`.

### fannoMachFromPressureRatioPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `fannoMachFromPressureRatioPropagate`. The `float` form is `fannoMachFromPressureRatioF32Propagate`.

### fannoMachFromPressureRatioU

**In plain words:** Gives the same Mach number as [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the pressure ratio is a measured number.

PHP method: `fannoMachFromPressureRatioU`. The `float` form is `fannoMachFromPressureRatioF32U`.

### fannoMachFromTemperatureRatio

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

PHP method: `fannoMachFromTemperatureRatio`. The `float` form is `fannoMachFromTemperatureRatioF32`.

### fannoMachFromTemperatureRatioPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `fannoMachFromTemperatureRatioPropagate`. The `float` form is `fannoMachFromTemperatureRatioF32Propagate`.

### fannoMachFromTemperatureRatioU

**In plain words:** Gives the same Mach number as [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the temperature ratio is a measured number.

PHP method: `fannoMachFromTemperatureRatioU`. The `float` form is `fannoMachFromTemperatureRatioF32U`.

### fannoMachFromTotalPressureRatio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

PHP method: `fannoMachFromTotalPressureRatio`. The `float` form is `fannoMachFromTotalPressureRatioF32`.

### fannoMachFromTotalPressureRatioPropagate

**In plain words:** Gives the same Mach number as [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `fannoMachFromTotalPressureRatioPropagate`. The `float` form is `fannoMachFromTotalPressureRatioF32Propagate`.

### fannoMachFromTotalPressureRatioU

**In plain words:** Gives the same Mach number as [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the total pressure ratio is a measured number.

PHP method: `fannoMachFromTotalPressureRatioU`. The `float` form is `fannoMachFromTotalPressureRatioF32U`.

### isentropicAreaRatio

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

PHP method: `isentropicAreaRatio`. The `float` form is `isentropicAreaRatioF32`.

### isentropicAreaRatioPropagate

**In plain words:** Gives the same area ratio as [isentropic_area_ratio](#isentropic_area_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `isentropicAreaRatioPropagate`. The `float` form is `isentropicAreaRatioF32Propagate`.

### isentropicAreaRatioU

**In plain words:** Gives the same area ratio as [isentropic_area_ratio](#isentropic_area_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

PHP method: `isentropicAreaRatioU`. The `float` form is `isentropicAreaRatioF32U`.

### isentropicDensityRatio

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

PHP method: `isentropicDensityRatio`. The `float` form is `isentropicDensityRatioF32`.

### isentropicDensityRatioPropagate

**In plain words:** Gives the same density ratio as [isentropic_density_ratio](#isentropic_density_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `isentropicDensityRatioPropagate`. The `float` form is `isentropicDensityRatioF32Propagate`.

### isentropicDensityRatioU

**In plain words:** Gives the same density ratio as [isentropic_density_ratio](#isentropic_density_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

PHP method: `isentropicDensityRatioU`. The `float` form is `isentropicDensityRatioF32U`.

### isentropicPressureRatio

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

PHP method: `isentropicPressureRatio`. The `float` form is `isentropicPressureRatioF32`.

### isentropicPressureRatioPropagate

**In plain words:** Gives the same pressure ratio as [isentropic_pressure_ratio](#isentropic_pressure_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `isentropicPressureRatioPropagate`. The `float` form is `isentropicPressureRatioF32Propagate`.

### isentropicPressureRatioU

**In plain words:** Gives the same pressure ratio as [isentropic_pressure_ratio](#isentropic_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

PHP method: `isentropicPressureRatioU`. The `float` form is `isentropicPressureRatioF32U`.

### isentropicTemperatureRatio

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

PHP method: `isentropicTemperatureRatio`. The `float` form is `isentropicTemperatureRatioF32`.

### isentropicTemperatureRatioPropagate

**In plain words:** Gives the same temperature ratio as [isentropic_temperature_ratio](#isentropic_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `isentropicTemperatureRatioPropagate`. The `float` form is `isentropicTemperatureRatioF32Propagate`.

### isentropicTemperatureRatioU

**In plain words:** Gives the same temperature ratio as [isentropic_temperature_ratio](#isentropic_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

PHP method: `isentropicTemperatureRatioU`. The `float` form is `isentropicTemperatureRatioF32U`.

### isentropicMachFromAreaRatio

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

PHP method: `isentropicMachFromAreaRatio`. The `float` form is `isentropicMachFromAreaRatioF32`.

### isentropicMachFromDensityRatio

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

PHP method: `isentropicMachFromDensityRatio`. The `float` form is `isentropicMachFromDensityRatioF32`.

### isentropicMachFromPressureRatio

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

PHP method: `isentropicMachFromPressureRatio`. The `float` form is `isentropicMachFromPressureRatioF32`.

### isentropicMachFromPressureRatioPropagate

**In plain words:** Gives the same Mach number as [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) (isentropic mach from pressure ratio) from arrays of values and standard deviations of gamma and of the pressure ratio p0/p, with an optional correlation. The slope is not finite at ratio = 1, where the call gives an error.

PHP method: `isentropicMachFromPressureRatioPropagate`. The `float` form is `isentropicMachFromPressureRatioF32Propagate`.

### isentropicMachFromPressureRatioU

**In plain words:** Gives the same Mach number as [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) (isentropic mach from pressure ratio) and also the standard deviation from the standard deviations of gamma and of the pressure ratio p0/p. The slope is exact and is not finite at ratio = 1, where the call gives an error.

PHP method: `isentropicMachFromPressureRatioU`. The `float` form is `isentropicMachFromPressureRatioF32U`.

### isentropicMachFromTemperatureRatio

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

PHP method: `isentropicMachFromTemperatureRatio`. The `float` form is `isentropicMachFromTemperatureRatioF32`.

### isentropicMachFromTemperatureRatioPropagate

**In plain words:** Gives the same Mach number as [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `isentropicMachFromTemperatureRatioPropagate`. The `float` form is `isentropicMachFromTemperatureRatioF32Propagate`.

### isentropicMachFromTemperatureRatioU

**In plain words:** Gives the same Mach number as [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the stagnation temperature ratio is a measured number.

PHP method: `isentropicMachFromTemperatureRatioU`. The `float` form is `isentropicMachFromTemperatureRatioF32U`.

### normalShockDensityRatio

**In plain words:** Tells you how much denser the gas gets across a straight shock.

PHP method: `normalShockDensityRatio`. The `float` form is `normalShockDensityRatioF32`.

### normalShockMach

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

PHP method: `normalShockMach`. The `float` form is `normalShockMachF32`.

### normalShockPitotRatio

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

PHP method: `normalShockPitotRatio`. The `float` form is `normalShockPitotRatioF32`.

### normalShockPressureRatio

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

PHP method: `normalShockPressureRatio`. The `float` form is `normalShockPressureRatioF32`.

### normalShockTemperatureRatio

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

PHP method: `normalShockTemperatureRatio`. The `float` form is `normalShockTemperatureRatioF32`.

### normalShockTotalPressureRatio

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

PHP method: `normalShockTotalPressureRatio`. The `float` form is `normalShockTotalPressureRatioF32`.

### normalShockMachFromDensityRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

PHP method: `normalShockMachFromDensityRatio`. The `float` form is `normalShockMachFromDensityRatioF32`.

### normalShockMachFromDownstreamMach

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

PHP method: `normalShockMachFromDownstreamMach`. The `float` form is `normalShockMachFromDownstreamMachF32`.

### normalShockMachFromPressureRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

PHP method: `normalShockMachFromPressureRatio`. The `float` form is `normalShockMachFromPressureRatioF32`.

### normalShockMachFromTemperatureRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

PHP method: `normalShockMachFromTemperatureRatio`. The `float` form is `normalShockMachFromTemperatureRatioF32`.

### normalShockMachFromTotalPressureRatio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

PHP method: `normalShockMachFromTotalPressureRatio`. The `float` form is `normalShockMachFromTotalPressureRatioF32`.

### obliqueShockDeflection

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

PHP method: `obliqueShockDeflection`. The `float` form is `obliqueShockDeflectionF32`.

### obliqueShockDownstreamMach

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

PHP method: `obliqueShockDownstreamMach`. The `float` form is `obliqueShockDownstreamMachF32`.

### obliqueShockMaxDeflection

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

PHP method: `obliqueShockMaxDeflection`. The `float` form is `obliqueShockMaxDeflectionF32`.

### obliqueShockMaxDeflectionWaveAngle

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

PHP method: `obliqueShockMaxDeflectionWaveAngle`. The `float` form is `obliqueShockMaxDeflectionWaveAngleF32`.

### obliqueShockSonicDeflection

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

PHP method: `obliqueShockSonicDeflection`. The `float` form is `obliqueShockSonicDeflectionF32`.

### obliqueShockSonicWaveAngle

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

PHP method: `obliqueShockSonicWaveAngle`. The `float` form is `obliqueShockSonicWaveAngleF32`.

### obliqueShockWaveAngle

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

PHP method: `obliqueShockWaveAngle`. The `float` form is `obliqueShockWaveAngleF32`.

### expansionFanMach

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

PHP method: `expansionFanMach`. The `float` form is `expansionFanMachF32`.

### machAngle

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

PHP method: `machAngle`. The `float` form is `machAngleF32`.

### prandtlMeyerAngle

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

PHP method: `prandtlMeyerAngle`. The `float` form is `prandtlMeyerAngleF32`.

### prandtlMeyerMach

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

PHP method: `prandtlMeyerMach`. The `float` form is `prandtlMeyerMachF32`.

### prandtlMeyerMaxAngle

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

PHP method: `prandtlMeyerMaxAngle`. The `float` form is `prandtlMeyerMaxAngleF32`.

### rayleighDensityRatio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

PHP method: `rayleighDensityRatio`. The `float` form is `rayleighDensityRatioF32`.

### rayleighPressureRatio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

PHP method: `rayleighPressureRatio`. The `float` form is `rayleighPressureRatioF32`.

### rayleighTemperatureRatio

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

PHP method: `rayleighTemperatureRatio`. The `float` form is `rayleighTemperatureRatioF32`.

### rayleighTotalPressureRatio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

PHP method: `rayleighTotalPressureRatio`. The `float` form is `rayleighTotalPressureRatioF32`.

### rayleighTotalTemperatureRatio

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

PHP method: `rayleighTotalTemperatureRatio`. The `float` form is `rayleighTotalTemperatureRatioF32`.

### rayleighVelocityRatio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

PHP method: `rayleighVelocityRatio`. The `float` form is `rayleighVelocityRatioF32`.

### rayleighMachFromPressureRatio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

PHP method: `rayleighMachFromPressureRatio`. The `float` form is `rayleighMachFromPressureRatioF32`.

### rayleighMachFromTotalPressureRatio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

PHP method: `rayleighMachFromTotalPressureRatio`. The `float` form is `rayleighMachFromTotalPressureRatioF32`.

### rayleighMachFromTotalTemperatureRatio

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

PHP method: `rayleighMachFromTotalTemperatureRatio`. The `float` form is `rayleighMachFromTotalTemperatureRatioF32`.

### conicalShockFlowTaylorMaccollPropagate

**In plain words:** Gives the same result as [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll) (the cone angle, surface Mach number and surface pressure ratio of a conical shock) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `conicalShockFlowTaylorMaccollPropagate`. The `float` form is `conicalShockFlowTaylorMaccollF32Propagate`.

### conicalShockFlowTaylorMaccollU

**In plain words:** Gives the same result as [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll) (the cone angle, surface Mach number and surface pressure ratio of a conical shock) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

PHP method: `conicalShockFlowTaylorMaccollU`. The `float` form is `conicalShockFlowTaylorMaccollF32U`.

### conicalShockMaxConeAngleTaylorMaccollPropagate

**In plain words:** Gives the same result as [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll) (the largest attached cone half angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `conicalShockMaxConeAngleTaylorMaccollPropagate`. The `float` form is `conicalShockMaxConeAngleTaylorMaccollF32Propagate`.

### conicalShockMaxConeAngleTaylorMaccollU

**In plain words:** Gives the same result as [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll) (the largest attached cone half angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

PHP method: `conicalShockMaxConeAngleTaylorMaccollU`. The `float` form is `conicalShockMaxConeAngleTaylorMaccollF32U`.

### conicalShockWaveAngleTaylorMaccollPropagate

**In plain words:** Gives the same result as [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll) (the wave angle of a conical shock (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `conicalShockWaveAngleTaylorMaccollPropagate`. The `float` form is `conicalShockWaveAngleTaylorMaccollF32Propagate`.

### conicalShockWaveAngleTaylorMaccollU

**In plain words:** Gives the same result as [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll) (the wave angle of a conical shock (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

PHP method: `conicalShockWaveAngleTaylorMaccollU`. The `float` form is `conicalShockWaveAngleTaylorMaccollF32U`.

### expansionFanMachPropagate

**In plain words:** Gives the same result as [expansion_fan_mach](#expansion_fan_mach) (the Mach number after an expansion turn) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `expansionFanMachPropagate`. The `float` form is `expansionFanMachF32Propagate`.

### expansionFanMachU

**In plain words:** Gives the same result as [expansion_fan_mach](#expansion_fan_mach) (the Mach number after an expansion turn) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, turn are measured numbers.

PHP method: `expansionFanMachU`. The `float` form is `expansionFanMachF32U`.

### machAnglePropagate

**In plain words:** Gives the same result as [mach_angle](#mach_angle) (the Mach angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `machAnglePropagate`. The `float` form is `machAngleF32Propagate`.

### machAngleU

**In plain words:** Gives the same result as [mach_angle](#mach_angle) (the Mach angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when mach are measured numbers.

PHP method: `machAngleU`. The `float` form is `machAngleF32U`.

### prandtlMeyerAnglePropagate

**In plain words:** Gives the same result as [prandtl_meyer_angle](#prandtl_meyer_angle) (the Prandtl-Meyer angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `prandtlMeyerAnglePropagate`. The `float` form is `prandtlMeyerAngleF32Propagate`.

### prandtlMeyerAngleU

**In plain words:** Gives the same result as [prandtl_meyer_angle](#prandtl_meyer_angle) (the Prandtl-Meyer angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `prandtlMeyerAngleU`. The `float` form is `prandtlMeyerAngleF32U`.

### prandtlMeyerMachPropagate

**In plain words:** Gives the same result as [prandtl_meyer_mach](#prandtl_meyer_mach) (the Mach number for a Prandtl-Meyer angle) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `prandtlMeyerMachPropagate`. The `float` form is `prandtlMeyerMachF32Propagate`.

### prandtlMeyerMachU

**In plain words:** Gives the same result as [prandtl_meyer_mach](#prandtl_meyer_mach) (the Mach number for a Prandtl-Meyer angle) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, nu are measured numbers.

PHP method: `prandtlMeyerMachU`. The `float` form is `prandtlMeyerMachF32U`.

### prandtlMeyerMaxAnglePropagate

**In plain words:** Gives the same result as [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) (the largest Prandtl-Meyer angle (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `prandtlMeyerMaxAnglePropagate`. The `float` form is `prandtlMeyerMaxAngleF32Propagate`.

### prandtlMeyerMaxAngleU

**In plain words:** Gives the same result as [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) (the largest Prandtl-Meyer angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma are measured numbers.

PHP method: `prandtlMeyerMaxAngleU`. The `float` form is `prandtlMeyerMaxAngleF32U`.

### rayleighDensityRatioPropagate

**In plain words:** Gives the same result as [rayleigh_density_ratio](#rayleigh_density_ratio) (the density ratio rho/rho*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `rayleighDensityRatioPropagate`. The `float` form is `rayleighDensityRatioF32Propagate`.

### rayleighDensityRatioU

**In plain words:** Gives the same result as [rayleigh_density_ratio](#rayleigh_density_ratio) (the density ratio rho/rho*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `rayleighDensityRatioU`. The `float` form is `rayleighDensityRatioF32U`.

### rayleighPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) (the pressure ratio p/p*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `rayleighPressureRatioPropagate`. The `float` form is `rayleighPressureRatioF32Propagate`.

### rayleighPressureRatioU

**In plain words:** Gives the same result as [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) (the pressure ratio p/p*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `rayleighPressureRatioU`. The `float` form is `rayleighPressureRatioF32U`.

### rayleighTemperatureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_temperature_ratio](#rayleigh_temperature_ratio) (the temperature ratio T/T*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `rayleighTemperatureRatioPropagate`. The `float` form is `rayleighTemperatureRatioF32Propagate`.

### rayleighTemperatureRatioU

**In plain words:** Gives the same result as [rayleigh_temperature_ratio](#rayleigh_temperature_ratio) (the temperature ratio T/T*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `rayleighTemperatureRatioU`. The `float` form is `rayleighTemperatureRatioF32U`.

### rayleighVelocityRatioPropagate

**In plain words:** Gives the same result as [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) (the velocity ratio V/V*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `rayleighVelocityRatioPropagate`. The `float` form is `rayleighVelocityRatioF32Propagate`.

### rayleighVelocityRatioU

**In plain words:** Gives the same result as [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) (the velocity ratio V/V*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `rayleighVelocityRatioU`. The `float` form is `rayleighVelocityRatioF32U`.

### endWallReflectedShockPressureRatioPropagate

**In plain words:** Gives the same result as [end_wall_reflected_shock_pressure_ratio](#end_wall_reflected_shock_pressure_ratio) (the pressure ratio at the closed end of a tube) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `endWallReflectedShockPressureRatioPropagate`. The `float` form is `endWallReflectedShockPressureRatioF32Propagate`.

### endWallReflectedShockPressureRatioU

**In plain words:** Gives the same result as [end_wall_reflected_shock_pressure_ratio](#end_wall_reflected_shock_pressure_ratio) (the pressure ratio at the closed end of a tube) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, incident_mach are measured numbers.

PHP method: `endWallReflectedShockPressureRatioU`. The `float` form is `endWallReflectedShockPressureRatioF32U`.

### obliqueShockRegularReflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_regular_reflection](#oblique_shock_regular_reflection) (the state after a regular reflection of an oblique shock) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `obliqueShockRegularReflectionPropagate`. The `float` form is `obliqueShockRegularReflectionF32Propagate`.

### obliqueShockRegularReflectionU

**In plain words:** Gives the same result as [oblique_shock_regular_reflection](#oblique_shock_regular_reflection) (the state after a regular reflection of an oblique shock) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, incident_beta are measured numbers.

PHP method: `obliqueShockRegularReflectionU`. The `float` form is `obliqueShockRegularReflectionF32U`.

### rayleighMachFromPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) (the Mach number from the pressure ratio p/p*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `rayleighMachFromPressureRatioPropagate`. The `float` form is `rayleighMachFromPressureRatioF32Propagate`.

### rayleighMachFromPressureRatioU

**In plain words:** Gives the same result as [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) (the Mach number from the pressure ratio p/p*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

PHP method: `rayleighMachFromPressureRatioU`. The `float` form is `rayleighMachFromPressureRatioF32U`.

### rayleighMachFromTotalPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) (the Mach number from the total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `rayleighMachFromTotalPressureRatioPropagate`. The `float` form is `rayleighMachFromTotalPressureRatioF32Propagate`.

### rayleighMachFromTotalPressureRatioU

**In plain words:** Gives the same result as [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) (the Mach number from the total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

PHP method: `rayleighMachFromTotalPressureRatioU`. The `float` form is `rayleighMachFromTotalPressureRatioF32U`.

### rayleighMachFromTotalTemperatureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) (the Mach number from the total temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `rayleighMachFromTotalTemperatureRatioPropagate`. The `float` form is `rayleighMachFromTotalTemperatureRatioF32Propagate`.

### rayleighMachFromTotalTemperatureRatioU

**In plain words:** Gives the same result as [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) (the Mach number from the total temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

PHP method: `rayleighMachFromTotalTemperatureRatioU`. The `float` form is `rayleighMachFromTotalTemperatureRatioF32U`.

### rayleighTotalPressureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) (the total pressure ratio p0/p0*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `rayleighTotalPressureRatioPropagate`. The `float` form is `rayleighTotalPressureRatioF32Propagate`.

### rayleighTotalPressureRatioU

**In plain words:** Gives the same result as [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) (the total pressure ratio p0/p0*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `rayleighTotalPressureRatioU`. The `float` form is `rayleighTotalPressureRatioF32U`.

### rayleighTotalTemperatureRatioPropagate

**In plain words:** Gives the same result as [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) (the total temperature ratio T0/T0*) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `rayleighTotalTemperatureRatioPropagate`. The `float` form is `rayleighTotalTemperatureRatioF32Propagate`.

### rayleighTotalTemperatureRatioU

**In plain words:** Gives the same result as [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) (the total temperature ratio T0/T0*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `rayleighTotalTemperatureRatioU`. The `float` form is `rayleighTotalTemperatureRatioF32U`.

### shockPolarPressurePropagate

**In plain words:** Gives the same result as [shock_polar_pressure](#shock_polar_pressure) (the deflection and the pressure ratio of the shock polar) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `shockPolarPressurePropagate`. The `float` form is `shockPolarPressureF32Propagate`.

### shockPolarPressureU

**In plain words:** Gives the same result as [shock_polar_pressure](#shock_polar_pressure) (the deflection and the pressure ratio of the shock polar) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

PHP method: `shockPolarPressureU`. The `float` form is `shockPolarPressureF32U`.

### shockPolarVelocityPropagate

**In plain words:** Gives the same result as [shock_polar_velocity](#shock_polar_velocity) (the two velocity values of the shock polar) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `shockPolarVelocityPropagate`. The `float` form is `shockPolarVelocityF32Propagate`.

### shockPolarVelocityU

**In plain words:** Gives the same result as [shock_polar_velocity](#shock_polar_velocity) (the two velocity values of the shock polar) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

PHP method: `shockPolarVelocityU`. The `float` form is `shockPolarVelocityF32U`.

### vibrationalGammaPropagate

**In plain words:** Gives the same result as [vibrational_gamma](#vibrational_gamma) (the ratio of specific heats of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `vibrationalGammaPropagate`. The `float` form is `vibrationalGammaF32Propagate`.

### vibrationalGammaU

**In plain words:** Gives the same result as [vibrational_gamma](#vibrational_gamma) (the ratio of specific heats of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, temperature are measured numbers.

PHP method: `vibrationalGammaU`. The `float` form is `vibrationalGammaF32U`.

### vibrationalIsentropicMachPropagate

**In plain words:** Gives the same result as [vibrational_isentropic_mach](#vibrational_isentropic_mach) (the Mach number from the static and the total temperature of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `vibrationalIsentropicMachPropagate`. The `float` form is `vibrationalIsentropicMachF32Propagate`.

### vibrationalIsentropicMachU

**In plain words:** Gives the same result as [vibrational_isentropic_mach](#vibrational_isentropic_mach) (the Mach number from the static and the total temperature of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, total_temperature, temperature are measured numbers.

PHP method: `vibrationalIsentropicMachU`. The `float` form is `vibrationalIsentropicMachF32U`.

### vibrationalIsentropicPressureRatioPropagate

**In plain words:** Gives the same result as [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio) (the isentropic pressure ratio of the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `vibrationalIsentropicPressureRatioPropagate`. The `float` form is `vibrationalIsentropicPressureRatioF32Propagate`.

### vibrationalIsentropicPressureRatioU

**In plain words:** Gives the same result as [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio) (the isentropic pressure ratio of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, total_temperature, temperature are measured numbers.

PHP method: `vibrationalIsentropicPressureRatioU`. The `float` form is `vibrationalIsentropicPressureRatioF32U`.

### vibrationalNormalShockPropagate

**In plain words:** Gives the same result as [vibrational_normal_shock](#vibrational_normal_shock) (the three ratios across a normal shock in the vibrating gas) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `vibrationalNormalShockPropagate`. The `float` form is `vibrationalNormalShockF32Propagate`.

### vibrationalNormalShockU

**In plain words:** Gives the same result as [vibrational_normal_shock](#vibrational_normal_shock) (the three ratios across a normal shock in the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, mach, temperature are measured numbers.

PHP method: `vibrationalNormalShockU`. The `float` form is `vibrationalNormalShockF32U`.

### isentropicMachFromAreaRatioPropagate

**In plain words:** Gives the same result as [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) (isentropic mach from area ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `isentropicMachFromAreaRatioPropagate`. The `float` form is `isentropicMachFromAreaRatioF32Propagate`.

### isentropicMachFromAreaRatioU

**In plain words:** Gives the same result as [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) (isentropic mach from area ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

PHP method: `isentropicMachFromAreaRatioU`. The `float` form is `isentropicMachFromAreaRatioF32U`.

### isentropicMachFromDensityRatioPropagate

**In plain words:** Gives the same result as [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio) (isentropic mach from density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `isentropicMachFromDensityRatioPropagate`. The `float` form is `isentropicMachFromDensityRatioF32Propagate`.

### isentropicMachFromDensityRatioU

**In plain words:** Gives the same result as [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio) (isentropic mach from density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

PHP method: `isentropicMachFromDensityRatioU`. The `float` form is `isentropicMachFromDensityRatioF32U`.

### normalShockDensityRatioPropagate

**In plain words:** Gives the same result as [normal_shock_density_ratio](#normal_shock_density_ratio) (density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `normalShockDensityRatioPropagate`. The `float` form is `normalShockDensityRatioF32Propagate`.

### normalShockDensityRatioU

**In plain words:** Gives the same result as [normal_shock_density_ratio](#normal_shock_density_ratio) (density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `normalShockDensityRatioU`. The `float` form is `normalShockDensityRatioF32U`.

### normalShockMachFromDensityRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) (normal shock mach from density ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `normalShockMachFromDensityRatioPropagate`. The `float` form is `normalShockMachFromDensityRatioF32Propagate`.

### normalShockMachFromDensityRatioU

**In plain words:** Gives the same result as [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) (normal shock mach from density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

PHP method: `normalShockMachFromDensityRatioU`. The `float` form is `normalShockMachFromDensityRatioF32U`.

### normalShockMachFromDownstreamMachPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) (normal shock mach from downstream mach) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `normalShockMachFromDownstreamMachPropagate`. The `float` form is `normalShockMachFromDownstreamMachF32Propagate`.

### normalShockMachFromDownstreamMachU

**In plain words:** Gives the same result as [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) (normal shock mach from downstream mach) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach2 are measured numbers.

PHP method: `normalShockMachFromDownstreamMachU`. The `float` form is `normalShockMachFromDownstreamMachF32U`.

### normalShockMachFromPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) (normal shock mach from pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `normalShockMachFromPressureRatioPropagate`. The `float` form is `normalShockMachFromPressureRatioF32Propagate`.

### normalShockMachFromPressureRatioU

**In plain words:** Gives the same result as [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) (normal shock mach from pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

PHP method: `normalShockMachFromPressureRatioU`. The `float` form is `normalShockMachFromPressureRatioF32U`.

### normalShockMachFromTemperatureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) (normal shock mach from temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `normalShockMachFromTemperatureRatioPropagate`. The `float` form is `normalShockMachFromTemperatureRatioF32Propagate`.

### normalShockMachFromTemperatureRatioU

**In plain words:** Gives the same result as [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) (normal shock mach from temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

PHP method: `normalShockMachFromTemperatureRatioU`. The `float` form is `normalShockMachFromTemperatureRatioF32U`.

### normalShockMachFromTotalPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) (normal shock mach from total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `normalShockMachFromTotalPressureRatioPropagate`. The `float` form is `normalShockMachFromTotalPressureRatioF32Propagate`.

### normalShockMachFromTotalPressureRatioU

**In plain words:** Gives the same result as [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) (normal shock mach from total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

PHP method: `normalShockMachFromTotalPressureRatioU`. The `float` form is `normalShockMachFromTotalPressureRatioF32U`.

### normalShockMachPropagate

**In plain words:** Gives the same result as [normal_shock_mach](#normal_shock_mach) (downstream Mach number) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `normalShockMachPropagate`. The `float` form is `normalShockMachF32Propagate`.

### normalShockMachU

**In plain words:** Gives the same result as [normal_shock_mach](#normal_shock_mach) (downstream Mach number) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `normalShockMachU`. The `float` form is `normalShockMachF32U`.

### normalShockPitotRatioPropagate

**In plain words:** Gives the same result as [normal_shock_pitot_ratio](#normal_shock_pitot_ratio) (Pitot pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `normalShockPitotRatioPropagate`. The `float` form is `normalShockPitotRatioF32Propagate`.

### normalShockPitotRatioU

**In plain words:** Gives the same result as [normal_shock_pitot_ratio](#normal_shock_pitot_ratio) (Pitot pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `normalShockPitotRatioU`. The `float` form is `normalShockPitotRatioF32U`.

### normalShockPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) (static pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `normalShockPressureRatioPropagate`. The `float` form is `normalShockPressureRatioF32Propagate`.

### normalShockPressureRatioU

**In plain words:** Gives the same result as [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) (static pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `normalShockPressureRatioU`. The `float` form is `normalShockPressureRatioF32U`.

### normalShockTemperatureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) (temperature ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `normalShockTemperatureRatioPropagate`. The `float` form is `normalShockTemperatureRatioF32Propagate`.

### normalShockTemperatureRatioU

**In plain words:** Gives the same result as [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) (temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `normalShockTemperatureRatioU`. The `float` form is `normalShockTemperatureRatioF32U`.

### normalShockTotalPressureRatioPropagate

**In plain words:** Gives the same result as [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) (total pressure ratio) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `normalShockTotalPressureRatioPropagate`. The `float` form is `normalShockTotalPressureRatioF32Propagate`.

### normalShockTotalPressureRatioU

**In plain words:** Gives the same result as [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) (total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `normalShockTotalPressureRatioU`. The `float` form is `normalShockTotalPressureRatioF32U`.

### obliqueShockDeflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_deflection](#oblique_shock_deflection) (deflection) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `obliqueShockDeflectionPropagate`. The `float` form is `obliqueShockDeflectionF32Propagate`.

### obliqueShockDeflectionU

**In plain words:** Gives the same result as [oblique_shock_deflection](#oblique_shock_deflection) (deflection) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

PHP method: `obliqueShockDeflectionU`. The `float` form is `obliqueShockDeflectionF32U`.

### obliqueShockDownstreamMachPropagate

**In plain words:** Gives the same result as [oblique_shock_downstream_mach](#oblique_shock_downstream_mach) (downstream mach) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `obliqueShockDownstreamMachPropagate`. The `float` form is `obliqueShockDownstreamMachF32Propagate`.

### obliqueShockDownstreamMachU

**In plain words:** Gives the same result as [oblique_shock_downstream_mach](#oblique_shock_downstream_mach) (downstream mach) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

PHP method: `obliqueShockDownstreamMachU`. The `float` form is `obliqueShockDownstreamMachF32U`.

### obliqueShockMaxDeflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_max_deflection](#oblique_shock_max_deflection) (largest attached deflection (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `obliqueShockMaxDeflectionPropagate`. The `float` form is `obliqueShockMaxDeflectionF32Propagate`.

### obliqueShockMaxDeflectionU

**In plain words:** Gives the same result as [oblique_shock_max_deflection](#oblique_shock_max_deflection) (largest attached deflection (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `obliqueShockMaxDeflectionU`. The `float` form is `obliqueShockMaxDeflectionF32U`.

### obliqueShockMaxDeflectionWaveAnglePropagate

**In plain words:** Gives the same result as [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) (the wave angle of the largest attached deflection (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `obliqueShockMaxDeflectionWaveAnglePropagate`. The `float` form is `obliqueShockMaxDeflectionWaveAngleF32Propagate`.

### obliqueShockMaxDeflectionWaveAngleU

**In plain words:** Gives the same result as [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) (the wave angle of the largest attached deflection (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `obliqueShockMaxDeflectionWaveAngleU`. The `float` form is `obliqueShockMaxDeflectionWaveAngleF32U`.

### obliqueShockSonicDeflectionPropagate

**In plain words:** Gives the same result as [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) (the deflection at which the flow behind the shock is at Mach 1 (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `obliqueShockSonicDeflectionPropagate`. The `float` form is `obliqueShockSonicDeflectionF32Propagate`.

### obliqueShockSonicDeflectionU

**In plain words:** Gives the same result as [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) (the deflection at which the flow behind the shock is at Mach 1 (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `obliqueShockSonicDeflectionU`. The `float` form is `obliqueShockSonicDeflectionF32U`.

### obliqueShockSonicWaveAnglePropagate

**In plain words:** Gives the same result as [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) (the wave angle at which the flow behind the shock is at Mach 1 (radians)) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `obliqueShockSonicWaveAnglePropagate`. The `float` form is `obliqueShockSonicWaveAngleF32Propagate`.

### obliqueShockSonicWaveAngleU

**In plain words:** Gives the same result as [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) (the wave angle at which the flow behind the shock is at Mach 1 (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

PHP method: `obliqueShockSonicWaveAngleU`. The `float` form is `obliqueShockSonicWaveAngleF32U`.

### obliqueShockWaveAnglePropagate

**In plain words:** Gives the same result as [oblique_shock_wave_angle](#oblique_shock_wave_angle) (the wave angle (radians) for a deflection) from arrays of values and standard deviations, with an optional correlation matrix, and also the full gradient. Use it when inputs are linked.

PHP method: `obliqueShockWaveAnglePropagate`. The `float` form is `obliqueShockWaveAngleF32Propagate`.

### obliqueShockWaveAngleU

**In plain words:** Gives the same result as [oblique_shock_wave_angle](#oblique_shock_wave_angle) (the wave angle (radians) for a deflection) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, theta are measured numbers.

PHP method: `obliqueShockWaveAngleU`. The `float` form is `obliqueShockWaveAngleF32U`.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, fanno_density_ratio_ratio, fanno_friction_parameter_ratio, fanno_pressure_ratio_ratio, fanno_temperature_ratio_ratio, fanno_total_pressure_ratio_ratio, fanno_velocity_ratio_ratio, fanno_mach_from_friction_parameter_ratio, fanno_mach_from_pressure_ratio_ratio, fanno_mach_from_temperature_ratio_ratio, fanno_mach_from_total_pressure_ratio_ratio, isentropic_area_ratio_ratio, isentropic_density_ratio_ratio, isentropic_pressure_ratio_ratio, isentropic_temperature_ratio_ratio, isentropic_mach_from_density_ratio_ratio, isentropic_mach_from_pressure_ratio_ratio, isentropic_mach_from_temperature_ratio_ratio, normal_shock_density_ratio_ratio, normal_shock_mach_ratio, normal_shock_pitot_ratio_ratio, normal_shock_pressure_ratio_ratio, normal_shock_temperature_ratio_ratio, normal_shock_total_pressure_ratio_ratio, normal_shock_mach_from_density_ratio_ratio, normal_shock_mach_from_downstream_mach_ratio, normal_shock_mach_from_pressure_ratio_ratio, normal_shock_mach_from_temperature_ratio_ratio, normal_shock_mach_from_total_pressure_ratio_ratio, oblique_shock_deflection_ratio, oblique_shock_downstream_mach_ratio, oblique_shock_max_deflection_ratio, oblique_shock_max_deflection_wave_angle_ratio, oblique_shock_sonic_deflection_ratio, oblique_shock_sonic_wave_angle_ratio, expansion_fan_mach_ratio, mach_angle_ratio, prandtl_meyer_angle_ratio, prandtl_meyer_mach_ratio, prandtl_meyer_max_angle_ratio, rayleigh_density_ratio_ratio, rayleigh_pressure_ratio_ratio, rayleigh_temperature_ratio_ratio, rayleigh_total_pressure_ratio_ratio, rayleigh_total_temperature_ratio_ratio, rayleigh_velocity_ratio_ratio, rayleigh_mach_from_pressure_ratio_ratio, rayleigh_mach_from_total_pressure_ratio_ratio, rayleigh_mach_from_total_temperature_ratio_ratio

<!-- END GENERATED: functions -->

## Release notes

Version 0.1.2: the first PHP package. It wraps every function of the C library: the plain functions, the `float` forms, the forms with a standard deviation and the forms with a correlation matrix.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

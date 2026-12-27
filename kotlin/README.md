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
OUTPUT_PLACEHOLDER
```

## Read an error

Every compute function returns a value or throws `FluidCompressibleException`, an unchecked exception. A compute function never returns a numeric status. `kind()` is `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. `field()` names the input. `reason()` explains the failure. `position()` is the zero-based position of the argument, or -1 when none applies.

## Read a result with a standard deviation

A call with `Measured` inputs, for example `Measured(1.4, 0.02)`, returns an `Uncertain`. `value()` is the result. `stdDev()` is its standard deviation. `gradient()` gives the partial derivatives by input. `warnings()` is the list of notes on the call. The note `near_limit` means that the value plus or minus two standard deviations leaves the range of an input. The result is still complete. A call that has no correct standard deviation returns an `Uncertain` where `isAvailable()` is false and `reason()` says why. Reading `value()` of it throws `FluidCompressibleException` of kind `UNAVAILABLE`. The functions with the suffix `Propagate` take arrays of values and standard deviations and an optional correlation matrix. A function with many results returns a data class with one field for each result, for example `.coneAngle`.

## Functions

All functions are top-level functions of the package. Each has a `Double` form and a `Float` form. A `Measured` form takes each number with its standard deviation. An angle is in radians. A `regime` or `branch` argument is an `Int`: use `SUBSONIC`, `SUPERSONIC`, `WEAK` or `STRONG`. The argument `gamma` has the default 1.4.

<!-- BEGIN FUNCTION TABLE: written by tools/gen_kotlin.py, do not edit -->
<!-- END FUNCTION TABLE -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

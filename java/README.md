# fluidcompressible, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#vb)

This library calculates high-speed gas flow. It handles one-dimensional perfect-gas flow with a constant ratio of specific heats, `gamma`. It covers nozzles, normal and oblique shocks, expansion fans, Fanno flow and Rayleigh flow.

The package is `com.ricemath.fluidcompressible`. It needs Java 22 or newer. The Maven jar includes the C library for the platforms below. It uses the final Foreign Function and Memory API. It needs no JNI or third-party Java package.

## Install

Until then, build it from the source. You need JDK 22 or newer and Rust. Run these commands from the repository root:

```sh
cargo build --release -p ricemath-fluid-compressible-capi
mkdir -p build/classes
javac --release 22 -d build/classes $(find java/src/main/java -name '*.java')
jar --create --file build/ricemath-fluid-compressible.jar -C build/classes .
java -cp build/ricemath-fluid-compressible.jar:. --enable-native-access=ALL-UNNAMED \
  -Dricemath.fluid-compressible.lib="$PWD/target/release/libricemath_fluid_compressible_capi.so" YourMain
```

The system property `ricemath.fluid-compressible.lib` names the C library. On macOS the file is a `.dylib`. On Windows the file is `ricemath_fluid_compressible_capi.dll`.

When the package is on Maven Central, this command installs it. Add this dependency (version 0.1.2):

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-fluid-compressible</artifactId>
  <version>0.1.2</version>
</dependency>
```

For Gradle:

```groovy
implementation("com.ricemath:ricemath-fluid-compressible:0.1.2")
```

The jar includes Linux (glibc) x86_64 and aarch64, macOS x86_64 and aarch64,
and Windows x86_64. Windows aarch64 is not bundled. Java has no package dependency.
Enable native access with `--enable-native-access=ALL-UNNAMED`.

The loader tries these locations in order. A missing or unusable candidate falls through to the next:

1. The file named by the system property `ricemath.fluid-compressible.lib`.
2. The file named by `RICEMATH_FLUID_COMPRESSIBLE_LIB`.
3. `native/<os>-<arch>/<filename>` inside the jar. OS names are `linux`, `macos` and `windows`;
   architectures are `x86_64` and `aarch64` (`amd64` and `arm64` are normalized).
   Each JVM extracts its library to a private temporary directory and closes and removes it at shutdown.
4. `java.library.path`, then the operating system library search path.

If loading fails, the error names the platform, resource and property. Set the property before the first method call.
An unsupported platform can use a separately built C library through that property.

To build from a [source checkout](https://github.com/ricemath/ricemath-fluid-compressible/tree/main/java),
use JDK 22 or newer, Rust and Maven. Run `cargo build --release -p ricemath-fluid-compressible-capi`,
copy the resulting shared library into `java/src/main/resources/native/<os>-<arch>/`,
then run `mvn -f java/pom.xml package`. The native filename is
`libricemath_fluid_compressible_capi.so` on Linux, `libricemath_fluid_compressible_capi.dylib` on macOS,
or `ricemath_fluid_compressible_capi.dll` on Windows.
The offline gate uses `javac` and `jar` directly and downloads nothing.

The Maven workflow assembles the five native builds into one jar and replays it on every platform.
A manual run builds and tests. Only a matching `v<version>` tag can publish, through the `maven-central`
environment. The owner supplies `MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`, `GPG_PRIVATE_KEY`
and `GPG_PASSPHRASE`; missing secrets stop publication with an error. An existing Central version is skipped.

## Complete example

Save this as `Example.java`:

```java
import com.ricemath.fluidcompressible.FluidCompressible;
import com.ricemath.fluidcompressible.FluidCompressibleException;

public final class Example {
    public static void main(String[] args) {
        System.out.println(FluidCompressible.isentropicTemperatureRatio(1.4, 0.0));
        try {
            FluidCompressible.isentropicTemperatureRatio(1.0, 2.0);
        } catch (FluidCompressibleException error) {
            System.out.println(error.kind() + ": " + error.field());
        }
    }
}
```

On Linux, compile and run it from the repository folder:

```sh
javac --release 22 -cp target/java/fluid-compressible.jar Example.java
java --enable-native-access=ALL-UNNAMED -cp target/java/fluid-compressible.jar:. \
  -Dricemath.fluid-compressible.lib="$PWD/target/release/libricemath_fluid_compressible_capi.so" Example
```

Output:

```text
1.0
INVALID_INPUT: gamma
```

On Windows use `;` between class path entries and the DLL path for the property.

## Read an error

Every compute method returns a value or throws `FluidCompressibleException`, an unchecked exception. A compute method never returns a numeric status. `kind()` is the enum `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. `field()` names the input; `reason()` explains the failure. `getMessage()` includes all three. `position()` is the zero-based C argument position, or -1 if absent.

The exception copies every field of the native detail. `code()` is the encoded code for diagnostics. `set()` is the validity mask: bit 1 marks `expected()`, bit 2 marks `found()`, bit 4 marks `index()`, bit 8 marks `expectedValue()` and bit 16 marks `foundValue()`. Read those values only when their bit is set. The counts and index are unsigned 64-bit values stored in Java `long`; use `Long.toUnsignedString` to print them. Error details remain valid after the call and after other calls.

## Inputs and results

`gamma` is finite and greater than 1; air is about 1.4. Mach numbers and all ratios have no unit. All angles are in radians. A star (`*`) means the sonic state of the same flow. A zero index means stagnation, the state at rest. The friction parameter uses the Fanning factor, one quarter of the Darcy factor.

All functions below are static methods of `FluidCompressible`. Each compute function has two overloads: `double` arguments return `double`; `float` arguments return `float`. A `regime` or `branch` argument stays `int`. Choose `FluidCompressible.SUBSONIC` or `SUPERSONIC` for a regime, and `WEAK` or `STRONG` for a shock branch. Invalid codes throw an exception. The caller chooses the branch.

Calls can run on multiple threads. Every call uses its own confined arena; returned numbers and error text have no native-memory lifetime. Only the loaded library stays open for the JVM lifetime.

### isentropicTemperatureRatio

`isentropicTemperatureRatio(double gamma, double mach)` → `double`.

`isentropicTemperatureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T0/T, the stagnation temperature over the local temperature (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### isentropicPressureRatio

`isentropicPressureRatio(double gamma, double mach)` → `double`.

`isentropicPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p0/p, the stagnation pressure over the local pressure (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### isentropicDensityRatio

`isentropicDensityRatio(double gamma, double mach)` → `double`.

`isentropicDensityRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio rho0/rho, the stagnation density over the local density (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### isentropicAreaRatio

`isentropicAreaRatio(double gamma, double mach)` → `double`.

`isentropicAreaRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio A/A*, the flow area over the throat area (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### isentropicMachFromTemperatureRatio

`isentropicMachFromTemperatureRatio(double gamma, double ratio)` → `double`.

`isentropicMachFromTemperatureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T0/T, the stagnation temperature over the local temperature. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio below 1 gives `FluidCompressibleException.Kind.NO_VALUE`.

**Method:** Inverts the closed formula of the temperature ratio.


### isentropicMachFromPressureRatio

`isentropicMachFromPressureRatio(double gamma, double ratio)` → `double`.

`isentropicMachFromPressureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p, the stagnation pressure over the local pressure. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio below 1 gives `FluidCompressibleException.Kind.NO_VALUE`.

**Method:** Inverts the closed formula of the pressure ratio.


### isentropicMachFromDensityRatio

`isentropicMachFromDensityRatio(double gamma, double ratio)` → `double`.

`isentropicMachFromDensityRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): rho0/rho, the stagnation density over the local density. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio below 1 gives `FluidCompressibleException.Kind.NO_VALUE`.

**Method:** Inverts the closed formula of the density ratio.


### isentropicMachFromAreaRatio

`isentropicMachFromAreaRatio(double gamma, double ratio, int regime)` → `double`.

`isentropicMachFromAreaRatio(float gamma, float ratio, int regime)` → `float`.

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): A/A*, the flow area over the throat area. It is finite and at least 1.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio below 1 gives `FluidCompressibleException.Kind.NO_VALUE`.
- The solver does not finish (`FluidCompressibleException.Kind.NO_CONVERGENCE`).

**Method:** Finds the root of the area ratio formula with a bracketing solver on the chosen branch.


### normalShockMach

`normalShockMach(double gamma, double mach)` → `double`.

`normalShockMach(float gamma, float mach)` → `float`.

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio the Mach number after the shock (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number before the shock and gamma.


### normalShockPressureRatio

`normalShockPressureRatio(double gamma, double mach)` → `double`.

`normalShockPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p2/p1, the pressure after the shock over the pressure before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number before the shock and gamma.


### normalShockDensityRatio

`normalShockDensityRatio(double gamma, double mach)` → `double`.

`normalShockDensityRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much denser the gas gets across a straight shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio rho2/rho1, the density after the shock over the density before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number before the shock and gamma.


### normalShockTemperatureRatio

`normalShockTemperatureRatio(double gamma, double mach)` → `double`.

`normalShockTemperatureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio T2/T1, the temperature after the shock over the temperature before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula, the pressure ratio divided by the density ratio.


### normalShockTotalPressureRatio

`normalShockTotalPressureRatio(double gamma, double mach)` → `double`.

`normalShockTotalPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number before the shock and gamma. A very small result becomes zero.


### normalShockPitotRatio

`normalShockPitotRatio(double gamma, double mach)` → `double`.

`normalShockPitotRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number before the shock and gamma.


### obliqueShockDeflection

`obliqueShockDeflection(double gamma, double mach, double beta)` → `double`.

`obliqueShockDeflection(float gamma, float mach, float beta)` → `float`.

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** The flow turning angle (radian).

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The shock angle is below the Mach angle, so no shock exists (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula that links the shock angle, the Mach number and the turning angle.


### obliqueShockDownstreamMach

`obliqueShockDownstreamMach(double gamma, double mach, double beta)` → `double`.

`obliqueShockDownstreamMach(float gamma, float mach, float beta)` → `float`.

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** The Mach number after the shock (no unit).

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The shock angle is below the Mach angle, so no shock exists (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula from the part of the Mach number normal to the shock and the turning angle.


### obliqueShockMaxDeflection

`obliqueShockMaxDeflection(double gamma, double mach)` → `double`.

`obliqueShockMaxDeflection(float gamma, float mach)` → `float`.

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The largest turning angle (radian).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula for the maximum of the turning angle.


### obliqueShockMaxDeflectionWaveAngle

`obliqueShockMaxDeflectionWaveAngle(double gamma, double mach)` → `double`.

`obliqueShockMaxDeflectionWaveAngle(float gamma, float mach)` → `float`.

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The shock angle (radian) at the largest turn.

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula for the shock angle at the maximum turn.


### obliqueShockSonicWaveAngle

`obliqueShockSonicWaveAngle(double gamma, double mach)` → `double`.

`obliqueShockSonicWaveAngle(float gamma, float mach)` → `float`.

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The shock angle (radian) at which the Mach number after the shock is 1.

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula for the shock angle where the Mach number after the shock is 1.


### obliqueShockSonicDeflection

`obliqueShockSonicDeflection(double gamma, double mach)` → `double`.

`obliqueShockSonicDeflection(float gamma, float mach)` → `float`.

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The turning angle (radian) at which the Mach number after the shock is 1.

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula for the turning angle where the Mach number after the shock is 1.


### prandtlMeyerAngle

`prandtlMeyerAngle(double gamma, double mach)` → `double`.

`prandtlMeyerAngle(float gamma, float mach)` → `float`.

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The Prandtl-Meyer angle (radian). It is 0 at Mach 1.

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### prandtlMeyerMaxAngle

`prandtlMeyerMaxAngle(double gamma)` → `double`.

`prandtlMeyerMaxAngle(float gamma)` → `float`.

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.

**Result:** The limit angle (radian).

**It fails when:**
- `gamma` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is not finite (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of gamma: the angle at infinite Mach number.


### prandtlMeyerMach

`prandtlMeyerMach(double gamma, double nu)` → `double`.

`prandtlMeyerMach(float gamma, float nu)` → `float`.

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `nu` (radian): the Prandtl-Meyer angle. It is finite, at least 0 and below the limit angle.

**Result:** The Mach number (no unit), at least 1.

**It fails when:**
- `gamma` or `nu` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- `nu` is at or above the limit angle (`FluidCompressibleException.Kind.NO_VALUE`).
- The solver does not finish (`FluidCompressibleException.Kind.NO_CONVERGENCE`).

**Method:** Finds the root of the Prandtl-Meyer formula with a bracketing solver.


### expansionFanMach

`expansionFanMach(double gamma, double mach, double turn)` → `double`.

`expansionFanMach(float gamma, float mach, float turn)` → `float`.

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the Mach number before the corner. It is finite and at least 1.
- `turn` (radian): the angle of the corner. It is finite and at least 0.

**Result:** The Mach number after the corner (no unit).

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The sum of the Prandtl-Meyer angle and the turn reaches the limit angle (`FluidCompressibleException.Kind.NO_VALUE`).
- The solver does not finish (`FluidCompressibleException.Kind.NO_CONVERGENCE`).

**Method:** Adds the turn to the Prandtl-Meyer angle, then inverts the formula.


### machAngle

`machAngle(double mach)` → `double`.

`machAngle(float mach)` → `float`.

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

**Inputs:**
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The Mach angle (radian). It is pi / 2 at Mach 1.

**It fails when:**
- `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is not finite (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** The arcsine of one over the Mach number.


### fannoTemperatureRatio

`fannoTemperatureRatio(double gamma, double mach)` → `double`.

`fannoTemperatureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### fannoPressureRatio

`fannoPressureRatio(double gamma, double mach)` → `double`.

`fannoPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### fannoDensityRatio

`fannoDensityRatio(double gamma, double mach)` → `double`.

`fannoDensityRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### fannoVelocityRatio

`fannoVelocityRatio(double gamma, double mach)` → `double`.

`fannoVelocityRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### fannoTotalPressureRatio

`fannoTotalPressureRatio(double gamma, double mach)` → `double`.

`fannoTotalPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### fannoFrictionParameter

`fannoFrictionParameter(double gamma, double mach)` → `double`.

`fannoFrictionParameter(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### rayleighPressureRatio

`rayleighPressureRatio(double gamma, double mach)` → `double`.

`rayleighPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### rayleighTemperatureRatio

`rayleighTemperatureRatio(double gamma, double mach)` → `double`.

`rayleighTemperatureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### rayleighDensityRatio

`rayleighDensityRatio(double gamma, double mach)` → `double`.

`rayleighDensityRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### rayleighVelocityRatio

`rayleighVelocityRatio(double gamma, double mach)` → `double`.

`rayleighVelocityRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### rayleighTotalTemperatureRatio

`rayleighTotalTemperatureRatio(double gamma, double mach)` → `double`.

`rayleighTotalTemperatureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### rayleighTotalPressureRatio

`rayleighTotalPressureRatio(double gamma, double mach)` → `double`.

`rayleighTotalPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

**It fails when:**
- `gamma` or `mach` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- The result is too large for the number type (`FluidCompressibleException.Kind.NO_VALUE`).

**Method:** Closed formula of the Mach number and gamma.


### normalShockMachFromPressureRatio

`normalShockMachFromPressureRatio(double gamma, double ratio)` → `double`.

`normalShockMachFromPressureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p2/p1, the pressure after the shock over that before it. It is finite and at least 1.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio below 1 gives `FluidCompressibleException.Kind.NO_VALUE`.

**Method:** Inverts the closed formula of the pressure ratio.


### normalShockMachFromDensityRatio

`normalShockMachFromDensityRatio(double gamma, double ratio)` → `double`.

`normalShockMachFromDensityRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): rho2/rho1, the density after the shock over that before it. It is finite, at least 1 and below (gamma + 1) / (gamma - 1).

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio outside the range gives `FluidCompressibleException.Kind.NO_VALUE`.

**Method:** Inverts the closed formula of the density ratio.


### normalShockMachFromTemperatureRatio

`normalShockMachFromTemperatureRatio(double gamma, double ratio)` → `double`.

`normalShockMachFromTemperatureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T2/T1, the temperature after the shock over that before it (absolute temperatures). It is finite and at least 1.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio below 1 gives `FluidCompressibleException.Kind.NO_VALUE`.

**Method:** Inverts the closed formula of the temperature ratio.


### normalShockMachFromTotalPressureRatio

`normalShockMachFromTotalPressureRatio(double gamma, double ratio)` → `double`.

`normalShockMachFromTotalPressureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p02/p01, the stagnation pressure after the shock over that before it. It is finite, above 0 and at most 1.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio of 0 or above 1 gives `FluidCompressibleException.Kind.NO_VALUE`.
- The solver does not finish (`FluidCompressibleException.Kind.NO_CONVERGENCE`).

**Method:** Finds the root of the total pressure ratio formula with a bracketing solver.


### normalShockMachFromDownstreamMach

`normalShockMachFromDownstreamMach(double gamma, double mach2)` → `double`.

`normalShockMachFromDownstreamMach(float gamma, float mach2)` → `float`.

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach2` (no unit): the Mach number after the shock. It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1.

**Result:** The Mach number before the shock (no unit), at least 1.

**It fails when:**
- `gamma` or `mach2` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A `mach2` outside the interval gives `FluidCompressibleException.Kind.NO_VALUE`.

**Method:** Inverts the closed formula of the downstream Mach number.


### fannoMachFromTemperatureRatio

`fannoMachFromTemperatureRatio(double gamma, double ratio)` → `double`.

`fannoMachFromTemperatureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T/T*, the temperature over that at Mach 1. It is finite, above 0 and below (gamma + 1) / 2.

**Result:** The Mach number (no unit).

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio of 0 or above (gamma + 1) / 2 gives `FluidCompressibleException.Kind.NO_VALUE`.

**Method:** Inverts the closed formula of the temperature ratio.


### fannoMachFromPressureRatio

`fannoMachFromPressureRatio(double gamma, double ratio)` → `double`.

`fannoMachFromPressureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite and above 0.

**Result:** The Mach number (no unit).

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio of 0 gives `FluidCompressibleException.Kind.NO_VALUE`.

**Method:** Inverts the closed formula of the pressure ratio.


### rayleighMachFromPressureRatio

`rayleighMachFromPressureRatio(double gamma, double ratio)` → `double`.

`rayleighMachFromPressureRatio(float gamma, float ratio)` → `float`.

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite, above 0 and below gamma + 1.

**Result:** The Mach number (no unit).

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio of 0 or at least gamma + 1 gives `FluidCompressibleException.Kind.NO_VALUE`.

**Method:** Inverts the closed formula of the pressure ratio.


### fannoMachFromFrictionParameter

`fannoMachFromFrictionParameter(double gamma, double value, int regime)` → `double`.

`fannoMachFromFrictionParameter(float gamma, float value, int regime)` → `float`.

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `value` (no unit): the friction parameter. It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or the input value is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A supersonic value at or above the limit gives `FluidCompressibleException.Kind.NO_VALUE`.
- The solver does not finish (`FluidCompressibleException.Kind.NO_CONVERGENCE`).

**Method:** Finds the root of the friction parameter formula with a bracketing solver.


### fannoMachFromTotalPressureRatio

`fannoMachFromTotalPressureRatio(double gamma, double ratio, int regime)` → `double`.

`fannoMachFromTotalPressureRatio(float gamma, float ratio, int regime)` → `float`.

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 1.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio below 1 gives `FluidCompressibleException.Kind.NO_VALUE`.
- The solver does not finish (`FluidCompressibleException.Kind.NO_CONVERGENCE`).

**Method:** Finds the root of the total pressure formula with a bracketing solver.


### rayleighMachFromTotalTemperatureRatio

`rayleighMachFromTotalTemperatureRatio(double gamma, double ratio, int regime)` → `double`.

`rayleighMachFromTotalTemperatureRatio(float gamma, float ratio, int regime)` → `float`.

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T0/T0*, the stagnation temperature over that at Mach 1. It is finite and at least 0. The branch gives the upper limit.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio outside the range of the branch gives `FluidCompressibleException.Kind.NO_VALUE`.
- The solver does not finish (`FluidCompressibleException.Kind.NO_CONVERGENCE`).

**Method:** Finds the root of the total temperature formula with a bracketing solver.


### rayleighMachFromTotalPressureRatio

`rayleighMachFromTotalPressureRatio(double gamma, double ratio, int regime)` → `double`.

`rayleighMachFromTotalPressureRatio(float gamma, float ratio, int regime)` → `float`.

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 0. The branch gives the range.
- `regime` (`Regime::Subsonic` or `Regime::Supersonic`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose.

**It fails when:**
- `gamma` or `ratio` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). A ratio outside the range of the branch gives `FluidCompressibleException.Kind.NO_VALUE`.
- The solver does not finish (`FluidCompressibleException.Kind.NO_CONVERGENCE`).

**Method:** Finds the root of the total pressure formula with a bracketing solver.


### obliqueShockWaveAngle

`obliqueShockWaveAngle(double gamma, double mach, double theta, int branch)` → `double`.

`obliqueShockWaveAngle(float gamma, float mach, float theta, int branch)` → `float`.

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `theta` (radian): the angle by which the flow turns. It is finite and at least 0.
- `branch` (`ShockBranch::Weak` or `ShockBranch::Strong`): which of the two possible shocks you want. The weak shock is the usual one.

**Result:** The shock angle (radian) of the branch that you chose.

**It fails when:**
- `gamma`, `mach` or `theta` is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`).
- `theta` is above the largest turn, so the shock is detached (`FluidCompressibleException.Kind.NO_VALUE`).
- The solver does not finish (`FluidCompressibleException.Kind.NO_CONVERGENCE`).

**Method:** Finds the root of the turn formula with a bracketing solver on the chosen branch.


## Pipe flow and shock functions

Each function below has a `double` method and a `float` method. A function with more than one result returns an array of numbers in the order that the result line gives. A flag such as `choked` is `1.0` or `0.0`. The C library has no uncertain form for the pipe flow functions. The X28 functions have a measured overload and a `Propagate` method (see "Measured inputs and uncertainty"). A function with several results returns an `Uncertain[]` in the order of the plain result array; the C library gives their gradients by finite differences, so they match a reference to about 5 digits, not to full precision.

### conicalShockFlowTaylorMaccoll

`conicalShockFlowTaylorMaccoll(double gamma, double mach, double beta)` → `double[]`.

`conicalShockFlowTaylorMaccoll(float gamma, float mach, float beta)` → `float[]`.

**In plain words:** Tells you the cone shape and surface flow that fit a known shock angle around a sharp cone pointed into the flow.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.
- `beta` (radian): the shock wave angle.

**Result:** An array of 3 numbers: cone angle (radian), surface Mach number, pressure ratio p_cone/p1.

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.
- No value exists, or the solver does not finish (`FluidCompressibleException.Kind.NO_VALUE`, `FluidCompressibleException.Kind.NO_CONVERGENCE`).


### conicalShockMaxConeAngleTaylorMaccoll

`conicalShockMaxConeAngleTaylorMaccoll(double gamma, double mach)` → `double`.

`conicalShockMaxConeAngleTaylorMaccoll(float gamma, float mach)` → `float`.

**In plain words:** Tells you the widest sharp cone whose shock can remain attached at the given speed.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.

**Result:** Largest cone angle (radian) with an attached shock.

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.
- No value exists, or the solver does not finish (`FluidCompressibleException.Kind.NO_VALUE`, `FluidCompressibleException.Kind.NO_CONVERGENCE`).


### conicalShockWaveAngleTaylorMaccoll

`conicalShockWaveAngleTaylorMaccoll(double gamma, double mach, double theta, int branch)` → `double`.

`conicalShockWaveAngleTaylorMaccoll(float gamma, float mach, float theta, int branch)` → `float`.

**In plain words:** Tells you the shock angle that a sharp cone of a known angle makes.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.
- `theta` (radian): the cone angle.
- `branch` (code): which of the two possible shocks you want (`WEAK` or `STRONG`).

**Result:** Shock wave angle (radian).

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.
- No value exists, or the solver does not finish (`FluidCompressibleException.Kind.NO_VALUE`, `FluidCompressibleException.Kind.NO_CONVERGENCE`).


### shockPolarVelocity

`shockPolarVelocity(double gamma, double mach, double beta)` → `double[]`.

`shockPolarVelocity(float gamma, float mach, float beta)` → `float[]`.

**In plain words:** Tells you the speed components of the flow behind an oblique shock of a known angle.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.
- `beta` (radian): the shock wave angle.

**Result:** An array of 2 numbers: u/V1, v/V1.

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.
- No value exists, or the solver does not finish (`FluidCompressibleException.Kind.NO_VALUE`, `FluidCompressibleException.Kind.NO_CONVERGENCE`).


### shockPolarPressure

`shockPolarPressure(double gamma, double mach, double beta)` → `double[]`.

`shockPolarPressure(float gamma, float mach, float beta)` → `float[]`.

**In plain words:** Tells you the flow turn and pressure rise of an oblique shock of a known angle.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.
- `beta` (radian): the shock wave angle.

**Result:** An array of 2 numbers: deflection (radian), pressure ratio p2/p1.

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.
- No value exists, or the solver does not finish (`FluidCompressibleException.Kind.NO_VALUE`, `FluidCompressibleException.Kind.NO_CONVERGENCE`).


### obliqueShockRegularReflection

`obliqueShockRegularReflection(double gamma, double mach, double beta, int branch)` → `double[]`.

`obliqueShockRegularReflection(float gamma, float mach, float beta, int branch)` → `float[]`.

**In plain words:** Tells you the flow after an oblique shock hits a wall and reflects.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.
- `beta` (radian): the shock wave angle.
- `branch` (code): which of the two possible shocks you want (`WEAK` or `STRONG`).

**Result:** An array of 6 numbers: deflection (radian), intermediate Mach number, reflected wave angle (radian), wall angle (radian), downstream Mach number, pressure ratio p3/p1.

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.
- No value exists, or the solver does not finish (`FluidCompressibleException.Kind.NO_VALUE`, `FluidCompressibleException.Kind.NO_CONVERGENCE`).


### endWallReflectedShockPressureRatio

`endWallReflectedShockPressureRatio(double gamma, double mach)` → `double`.

`endWallReflectedShockPressureRatio(float gamma, float mach)` → `float`.

**In plain words:** Tells you how much the pressure rises when a shock reflects from a closed end.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound.

**Result:** Pressure ratio of the shock after it reflects from a closed end.

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.
- No value exists, or the solver does not finish (`FluidCompressibleException.Kind.NO_VALUE`, `FluidCompressibleException.Kind.NO_CONVERGENCE`).


### vibrationalGamma

`vibrationalGamma(double gamma, double thetaV, double temperature)` → `double`.

`vibrationalGamma(float gamma, float thetaV, float temperature)` → `float`.

**In plain words:** Tells you the ratio of specific heats of a gas whose molecules vibrate.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `thetaV` (K): the vibrational temperature of the gas.
- `temperature` (K): the temperature.

**Result:** Ratio of specific heats of the vibrating gas.

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.
- No value exists, or the solver does not finish (`FluidCompressibleException.Kind.NO_VALUE`, `FluidCompressibleException.Kind.NO_CONVERGENCE`).


### vibrationalIsentropicMach

`vibrationalIsentropicMach(double gamma, double thetaV, double totalTemperature, double temperature)` → `double`.

`vibrationalIsentropicMach(float gamma, float thetaV, float totalTemperature, float temperature)` → `float`.

**In plain words:** Tells you the Mach number of a vibrating gas in a smooth flow.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `thetaV` (K): the vibrational temperature of the gas.
- `totalTemperature` (K): the total temperature.
- `temperature` (K): the temperature.

**Result:** Mach number of the vibrating gas.

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.
- No value exists, or the solver does not finish (`FluidCompressibleException.Kind.NO_VALUE`, `FluidCompressibleException.Kind.NO_CONVERGENCE`).


### vibrationalIsentropicPressureRatio

`vibrationalIsentropicPressureRatio(double gamma, double thetaV, double totalTemperature, double temperature)` → `double`.

`vibrationalIsentropicPressureRatio(float gamma, float thetaV, float totalTemperature, float temperature)` → `float`.

**In plain words:** Tells you the pressure ratio of a vibrating gas in a smooth flow.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `thetaV` (K): the vibrational temperature of the gas.
- `totalTemperature` (K): the total temperature.
- `temperature` (K): the temperature.

**Result:** Pressure ratio of the vibrating gas.

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.
- No value exists, or the solver does not finish (`FluidCompressibleException.Kind.NO_VALUE`, `FluidCompressibleException.Kind.NO_CONVERGENCE`).


### vibrationalNormalShock

`vibrationalNormalShock(double gamma, double thetaV, double mach, double temperature)` → `double[]`.

`vibrationalNormalShock(float gamma, float thetaV, float mach, float temperature)` → `float[]`.

**In plain words:** Tells you the jump over a normal shock in a vibrating gas.

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1.
- `thetaV` (K): the vibrational temperature of the gas.
- `mach` (no unit): the flow speed divided by the speed of sound.
- `temperature` (K): the temperature.

**Result:** An array of 3 numbers: pressure ratio, density ratio, temperature ratio.

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.
- No value exists, or the solver does not finish (`FluidCompressibleException.Kind.NO_VALUE`, `FluidCompressibleException.Kind.NO_CONVERGENCE`).


### isothermalChokePressureRatio

`isothermalChokePressureRatio(double loss)` → `double`.

`isothermalChokePressureRatio(float loss)` → `float`.

**In plain words:** Tells you how far the pressure can fall along a long pipe at constant temperature before the flow reaches its maximum.

**Inputs:**
- `loss` (no unit): the friction loss number f L / D. It is finite and at least 0.

**Result:** Ratio p1 / p2* (no unit).

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.


### isothermalMassFlux

`isothermalMassFlux(double p1, double p2, double temperature, double gasConstant, double frictionFactor, double length, double diameter)` → `double[]`.

`isothermalMassFlux(float p1, float p2, float temperature, float gasConstant, float frictionFactor, float length, float diameter)` → `float[]`.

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
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.


### isothermalOutletPressure

`isothermalOutletPressure(double p1, double massFlux, double temperature, double gasConstant, double frictionFactor, double length, double diameter)` → `double`.

`isothermalOutletPressure(float p1, float massFlux, float temperature, float gasConstant, float frictionFactor, float length, float diameter)` → `float`.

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
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.


### isothermalInletPressure

`isothermalInletPressure(double p2, double massFlux, double temperature, double gasConstant, double frictionFactor, double length, double diameter)` → `double`.

`isothermalInletPressure(float p2, float massFlux, float temperature, float gasConstant, float frictionFactor, float length, float diameter)` → `float`.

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
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.


### adiabaticMassFlux

`adiabaticMassFlux(double gamma, double p1, double t1, double p2, double gasConstant, double loss)` → `double[]`.

`adiabaticMassFlux(float gamma, float p1, float t1, float p2, float gasConstant, float loss)` → `float[]`.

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
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.


### volumetricFlowAtReference

`volumetricFlowAtReference(double massFlow, double gasConstant, double referencePressure, double referenceTemperature)` → `double`.

`volumetricFlowAtReference(float massFlow, float gasConstant, float referencePressure, float referenceTemperature)` → `float`.

**In plain words:** Tells you the volume of a gas flow at a chosen reference pressure and temperature.

**Inputs:**
- `massFlow` (kg/s): the mass flow.
- `gasConstant` (J/(kg K)): the gas constant of the gas.
- `referencePressure` (Pa): the pressure of the reference state.
- `referenceTemperature` (K): the temperature of the reference state.

**Result:** Volume flow (m^3/s) at the reference state.

**It fails when:**
- An input is outside its allowed range (`FluidCompressibleException.Kind.INVALID_INPUT`). Correct the input and call again.


## Native utility methods

### errorKind

`errorKind(int code)` returns `FluidCompressibleException.Kind` for an encoded C status. Zero maps to `OK`. This is for interpreting C diagnostic codes; compute methods already throw typed exceptions.

### errorKindName

`errorKindName(int code)` returns the C error-kind name as a Java `String`.

### statusName

`statusName(int status)` returns the C status name as a Java `String`.

### version

`version()` returns the loaded C library version as a Java `String`.

## API boundary

Every function declared in `capi/include/ricemath_fluid_compressible.h` is callable. There are no exceptions in that header. It declares no slice, callback or struct-result functions, so no Java array, callback or result-record adapter is needed for it.

The X28 header (`ricemath_fluid_compressible_x28.h`) and the pipe flow header (`ricemath_fluid_compressible_pipe_flow.h`) are also covered: each plain function has a Java method for `double` and for `float`. `PipeFlowX28Test` reads both headers and fails when a plain function has no method.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, conical_shock_flow_taylor_maccoll, conical_shock_max_cone_angle_taylor_maccoll, conical_shock_wave_angle_taylor_maccoll, shock_polar_velocity, shock_polar_pressure, oblique_shock_regular_reflection, end_wall_reflected_shock_pressure_ratio, vibrational_gamma, vibrational_isentropic_mach, vibrational_isentropic_pressure_ratio, vibrational_normal_shock, isentropic_temperature_ratio_u, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_u, isentropic_pressure_ratio_propagate, isentropic_density_ratio_u, isentropic_density_ratio_propagate, isentropic_area_ratio_u, isentropic_area_ratio_propagate, fanno_temperature_ratio_u, fanno_temperature_ratio_propagate, fanno_pressure_ratio_u, fanno_pressure_ratio_propagate, fanno_density_ratio_u, fanno_density_ratio_propagate, fanno_velocity_ratio_u, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_u, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_u, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_u, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_u, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_u, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_u, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_u, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_propagate, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate, normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_propagate, oblique_shock_deflection_u, oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u, rayleigh_pressure_ratio_u, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_u, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_u, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_u, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_u, prandtl_meyer_mach_propagate, expansion_fan_mach_u, expansion_fan_mach_propagate, mach_angle_u, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_u, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_u, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_u, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_u, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_u, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_u, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate, isothermal_choke_pressure_ratio, isothermal_mass_flux, isothermal_outlet_pressure, isothermal_inlet_pressure, adiabatic_mass_flux, volumetric_flow_at_reference

The Rust-only batch kernels have no exports in the named C header.

## Release notes

- Initial Java API: Java 22 FFM calls for all 50 perfect-gas functions in double and float precision. Typed native errors and ordered native-library loading.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Measured inputs and uncertainty

Each in-scope method has an overload with one `Measured` argument per real input, in plain-call order (a regime or branch code stays a plain `int`), and a method ending in `Propagate(double[] values, double[] stdDevs, double[][] correlation)` (the code follows the matrix). Both return an `Uncertain` with value, `stdDev()`, `gradient()` and `warnings()`; a null matrix is the identity. They call the C `_propagate` functions; `tools/capi/gen_java_uncertain.py` writes them. A single-output call whose output has no correct standard deviation throws `FluidCompressibleException` of kind `UNAVAILABLE`.

Plain calls do not change. A call with `double` or `float` arguments compiles without a cast, runs the same code as before and returns the same bits, the same exceptions and the same error text. The measured overloads are additional methods.

Plain and measured calls side by side (a measured value has a nominal value and a standard deviation; `new Measured(1.4, 0.0)` is an exact `gamma`):

```java
double plain = FluidCompressible.isentropicTemperatureRatio(1.4, 2.0);
Uncertain measured = FluidCompressible.isentropicTemperatureRatio(
        new Measured(1.4, 0.0), new Measured(2.0, 0.05));
System.out.println(plain);                // 1.8
System.out.println(measured.value());     // 1.8, the same nominal value
System.out.println(measured.stdDev());    // the standard deviation of the result
```

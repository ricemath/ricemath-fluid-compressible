# fluidcompressible, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#vb)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-compressible.svg)](https://pkg.go.dev/ricemath.com/fluid-compressible)

This library does the arithmetic of gas flow at high speed. Think of air that rushes through a rocket nozzle, a jet engine inlet or a supersonic wind tunnel. At such speeds the air gets squeezed and heated, and simple rules do not work. The library gives you the right formulas, ready to call from your own Go program. Engineers, students and hobby builders use it.

The package is `fluidcompressible`. It handles one-dimensional flow of a perfect gas (a gas with simple properties that do not change with temperature) with a constant `gamma`. It is pure Go. It uses the Go standard library only. It needs no cgo and no other module.

## Words to know

- **Mach number:** the speed of the flow divided by the speed of sound in the same gas. Mach 1 is the speed of sound. Below Mach 1 the flow is subsonic. Above Mach 1 it is supersonic.
- **`gamma`:** the ratio of specific heats. It tells how the gas stores heat. It is about 1.4 for air. It must be greater than 1.
- **Stagnation state:** the state of the gas when it is brought to rest without loss. Its values have a zero in the name, for example `p0` and `T0`.
- **Star (`*`):** the sonic state of the same flow. For the isentropic area, `A*` is the area of the throat (the narrowest part of a nozzle, where the Mach number is 1).
- **Radian:** a unit of angle. 180 degrees are pi radians. All angles in this package are in radians.
- **Ratio:** a number with no unit. It is one value divided by another value of the same kind, for example `T0/T`.

## Install

Install the module with `go get ricemath.com/fluid-compressible@v0.1.2`. To build from a checkout of the repository instead:

```sh
git clone https://github.com/ricemath/ricemath-fluid-compressible
cd ricemath-fluid-compressible/go
go build ./...
go test ./...
```

To call the package from your own module, run these commands in the folder of your module. Replace the path with the path of your checkout:

```sh
go mod edit -require=ricemath.com/fluid-compressible@v0.0.0
go mod edit -replace=ricemath.com/fluid-compressible=/path/to/ricemath-fluid-compressible/go
```

- Go version: Go 1.24 or newer.
- Platforms: the package builds without cgo on Linux (amd64, arm64 and s390x), macOS (arm64), Windows (amd64) and WebAssembly (`js/wasm`). The tests run on the build machine.
- Other modules: none.

The import line is:

```go
import fluidcompressible "ricemath.com/fluid-compressible"
```

## Quick start

This program gets a result. It asks for the ratio of the stagnation temperature to the temperature at Mach 0 (the gas at rest):

```go
package main

import (
	"fmt"

	fluidcompressible "ricemath.com/fluid-compressible"
)

func main() {
	ratio, err := fluidcompressible.IsentropicTemperatureRatio(1.4, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("T0/T: %.10g\n", ratio)
}
```

```text
T0/T: 1
```

This program shows an error. The value of `gamma` must be greater than 1, so the call fails:

```go
package main

import (
	"errors"
	"fmt"

	fluidcompressible "ricemath.com/fluid-compressible"
)

func main() {
	_, err := fluidcompressible.IsentropicTemperatureRatio(1.0, 2.0)
	var detail *fluidcompressible.InvalidInputError
	fmt.Println(errors.Is(err, fluidcompressible.ErrInvalidInput))
	if errors.As(err, &detail) {
		fmt.Println(detail.Name)
		fmt.Println(err)
	}
}
```

```text
true
gamma
invalid input gamma: must be finite and greater than 1
```

## Functions

All 50 functions have the same shape. Each one takes `gamma` first when it needs it, then its numbers, then a `Regime` or a `ShockBranch` when it needs one. Each one returns `(T, error)`. `T` is `float32` or `float64`. The arguments and the result have the same type. A number such as `1.4` with no type is `float64`.

On an error, the value is zero. Test the error before you use the value.

| Function | What it does |
| --- | --- |
| [`IsentropicTemperatureRatio`](#isentropictemperatureratio) | Tells you how much colder the moving gas is than the same gas at rest. |
| [`IsentropicPressureRatio`](#isentropicpressureratio) | Tells you how much lower the pressure is in the moving gas than in the same gas at rest. |
| [`IsentropicDensityRatio`](#isentropicdensityratio) | Tells you how much less dense the moving gas is than the same gas at rest. |
| [`IsentropicAreaRatio`](#isentropicarearatio) | Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). |
| [`IsentropicMachFromTemperatureRatio`](#isentropicmachfromtemperatureratio) | Tells you the Mach number when you know the ratio of tank temperature to local temperature. |
| [`IsentropicMachFromPressureRatio`](#isentropicmachfrompressureratio) | Tells you the Mach number when you know the ratio of tank pressure to local pressure. |
| [`IsentropicMachFromDensityRatio`](#isentropicmachfromdensityratio) | Tells you the Mach number when you know the ratio of tank density to local density. |
| [`IsentropicMachFromAreaRatio`](#isentropicmachfromarearatio) | Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. |
| [`NormalShockMach`](#normalshockmach) | Tells you how fast the gas moves after a straight shock, as a Mach number. |
| [`NormalShockPressureRatio`](#normalshockpressureratio) | Tells you how much the pressure rises across a straight shock. |
| [`NormalShockDensityRatio`](#normalshockdensityratio) | Tells you how much denser the gas gets across a straight shock. |
| [`NormalShockTemperatureRatio`](#normalshocktemperatureratio) | Tells you how much hotter the gas gets across a straight shock. |
| [`NormalShockTotalPressureRatio`](#normalshocktotalpressureratio) | Tells you how much of the stagnation pressure a straight shock destroys. |
| [`NormalShockPitotRatio`](#normalshockpitotratio) | Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. |
| [`NormalShockMachFromPressureRatio`](#normalshockmachfrompressureratio) | Tells you how fast the flow was before a straight shock, when you know the pressure jump. |
| [`NormalShockMachFromDensityRatio`](#normalshockmachfromdensityratio) | Tells you how fast the flow was before a straight shock, when you know the density jump. |
| [`NormalShockMachFromTemperatureRatio`](#normalshockmachfromtemperatureratio) | Tells you how fast the flow was before a straight shock, when you know the temperature jump. |
| [`NormalShockMachFromDownstreamMach`](#normalshockmachfromdownstreammach) | Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock. |
| [`NormalShockMachFromTotalPressureRatio`](#normalshockmachfromtotalpressureratio) | Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost. |
| [`ObliqueShockDeflection`](#obliqueshockdeflection) | Tells you how far a slanted shock turns the flow, when you know the angle of the shock. |
| [`ObliqueShockDownstreamMach`](#obliqueshockdownstreammach) | Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock. |
| [`ObliqueShockMaxDeflection`](#obliqueshockmaxdeflection) | Tells you the largest turn that an attached slanted shock can make at a given Mach number. |
| [`ObliqueShockMaxDeflectionWaveAngle`](#obliqueshockmaxdeflectionwaveangle) | Tells you the angle of the shock when the turn is the largest one possible. |
| [`ObliqueShockSonicWaveAngle`](#obliqueshocksonicwaveangle) | Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. |
| [`ObliqueShockSonicDeflection`](#obliqueshocksonicdeflection) | Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1. |
| [`ObliqueShockWaveAngle`](#obliqueshockwaveangle) | Tells you the angle of the shock that a wedge makes, when you know the wedge turn. |
| [`PrandtlMeyerAngle`](#prandtlmeyerangle) | Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. |
| [`PrandtlMeyerMaxAngle`](#prandtlmeyermaxangle) | Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give. |
| [`PrandtlMeyerMach`](#prandtlmeyermach) | Tells you the Mach number that goes with a given Prandtl-Meyer angle. |
| [`ExpansionFanMach`](#expansionfanmach) | Tells you the Mach number after a flow turns around a convex corner. |
| [`MachAngle`](#machangle) | Tells you the angle of the faint wave that a supersonic flow makes. |
| [`FannoTemperatureRatio`](#fannotemperatureratio) | Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction. |
| [`FannoPressureRatio`](#fannopressureratio) | Tells you how the pressure compares with its value at Mach 1 in a duct with friction. |
| [`FannoDensityRatio`](#fannodensityratio) | Tells you how the density compares with its value at Mach 1 in a duct with friction. |
| [`FannoVelocityRatio`](#fannovelocityratio) | Tells you how the gas speed compares with its value at Mach 1 in a duct with friction. |
| [`FannoTotalPressureRatio`](#fannototalpressureratio) | Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. |
| [`FannoFrictionParameter`](#fannofrictionparameter) | Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. |
| [`FannoMachFromFrictionParameter`](#fannomachfromfrictionparameter) | Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. |
| [`FannoMachFromTotalPressureRatio`](#fannomachfromtotalpressureratio) | Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. |
| [`FannoMachFromTemperatureRatio`](#fannomachfromtemperatureratio) | Tells you the Mach number when you know the temperature compared with its value at Mach 1. |
| [`FannoMachFromPressureRatio`](#fannomachfrompressureratio) | Tells you the Mach number when you know the pressure compared with its value at Mach 1. |
| [`RayleighPressureRatio`](#rayleighpressureratio) | Tells you how the pressure compares with its value at Mach 1 in a duct with heating. |
| [`RayleighTemperatureRatio`](#rayleightemperatureratio) | Tells you how the temperature compares with its value at Mach 1 in a duct with heating. |
| [`RayleighDensityRatio`](#rayleighdensityratio) | Tells you how the density compares with its value at Mach 1 in a duct with heating. |
| [`RayleighVelocityRatio`](#rayleighvelocityratio) | Tells you how the gas speed compares with its value at Mach 1 in a duct with heating. |
| [`RayleighTotalTemperatureRatio`](#rayleightotaltemperatureratio) | Tells you how much heat the flow can still take before it reaches Mach 1. |
| [`RayleighTotalPressureRatio`](#rayleightotalpressureratio) | Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating. |
| [`RayleighMachFromTotalTemperatureRatio`](#rayleighmachfromtotaltemperatureratio) | Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. |
| [`RayleighMachFromTotalPressureRatio`](#rayleighmachfromtotalpressureratio) | Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. |
| [`RayleighMachFromPressureRatio`](#rayleighmachfrompressureratio) | Tells you the Mach number when you know the pressure compared with its value at Mach 1. |

Two named types choose one of two answers:

- `Regime` has the values `RegimeSubsonic` (the answer below Mach 1) and `RegimeSupersonic` (the answer above Mach 1).
- `ShockBranch` has the values `ShockBranchWeak` (the usual shock) and `ShockBranchStrong`.

Each example below prints the result and the error. The test of the package runs each example and compares its output with the text under it.

### `IsentropicTemperatureRatio`

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

- **Call:** `func IsentropicTemperatureRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `IsentropicTemperatureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio T0/T, the stagnation temperature over the local temperature (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.IsentropicTemperatureRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  1.7999999999999998 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `IsentropicPressureRatio`

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

- **Call:** `func IsentropicPressureRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `IsentropicPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio p0/p, the stagnation pressure over the local pressure (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.IsentropicPressureRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  7.824449066867264 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `IsentropicDensityRatio`

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

- **Call:** `func IsentropicDensityRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `IsentropicDensityRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio rho0/rho, the stagnation density over the local density (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.IsentropicDensityRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  4.3469161482595915 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `IsentropicAreaRatio`

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

- **Call:** `func IsentropicAreaRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `IsentropicAreaRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and greater than 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio A/A*, the flow area over the throat area (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.IsentropicAreaRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  1.6875 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `IsentropicMachFromTemperatureRatio`

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

- **Call:** `func IsentropicMachFromTemperatureRatio[T Float](gamma, ratio T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `IsentropicMachFromTemperatureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | T0/T, the stagnation temperature over the local temperature | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number (no unit), at least 0.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio below 1 gives `*NoValueError`. Give each input a value inside its range.
- **Example:**

  ```go
  result, err := fluidcompressible.IsentropicMachFromTemperatureRatio(1.4, 1.8)
  fmt.Println(result, err)
  ```

  ```text
  2 <nil>
  ```

- **Method:** Inverts the closed formula of the temperature ratio.

### `IsentropicMachFromPressureRatio`

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

- **Call:** `func IsentropicMachFromPressureRatio[T Float](gamma, ratio T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `IsentropicMachFromPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | p0/p, the stagnation pressure over the local pressure | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number (no unit), at least 0.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio below 1 gives `*NoValueError`. Give each input a value inside its range.
- **Example:**

  ```go
  result, err := fluidcompressible.IsentropicMachFromPressureRatio(1.4, 7.8244)
  fmt.Println(result, err)
  ```

  ```text
  1.999995968650538 <nil>
  ```

- **Method:** Inverts the closed formula of the pressure ratio.

### `IsentropicMachFromDensityRatio`

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

- **Call:** `func IsentropicMachFromDensityRatio[T Float](gamma, ratio T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `IsentropicMachFromDensityRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | rho0/rho, the stagnation density over the local density | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number (no unit), at least 0.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio below 1 gives `*NoValueError`. Give each input a value inside its range.
- **Example:**

  ```go
  result, err := fluidcompressible.IsentropicMachFromDensityRatio(1.4, 4.3469)
  fmt.Println(result, err)
  ```

  ```text
  1.9999966566040195 <nil>
  ```

- **Method:** Inverts the closed formula of the density ratio.

### `IsentropicMachFromAreaRatio`

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

- **Call:** `func IsentropicMachFromAreaRatio[T Float](gamma, ratio T, regime Regime) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `IsentropicMachFromAreaRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | A/A*, the flow area over the throat area | It is finite and at least 1 |
  | `regime` | `Regime` | none | which of the two possible answers you want | `RegimeSubsonic` or `RegimeSupersonic`. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio below 1 gives `*NoValueError`. Give each input a value inside its range.
  - `*NoConvergenceError` (test with `errors.Is(err, fluidcompressible.ErrNoConvergence)`): The solver does not finish. Check the inputs. If they are valid, report the case on the issues page.
- **Example:**

  ```go
  result, err := fluidcompressible.IsentropicMachFromAreaRatio(1.4, 1.6875, fluidcompressible.RegimeSupersonic)
  fmt.Println(result, err)
  ```

  ```text
  2 <nil>
  ```

- **Method:** Finds the root of the area ratio formula with a bracketing solver on the chosen branch.

### `NormalShockMach`

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

- **Call:** `func NormalShockMach[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `NormalShockMach[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound, before the shock | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio the Mach number after the shock (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.NormalShockMach(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.5773502691896257 <nil>
  ```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `NormalShockPressureRatio`

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

- **Call:** `func NormalShockPressureRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `NormalShockPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound, before the shock | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio p2/p1, the pressure after the shock over the pressure before it (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.NormalShockPressureRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  4.5 <nil>
  ```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `NormalShockDensityRatio`

**In plain words:** Tells you how much denser the gas gets across a straight shock.

- **Call:** `func NormalShockDensityRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `NormalShockDensityRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound, before the shock | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio rho2/rho1, the density after the shock over the density before it (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.NormalShockDensityRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  2.666666666666667 <nil>
  ```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `NormalShockTemperatureRatio`

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

- **Call:** `func NormalShockTemperatureRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `NormalShockTemperatureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound, before the shock | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio T2/T1, the temperature after the shock over the temperature before it (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.NormalShockTemperatureRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  1.6874999999999998 <nil>
  ```

- **Method:** Closed formula, the pressure ratio divided by the density ratio.

### `NormalShockTotalPressureRatio`

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

- **Call:** `func NormalShockTotalPressureRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `NormalShockTotalPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound, before the shock | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.NormalShockTotalPressureRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.7208738614847452 <nil>
  ```

- **Method:** Closed formula of the Mach number before the shock and gamma. A very small result becomes zero.

### `NormalShockPitotRatio`

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

- **Call:** `func NormalShockPitotRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `NormalShockPitotRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound, before the shock | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.NormalShockPitotRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  5.640440812823318 <nil>
  ```

- **Method:** Closed formula of the Mach number before the shock and gamma.

### `NormalShockMachFromPressureRatio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

- **Call:** `func NormalShockMachFromPressureRatio[T Float](gamma, ratio T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `NormalShockMachFromPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | p2/p1, the pressure after the shock over that before it | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio below 1 gives `*NoValueError`. Give each input a value inside its range.
- **Example:**

  ```go
  result, err := fluidcompressible.NormalShockMachFromPressureRatio(1.4, 4.5)
  fmt.Println(result, err)
  ```

  ```text
  2 <nil>
  ```

- **Method:** Inverts the closed formula of the pressure ratio.

### `NormalShockMachFromDensityRatio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

- **Call:** `func NormalShockMachFromDensityRatio[T Float](gamma, ratio T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `NormalShockMachFromDensityRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | rho2/rho1, the density after the shock over that before it | It is finite, at least 1 and below (gamma + 1) / (gamma - 1) |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio outside the range gives `*NoValueError`. Give each input a value inside its range.
- **Example:**

  ```go
  result, err := fluidcompressible.NormalShockMachFromDensityRatio(1.4, 2.5)
  fmt.Println(result, err)
  ```

  ```text
  1.889822365046136 <nil>
  ```

- **Method:** Inverts the closed formula of the density ratio.

### `NormalShockMachFromTemperatureRatio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

- **Call:** `func NormalShockMachFromTemperatureRatio[T Float](gamma, ratio T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `NormalShockMachFromTemperatureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | T2/T1, the temperature after the shock over that before it (absolute temperatures) | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio below 1 gives `*NoValueError`. Give each input a value inside its range.
- **Example:**

  ```go
  result, err := fluidcompressible.NormalShockMachFromTemperatureRatio(1.4, 1.6875)
  fmt.Println(result, err)
  ```

  ```text
  2 <nil>
  ```

- **Method:** Inverts the closed formula of the temperature ratio.

### `NormalShockMachFromDownstreamMach`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

- **Call:** `func NormalShockMachFromDownstreamMach[T Float](gamma, mach2 T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `NormalShockMachFromDownstreamMach[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach2` | `T` | no unit | the Mach number after the shock | It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach2` is outside its allowed range. A `mach2` outside the interval gives `*NoValueError`. Give each input a value inside its range.
- **Example:**

  ```go
  result, err := fluidcompressible.NormalShockMachFromDownstreamMach(1.4, 0.5774)
  fmt.Println(result, err)
  ```

  ```text
  1.9997093440032816 <nil>
  ```

- **Method:** Inverts the closed formula of the downstream Mach number.

### `NormalShockMachFromTotalPressureRatio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

- **Call:** `func NormalShockMachFromTotalPressureRatio[T Float](gamma, ratio T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `NormalShockMachFromTotalPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | p02/p01, the stagnation pressure after the shock over that before it | It is finite, above 0 and at most 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number before the shock (no unit), at least 1.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio of 0 or above 1 gives `*NoValueError`. Give each input a value inside its range.
  - `*NoConvergenceError` (test with `errors.Is(err, fluidcompressible.ErrNoConvergence)`): The solver does not finish. Check the inputs. If they are valid, report the case on the issues page.
- **Example:**

  ```go
  result, err := fluidcompressible.NormalShockMachFromTotalPressureRatio(1.4, 0.7209)
  fmt.Println(result, err)
  ```

  ```text
  1.9999440567359446 <nil>
  ```

- **Method:** Finds the root of the total pressure ratio formula with a bracketing solver.

### `ObliqueShockDeflection`

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

- **Call:** `func ObliqueShockDeflection[T Float](gamma, mach, beta T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `ObliqueShockDeflection[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 1 |
  | `beta` | `T` | radian | the angle between the shock wave and the flow direction | It is finite, greater than 0 and at most pi / 2 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The flow turning angle (radian).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): An input is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The shock angle is below the Mach angle, so no shock exists. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.ObliqueShockDeflection(1.4, 2.0, 0.6)
  fmt.Println(result, err)
  ```

  ```text
  0.08869651149690076 <nil>
  ```

- **Method:** Closed formula that links the shock angle, the Mach number and the turning angle.

### `ObliqueShockDownstreamMach`

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

- **Call:** `func ObliqueShockDownstreamMach[T Float](gamma, mach, beta T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `ObliqueShockDownstreamMach[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 1 |
  | `beta` | `T` | radian | the angle between the shock wave and the flow direction | It is finite, greater than 0 and at most pi / 2 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number after the shock (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): An input is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The shock angle is below the Mach angle, so no shock exists. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.ObliqueShockDownstreamMach(1.4, 2.0, 0.6)
  fmt.Println(result, err)
  ```

  ```text
  1.818337431884434 <nil>
  ```

- **Method:** Closed formula from the part of the Mach number normal to the shock and the turning angle.

### `ObliqueShockMaxDeflection`

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

- **Call:** `func ObliqueShockMaxDeflection[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `ObliqueShockMaxDeflection[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The largest turning angle (radian).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.ObliqueShockMaxDeflection(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.4009637700398578 <nil>
  ```

- **Method:** Closed formula for the maximum of the turning angle.

### `ObliqueShockMaxDeflectionWaveAngle`

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

- **Call:** `func ObliqueShockMaxDeflectionWaveAngle[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `ObliqueShockMaxDeflectionWaveAngle[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The shock angle (radian) at the largest turn.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.ObliqueShockMaxDeflectionWaveAngle(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  1.1286866219494172 <nil>
  ```

- **Method:** Closed formula for the shock angle at the maximum turn.

### `ObliqueShockSonicWaveAngle`

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

- **Call:** `func ObliqueShockSonicWaveAngle[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `ObliqueShockSonicWaveAngle[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The shock angle (radian) at which the Mach number after the shock is 1.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.ObliqueShockSonicWaveAngle(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  1.0731221769839805 <nil>
  ```

- **Method:** Closed formula for the shock angle where the Mach number after the shock is 1.

### `ObliqueShockSonicDeflection`

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

- **Call:** `func ObliqueShockSonicDeflection[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `ObliqueShockSonicDeflection[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The turning angle (radian) at which the Mach number after the shock is 1.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.ObliqueShockSonicDeflection(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.39629422874683873 <nil>
  ```

- **Method:** Closed formula for the turning angle where the Mach number after the shock is 1.

### `ObliqueShockWaveAngle`

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

- **Call:** `func ObliqueShockWaveAngle[T Float](gamma, mach, theta T, branch ShockBranch) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `ObliqueShockWaveAngle[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 1 |
  | `theta` | `T` | radian | the angle by which the flow turns | It is finite and at least 0 |
  | `branch` | `ShockBranch` | none | which of the two possible shocks you want | `ShockBranchWeak` or `ShockBranchStrong`. The weak shock is the usual one |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The shock angle (radian) of the branch that you chose.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma`, `mach` or `theta` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): `theta` is above the largest turn, so the shock is detached. Change the inputs so that the result exists and is finite.
  - `*NoConvergenceError` (test with `errors.Is(err, fluidcompressible.ErrNoConvergence)`): The solver does not finish. Check the inputs. If they are valid, report the case on the issues page.
- **Example:**

  ```go
  result, err := fluidcompressible.ObliqueShockWaveAngle(1.4, 2.0, 0.2, fluidcompressible.ShockBranchWeak)
  fmt.Println(result, err)
  ```

  ```text
  0.7146508785260834 <nil>
  ```

- **Method:** Finds the root of the turn formula with a bracketing solver on the chosen branch.

### `PrandtlMeyerAngle`

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

- **Call:** `func PrandtlMeyerAngle[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `PrandtlMeyerAngle[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Prandtl-Meyer angle (radian). It is 0 at Mach 1.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.PrandtlMeyerAngle(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.46041368208269473 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `PrandtlMeyerMaxAngle`

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

- **Call:** `func PrandtlMeyerMaxAngle[T Float](gamma T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `PrandtlMeyerMaxAngle[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The limit angle (radian).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is not finite. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.PrandtlMeyerMaxAngle(1.4)
  fmt.Println(result, err)
  ```

  ```text
  2.276853163690696 <nil>
  ```

- **Method:** Closed formula of gamma: the angle at infinite Mach number.

### `PrandtlMeyerMach`

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

- **Call:** `func PrandtlMeyerMach[T Float](gamma, nu T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `PrandtlMeyerMach[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `nu` | `T` | radian | the Prandtl-Meyer angle | It is finite, at least 0 and below the limit angle |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number (no unit), at least 1.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `nu` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): `nu` is at or above the limit angle. Change the inputs so that the result exists and is finite.
  - `*NoConvergenceError` (test with `errors.Is(err, fluidcompressible.ErrNoConvergence)`): The solver does not finish. Check the inputs. If they are valid, report the case on the issues page.
- **Example:**

  ```go
  result, err := fluidcompressible.PrandtlMeyerMach(1.4, 0.4604)
  fmt.Println(result, err)
  ```

  ```text
  1.999971562437461 <nil>
  ```

- **Method:** Finds the root of the Prandtl-Meyer formula with a bracketing solver.

### `ExpansionFanMach`

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

- **Call:** `func ExpansionFanMach[T Float](gamma, mach, turn T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `ExpansionFanMach[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the Mach number before the corner | It is finite and at least 1 |
  | `turn` | `T` | radian | the angle of the corner | It is finite and at least 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number after the corner (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): An input is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The sum of the Prandtl-Meyer angle and the turn reaches the limit angle. Change the inputs so that the result exists and is finite.
  - `*NoConvergenceError` (test with `errors.Is(err, fluidcompressible.ErrNoConvergence)`): The solver does not finish. Check the inputs. If they are valid, report the case on the issues page.
- **Example:**

  ```go
  result, err := fluidcompressible.ExpansionFanMach(1.4, 2.0, 0.1)
  fmt.Println(result, err)
  ```

  ```text
  2.2145667514301546 <nil>
  ```

- **Method:** Adds the turn to the Prandtl-Meyer angle, then inverts the formula.

### `MachAngle`

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

- **Call:** `func MachAngle[T Float](mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `MachAngle[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach angle (radian). It is pi / 2 at Mach 1.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is not finite. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.MachAngle(2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.5235987755982989 <nil>
  ```

- **Method:** The arcsine of one over the Mach number.

### `FannoTemperatureRatio`

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

- **Call:** `func FannoTemperatureRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `FannoTemperatureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.FannoTemperatureRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.6666666666666667 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `FannoPressureRatio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

- **Call:** `func FannoPressureRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `FannoPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and greater than 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.FannoPressureRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.408248290463863 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `FannoDensityRatio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

- **Call:** `func FannoDensityRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `FannoDensityRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and greater than 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio rho/rho*, the density over the density at Mach 1 (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.FannoDensityRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.6123724356957945 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `FannoVelocityRatio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

- **Call:** `func FannoVelocityRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `FannoVelocityRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio u/u*, the speed over the speed at Mach 1 (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.FannoVelocityRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  1.632993161855452 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `FannoTotalPressureRatio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

- **Call:** `func FannoTotalPressureRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `FannoTotalPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and greater than 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.FannoTotalPressureRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  1.6875 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `FannoFrictionParameter`

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

- **Call:** `func FannoFrictionParameter[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `FannoFrictionParameter[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and greater than 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.FannoFrictionParameter(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.3049965025814797 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `FannoMachFromFrictionParameter`

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `func FannoMachFromFrictionParameter[T Float](gamma, value T, regime Regime) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `FannoMachFromFrictionParameter[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `value` | `T` | no unit | the friction parameter | It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma |
  | `regime` | `Regime` | none | which of the two possible answers you want | `RegimeSubsonic` or `RegimeSupersonic`. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or the input value is outside its allowed range. A supersonic value at or above the limit gives `*NoValueError`. Give each input a value inside its range.
  - `*NoConvergenceError` (test with `errors.Is(err, fluidcompressible.ErrNoConvergence)`): The solver does not finish. Check the inputs. If they are valid, report the case on the issues page.
- **Example:**

  ```go
  result, err := fluidcompressible.FannoMachFromFrictionParameter(1.4, 0.305, fluidcompressible.RegimeSupersonic)
  fmt.Println(result, err)
  ```

  ```text
  2.0000117513684237 <nil>
  ```

- **Method:** Finds the root of the friction parameter formula with a bracketing solver.

### `FannoMachFromTotalPressureRatio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `func FannoMachFromTotalPressureRatio[T Float](gamma, ratio T, regime Regime) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `FannoMachFromTotalPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | p0/p0*, the stagnation pressure over that at Mach 1 | It is finite and at least 1 |
  | `regime` | `Regime` | none | which of the two possible answers you want | `RegimeSubsonic` or `RegimeSupersonic`. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio below 1 gives `*NoValueError`. Give each input a value inside its range.
  - `*NoConvergenceError` (test with `errors.Is(err, fluidcompressible.ErrNoConvergence)`): The solver does not finish. Check the inputs. If they are valid, report the case on the issues page.
- **Example:**

  ```go
  result, err := fluidcompressible.FannoMachFromTotalPressureRatio(1.4, 1.6875, fluidcompressible.RegimeSupersonic)
  fmt.Println(result, err)
  ```

  ```text
  2 <nil>
  ```

- **Method:** Finds the root of the total pressure formula with a bracketing solver.

### `FannoMachFromTemperatureRatio`

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

- **Call:** `func FannoMachFromTemperatureRatio[T Float](gamma, ratio T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `FannoMachFromTemperatureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | T/T*, the temperature over that at Mach 1 | It is finite, above 0 and below (gamma + 1) / 2 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio of 0 or above (gamma + 1) / 2 gives `*NoValueError`. Give each input a value inside its range.
- **Example:**

  ```go
  result, err := fluidcompressible.FannoMachFromTemperatureRatio(1.4, 0.6667)
  fmt.Println(result, err)
  ```

  ```text
  1.999887502460795 <nil>
  ```

- **Method:** Inverts the closed formula of the temperature ratio.

### `FannoMachFromPressureRatio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

- **Call:** `func FannoMachFromPressureRatio[T Float](gamma, ratio T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `FannoMachFromPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | p/p*, the pressure over that at Mach 1 | It is finite and above 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio of 0 gives `*NoValueError`. Give each input a value inside its range.
- **Example:**

  ```go
  result, err := fluidcompressible.FannoMachFromPressureRatio(1.4, 0.4082)
  fmt.Println(result, err)
  ```

  ```text
  2.0001637960957437 <nil>
  ```

- **Method:** Inverts the closed formula of the pressure ratio.

### `RayleighPressureRatio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

- **Call:** `func RayleighPressureRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `RayleighPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.RayleighPressureRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.36363636363636365 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `RayleighTemperatureRatio`

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

- **Call:** `func RayleighTemperatureRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `RayleighTemperatureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.RayleighTemperatureRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.5289256198347108 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `RayleighDensityRatio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

- **Call:** `func RayleighDensityRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `RayleighDensityRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and greater than 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio rho/rho*, the density over the density at Mach 1 (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.RayleighDensityRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.6875 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `RayleighVelocityRatio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

- **Call:** `func RayleighVelocityRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `RayleighVelocityRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio u/u*, the speed over the speed at Mach 1 (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.RayleighVelocityRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  1.4545454545454546 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `RayleighTotalTemperatureRatio`

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

- **Call:** `func RayleighTotalTemperatureRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `RayleighTotalTemperatureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.RayleighTotalTemperatureRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  0.7933884297520661 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `RayleighTotalPressureRatio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

- **Call:** `func RayleighTotalPressureRatio[T Float](gamma, mach T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `RayleighTotalPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `mach` | `T` | no unit | the flow speed divided by the speed of sound | It is finite and at least 0 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `mach` is outside its allowed range. Give each input a value inside its range.
  - `*NoValueError` (test with `errors.Is(err, fluidcompressible.ErrNoValue)`): The result is too large for the number type. Change the inputs so that the result exists and is finite.
- **Example:**

  ```go
  result, err := fluidcompressible.RayleighTotalPressureRatio(1.4, 2.0)
  fmt.Println(result, err)
  ```

  ```text
  1.503095978526041 <nil>
  ```

- **Method:** Closed formula of the Mach number and gamma.

### `RayleighMachFromTotalTemperatureRatio`

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `func RayleighMachFromTotalTemperatureRatio[T Float](gamma, ratio T, regime Regime) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `RayleighMachFromTotalTemperatureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | T0/T0*, the stagnation temperature over that at Mach 1 | It is finite and at least 0. The branch gives the upper limit |
  | `regime` | `Regime` | none | which of the two possible answers you want | `RegimeSubsonic` or `RegimeSupersonic`. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio outside the range of the branch gives `*NoValueError`. Give each input a value inside its range.
  - `*NoConvergenceError` (test with `errors.Is(err, fluidcompressible.ErrNoConvergence)`): The solver does not finish. Check the inputs. If they are valid, report the case on the issues page.
- **Example:**

  ```go
  result, err := fluidcompressible.RayleighMachFromTotalTemperatureRatio(1.4, 0.7934, fluidcompressible.RegimeSupersonic)
  fmt.Println(result, err)
  ```

  ```text
  1.9999422511874358 <nil>
  ```

- **Method:** Finds the root of the total temperature formula with a bracketing solver.

### `RayleighMachFromTotalPressureRatio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

- **Call:** `func RayleighMachFromTotalPressureRatio[T Float](gamma, ratio T, regime Regime) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `RayleighMachFromTotalPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | p0/p0*, the stagnation pressure over that at Mach 1 | It is finite and at least 0. The branch gives the range |
  | `regime` | `Regime` | none | which of the two possible answers you want | `RegimeSubsonic` or `RegimeSupersonic`. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number (no unit) on the branch that you chose.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio outside the range of the branch gives `*NoValueError`. Give each input a value inside its range.
  - `*NoConvergenceError` (test with `errors.Is(err, fluidcompressible.ErrNoConvergence)`): The solver does not finish. Check the inputs. If they are valid, report the case on the issues page.
- **Example:**

  ```go
  result, err := fluidcompressible.RayleighMachFromTotalPressureRatio(1.4, 1.5031, fluidcompressible.RegimeSupersonic)
  fmt.Println(result, err)
  ```

  ```text
  2.0000037838566724 <nil>
  ```

- **Method:** Finds the root of the total pressure formula with a bracketing solver.

### `RayleighMachFromPressureRatio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

- **Call:** `func RayleighMachFromPressureRatio[T Float](gamma, ratio T) (T, error)`. Pass `float64` values for double precision. Pass `float32` values, or write `RayleighMachFromPressureRatio[float32](...)`, for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | no unit | the ratio of specific heats of the gas | It is finite and greater than 1. Air is about 1.4 |
  | `ratio` | `T` | no unit | p/p*, the pressure over that at Mach 1 | It is finite, above 0 and below gamma + 1 |

- **Result:** `T` and `error`. On success the error is `nil` and the value is: The Mach number (no unit).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, fluidcompressible.ErrInvalidInput)`): `gamma` or `ratio` is outside its allowed range. A ratio of 0 or at least gamma + 1 gives `*NoValueError`. Give each input a value inside its range.
- **Example:**

  ```go
  result, err := fluidcompressible.RayleighMachFromPressureRatio(1.4, 0.3636)
  fmt.Println(result, err)
  ```

  ```text
  2.0001178654566836 <nil>
  ```

- **Method:** Inverts the closed formula of the pressure ratio.

## Errors

A function that fails returns zero and an error. The error is one of three types:

| Type | Test with `errors.Is` | Meaning |
| --- | --- | --- |
| `*InvalidInputError` | `ErrInvalidInput` | An input is outside its range. The field `Name` names the input. The field `Reason` tells why. |
| `*NoValueError` | `ErrNoValue` | The inputs are valid, but the result does not exist or is too large for the number type. The field `Reason` tells why. |
| `*NoConvergenceError` | `ErrNoConvergence` | The solver did not finish in its step limit. The field `Reason` tells why. |

Use `errors.Is(err, fluidcompressible.ErrInvalidInput)` to test the kind of error. It also works when another error wraps this one. Use `errors.As` to read the fields:

```go
var detail *fluidcompressible.InvalidInputError
if errors.As(err, &detail) {
	fmt.Println(detail.Name, detail.Reason)
}
```

The text of an error is `invalid input {name}: {reason}`, `no value: {reason}` or `no convergence: {reason}`. The checks run in the order of the arguments, with `gamma` first.

## Number types

- `Float` is the type set `~float32 | ~float64`. Your own types with these underlying types also work.
- An untyped number such as `1.4` makes a `float64` call. For single precision, give `float32` values or write the type: `fluidcompressible.MachAngle[float32](2.0)`.
- Single precision (`float32`) has about 7 decimal digits. Double precision (`float64`) has about 16.
- `Version` is the constant that holds the version of the library. Today it is `"0.1.2"`.

## Accuracy

The tests compare each result with a reference value from a high-precision calculation. The test data has 6,653 rows for `float64` and 6,609 rows for `float32`. Each row holds an allowed error: `|result - reference| <= k * eps * scale`. Here `eps` is `2^-52` for `float64` and `2^-23` for `float32`. Each row gives its own `k` and `scale`.

Every Go result is inside the allowed error of its row. The largest error that the validation report of the library lists is 127.9 units of `eps * scale`. That is the largest value of `|result - reference| / (eps * scale)` over the 100 cases (50 functions, both number types).

Go results can differ from the results of the Rust library in the last bits. Go computes the sine, the logarithm and other such functions with its own code. For `float32`, it computes them in `float64` and then rounds. The results are not bit for bit the same on all platforms.

The batch functions and `batch_kernel` are in the Rust library only.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, isentropic_temperature_ratio_u, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_u, isentropic_pressure_ratio_propagate, isentropic_density_ratio_u, isentropic_density_ratio_propagate, isentropic_area_ratio_u, isentropic_area_ratio_propagate, fanno_temperature_ratio_u, fanno_temperature_ratio_propagate, fanno_pressure_ratio_u, fanno_pressure_ratio_propagate, fanno_density_ratio_u, fanno_density_ratio_propagate, fanno_velocity_ratio_u, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_u, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_u, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_u, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_u, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_u, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_u, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_u, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_propagate, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate, normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_propagate, oblique_shock_deflection_u, oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u, rayleigh_pressure_ratio_u, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_u, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_u, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_u, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_u, prandtl_meyer_mach_propagate, expansion_fan_mach_u, expansion_fan_mach_propagate, mach_angle_u, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_u, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_u, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_u, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_u, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_u, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_u, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate

## Pipe flow with friction

These six functions give the flow of an ideal gas through a long pipe of constant inner diameter. Units are SI: pressure in Pa, temperature in K, gas constant `R` in J/(kg K), length and diameter in m, mass flux `G` in kg/(m^2 s), mass flow in kg/s. `friction_factor` is the Darcy factor (4 times the Fanning factor). `loss` is the loss number `f L / D`; add the loss coefficient `K` of fittings to it. All inputs are finite and greater than 0, except `mass_flux` and `mass_flow` (at least 0) and `loss` of the choke ratio (at least 0). Each call returns the value and an `error`. `*InvalidInputError` names the bad input. `*NoValueError` means that the inputs are valid but have no answer (for example a mass flux above the choked maximum).

- `IsothermalChokePressureRatio(loss)` returns `p1/p2*`, the pressure ratio at which isothermal flow chokes (no unit, at least 1).
- `IsothermalMassFlux(p1, p2, temperature, gasConstant, frictionFactor, length, diameter)` returns an `IsothermalFlow` with `MassFlux`, `OutletPressure` and `Choked`. `p2` must not exceed `p1`. Below the choke pressure the flow is choked and `OutletPressure` is the choke pressure.
- `IsothermalOutletPressure(p1, massFlux, temperature, gasConstant, frictionFactor, length, diameter)` returns the outlet pressure in Pa.
- `IsothermalInletPressure(p2, massFlux, temperature, gasConstant, frictionFactor, length, diameter)` returns the inlet pressure in Pa.
- `AdiabaticMassFlux(gamma, p1, t1, p2, gasConstant, loss)` returns an `AdiabaticFlow` with `MassFlux`, `Mach1`, `Mach2`, `Temperature2`, `OutletPressure` and `Choked`. The flow is subsonic. `gamma` is finite and greater than 1.
- `VolumetricFlowAtReference(massFlow, gasConstant, referencePressure, referenceTemperature)` returns the volume flow in m^3/s.

All six accept `float32` and `float64`. Example:

```go
flow, err := fluidcompressible.IsothermalMassFlux(5.0e5, 4.5e5, 300.0, 287.05, 0.02, 100.0, 0.05)
fmt.Printf("%.6g %.6g %v %v\n", flow.MassFlux, flow.OutletPressure, flow.Choked, err)
```

```text
117.121 450000 false <nil>
```

The tests compare these functions with the reference rows of `tests/pipe_flow/refs.rs`, read in place, with the tolerances of the Rust test, and test invalid input.

## Numbers with an uncertainty (optional)

Use this section when an input is a measurement with a known error. The plain calls above do not change.
A function with the ending `U` takes one `Measured` number (a value and a `StdDev`) for each input, in the order of the plain function.

```go
plain, err := fluidcompressible.IsentropicPressureRatio(1.4, 2.0)
gamma, _ := fluidcompressible.NewMeasured(1.4, 0.0)
mach, _ := fluidcompressible.NewMeasured(2.0, 0.02)
measured, err := fluidcompressible.IsentropicPressureRatioU(gamma, mach)
// measured.Value equals plain; measured.StdDev is the standard deviation
```

A worked example in each language is in the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

The newest release is first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/CHANGELOG.md).

### Unreleased

- The Go package is on proxy.golang.org: `go get ricemath.com/fluid-compressible@v0.1.2`. You can also build it from a checkout, as the Install section shows.
- A page in plain words explains each function.

### 0.1.2

- First version of the Go package. The version is the version of the Rust library.
- It has all 50 functions: isentropic flow, normal shock, oblique shock, Prandtl-Meyer expansion, Fanno flow and Rayleigh flow, with the inverse functions.
- It has the types `Float`, `Regime` and `ShockBranch`, the three error types and the constant `Version`.
- Where an inverse function has two answers, you choose one with `Regime` or `ShockBranch`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-compressible/issues).

## Technical notes

This part is for maintainers.

- The Go package ports the Rust crate. It takes the same steps as the Rust code. The module path is `ricemath.com/fluid-compressible`. The folder `go/` holds the module. It has no `require` line, no `go.sum` file and no `replace` line.
- Each release is a git tag of the form `go/vX.Y.Z`. Version v0 makes no stability promise.
- The optional folder `go/cgo` holds a second package. It calls the C library. It needs a C compiler and the static library of the Rust code. Its build tag is `ricemath_capi`.
- The Go tests replay the generated test data of the repository. They check the error kinds and the argument names, the identities, the monotonic order and the round trips of the inverse functions.
- The gate runs `go build`, `go vet`, `staticcheck`, `golangci-lint` and the tests with the race detector when a C compiler exists. It builds for `linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm` and `linux/s390x`. It sets `GOTOOLCHAIN=local`, `GOPROXY=off` and `GOWORK=off`.
- The examples on this page are run by `go/readme_examples_test.go`. It compares each printed result with the text under the example.
- The longer description of the package is in [docs/go.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/go.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

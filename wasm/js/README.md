# @ricemath/fluid-compressible, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/vb/README.md)

This library does the arithmetic of gas flow at high speed. Think of air that rushes through a rocket nozzle, a jet engine inlet or a supersonic wind tunnel. At such speeds the air gets squeezed and heated, and simple rules do not work. The library gives you the right formulas, ready to call from your own program. Engineers, students and hobby builders use it. For example, air moves at twice the speed of sound. You call `isentropic_pressure_ratio` and learn that the pressure in the tank that feeds this flow is about 7.8 times the pressure in the flow. The library assumes a perfect gas (a gas with simple, constant properties). Each function checks its inputs and returns an error when an input makes no sense.
In JavaScript and TypeScript, a function that cannot give an answer throws a `CompressibleError`.

## Install

```sh
npm install @ricemath/fluid-compressible
```

- Use Node 22 or later, or a browser with WebAssembly. The package works on every platform that runs one of these.
- The package is an ES module only. It has TypeScript types (`compressible.d.ts`).
- Import line: `import { load } from "@ricemath/fluid-compressible";`

## Quick start

A program for Node. `load()` reads the packaged `.wasm` file and gives an object `flow`. The object `flow.f64` computes in 64-bit numbers. The object `flow.f32` computes in 32-bit numbers.

```js
import { load } from "@ricemath/fluid-compressible";

const flow = await load();
console.log(flow.f64.isentropicAreaRatio(1.4, 1));
console.log(flow.f64.normalShockMach(1.4, 2));
console.log(flow.f64.normalShockTotalPressureRatio(1.4, 2));
```

```text
1
0.5773502691896257
0.7208738614847452
```

A program that shows an error. The ratio of specific heats `gamma` must be greater than 1, so the call throws.

```js
import { CompressibleError, load } from "@ricemath/fluid-compressible";

const flow = await load();
try {
  flow.f64.isentropicPressureRatio(1, 2);
} catch (error) {
  if (!(error instanceof CompressibleError)) throw error;
  console.log(error.status, error.code, error.input);
  console.log(error.reason);
}
```

```text
1 invalid_input gamma
must be finite and greater than 1
```

In a browser, `load()` with no argument uses `fetch` to read the file `compressible.wasm` that is next to `compressible.js`.
A bundler can move the `.wasm` file. Then fetch the bytes yourself. Pass the bytes, or a compiled `WebAssembly.Module`, to `load()`.

```js
import { load } from "@ricemath/fluid-compressible";

const bytes = await (await fetch("/assets/compressible.wasm")).arrayBuffer();
const flow = await load(bytes);
console.log(flow.version);
```

In TypeScript, the same calls have types:

```ts
import { load, type Regime } from "@ricemath/fluid-compressible";

const flow = await load();
const regime: Regime = "supersonic";
const mach: number = flow.f64.isentropicMachFromAreaRatio(1.4, 1.6875, regime);
```

## Functions

`load()` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
The objects `f64` and `f32` have the same functions.
The method `call(name, args, branch)` calls a function by its snake_case name.
The first argument of every function is `gamma`, the ratio of specific heats.
A function with two answers needs a `regime` or a shock `branch`. There is no default.
The examples of this section use the object `flow` of the quick start.

| Function | What it does |
| --- | --- |
| [`isentropicTemperatureRatio`](#isentropictemperatureratio) | Tells you how much colder the moving gas is than the same gas at rest. |
| [`isentropicPressureRatio`](#isentropicpressureratio) | Tells you how much lower the pressure is in the moving gas than in the same gas at rest. |
| [`isentropicDensityRatio`](#isentropicdensityratio) | Tells you how much less dense the moving gas is than the same gas at rest. |
| [`isentropicAreaRatio`](#isentropicarearatio) | Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). |
| [`isentropicMachFromTemperatureRatio`](#isentropicmachfromtemperatureratio) | Tells you the Mach number when you know the ratio of tank temperature to local temperature. |
| [`isentropicMachFromPressureRatio`](#isentropicmachfrompressureratio) | Tells you the Mach number when you know the ratio of tank pressure to local pressure. |
| [`isentropicMachFromDensityRatio`](#isentropicmachfromdensityratio) | Tells you the Mach number when you know the ratio of tank density to local density. |
| [`isentropicMachFromAreaRatio`](#isentropicmachfromarearatio) | Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. |
| [`normalShockMach`](#normalshockmach) | Tells you how fast the gas moves after a straight shock, as a Mach number. |
| [`normalShockPressureRatio`](#normalshockpressureratio) | Tells you how much the pressure rises across a straight shock. |
| [`normalShockDensityRatio`](#normalshockdensityratio) | Tells you how much denser the gas gets across a straight shock. |
| [`normalShockTemperatureRatio`](#normalshocktemperatureratio) | Tells you how much hotter the gas gets across a straight shock. |
| [`normalShockTotalPressureRatio`](#normalshocktotalpressureratio) | Tells you how much of the stagnation pressure a straight shock destroys. |
| [`normalShockPitotRatio`](#normalshockpitotratio) | Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. |
| [`normalShockMachFromPressureRatio`](#normalshockmachfrompressureratio) | Tells you how fast the flow was before a straight shock, when you know the pressure jump. |
| [`normalShockMachFromDensityRatio`](#normalshockmachfromdensityratio) | Tells you how fast the flow was before a straight shock, when you know the density jump. |
| [`normalShockMachFromTemperatureRatio`](#normalshockmachfromtemperatureratio) | Tells you how fast the flow was before a straight shock, when you know the temperature jump. |
| [`normalShockMachFromDownstreamMach`](#normalshockmachfromdownstreammach) | Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock. |
| [`normalShockMachFromTotalPressureRatio`](#normalshockmachfromtotalpressureratio) | Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost. |
| [`obliqueShockDeflection`](#obliqueshockdeflection) | Tells you how far a slanted shock turns the flow, when you know the angle of the shock. |
| [`obliqueShockDownstreamMach`](#obliqueshockdownstreammach) | Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock. |
| [`obliqueShockMaxDeflection`](#obliqueshockmaxdeflection) | Tells you the largest turn that an attached slanted shock can make at a given Mach number. |
| [`obliqueShockMaxDeflectionWaveAngle`](#obliqueshockmaxdeflectionwaveangle) | Tells you the angle of the shock when the turn is the largest one possible. |
| [`obliqueShockSonicWaveAngle`](#obliqueshocksonicwaveangle) | Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. |
| [`obliqueShockSonicDeflection`](#obliqueshocksonicdeflection) | Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1. |
| [`obliqueShockWaveAngle`](#obliqueshockwaveangle) | Tells you the angle of the shock that a wedge makes, when you know the wedge turn. |
| [`prandtlMeyerAngle`](#prandtlmeyerangle) | Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. |
| [`prandtlMeyerMaxAngle`](#prandtlmeyermaxangle) | Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give. |
| [`prandtlMeyerMach`](#prandtlmeyermach) | Tells you the Mach number that goes with a given Prandtl-Meyer angle. |
| [`expansionFanMach`](#expansionfanmach) | Tells you the Mach number after a flow turns around a convex corner. |
| [`machAngle`](#machangle) | Tells you the angle of the faint wave that a supersonic flow makes. |
| [`fannoTemperatureRatio`](#fannotemperatureratio) | Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction. |
| [`fannoPressureRatio`](#fannopressureratio) | Tells you how the pressure compares with its value at Mach 1 in a duct with friction. |
| [`fannoDensityRatio`](#fannodensityratio) | Tells you how the density compares with its value at Mach 1 in a duct with friction. |
| [`fannoVelocityRatio`](#fannovelocityratio) | Tells you how the gas speed compares with its value at Mach 1 in a duct with friction. |
| [`fannoTotalPressureRatio`](#fannototalpressureratio) | Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. |
| [`fannoFrictionParameter`](#fannofrictionparameter) | Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. |
| [`fannoMachFromFrictionParameter`](#fannomachfromfrictionparameter) | Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. |
| [`fannoMachFromTotalPressureRatio`](#fannomachfromtotalpressureratio) | Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. |
| [`fannoMachFromTemperatureRatio`](#fannomachfromtemperatureratio) | Tells you the Mach number when you know the temperature compared with its value at Mach 1. |
| [`fannoMachFromPressureRatio`](#fannomachfrompressureratio) | Tells you the Mach number when you know the pressure compared with its value at Mach 1. |
| [`rayleighPressureRatio`](#rayleighpressureratio) | Tells you how the pressure compares with its value at Mach 1 in a duct with heating. |
| [`rayleighTemperatureRatio`](#rayleightemperatureratio) | Tells you how the temperature compares with its value at Mach 1 in a duct with heating. |
| [`rayleighDensityRatio`](#rayleighdensityratio) | Tells you how the density compares with its value at Mach 1 in a duct with heating. |
| [`rayleighVelocityRatio`](#rayleighvelocityratio) | Tells you how the gas speed compares with its value at Mach 1 in a duct with heating. |
| [`rayleighTotalTemperatureRatio`](#rayleightotaltemperatureratio) | Tells you how much heat the flow can still take before it reaches Mach 1. |
| [`rayleighTotalPressureRatio`](#rayleightotalpressureratio) | Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating. |
| [`rayleighMachFromTotalTemperatureRatio`](#rayleighmachfromtotaltemperatureratio) | Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. |
| [`rayleighMachFromTotalPressureRatio`](#rayleighmachfromtotalpressureratio) | Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. |
| [`rayleighMachFromPressureRatio`](#rayleighmachfrompressureratio) | Tells you the Mach number when you know the pressure compared with its value at Mach 1. |

### Words to know

- **Mach number:** the speed of the flow divided by the speed of sound in the same gas. Mach 1 is the speed of sound. Below Mach 1 the flow is subsonic. Above Mach 1 it is supersonic.
- **Ratio of specific heats (`gamma`):** a number that tells how the gas stores heat. It is about 1.4 for air. It must be greater than 1.
- **Perfect gas:** a gas with simple properties that do not change with temperature.
- **Stagnation state:** the state of the gas when it is brought to rest without loss. Its values have a zero in the name, for example `p0` and `T0`.
- **Isentropic flow:** flow with no friction, no heat exchange and no shock.
- **Throat:** the narrowest part of a nozzle. The Mach number is 1 there in a choked nozzle.
- **Normal shock:** a thin front that stands square to a supersonic flow. The flow slows down across it.
- **Oblique shock:** a slanted shock front. It forms when supersonic flow meets a wedge or a corner.
- **Wave angle (`beta`):** the angle between a shock and the flow direction.
- **Turning angle (`theta`):** the angle by which a shock turns the flow.
- **Weak and strong shock:** the two shock angles that fit one turn. The weak shock is the usual one.
- **Prandtl-Meyer expansion:** a fan of waves that speeds up a supersonic flow around a convex corner.
- **Mach angle:** the angle of the faint wave that a supersonic flow makes.
- **Fanno flow:** flow in a constant-area duct with friction and no heat exchange.
- **Rayleigh flow:** flow in a constant-area duct with heat exchange and no friction.
- **Subsonic and supersonic branch:** the two possible answers of an inverse function. You choose one with the argument `regime`.
- **Radian:** a unit of angle. 180 degrees are pi radians.
- **Pitot tube:** a probe that faces the flow and measures its stagnation pressure.

### `isentropicTemperatureRatio`

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

**Call:** `flow.f64.isentropicTemperatureRatio(gamma, mach)` gives a `number`. `flow.f32.isentropicTemperatureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** A `number`. The ratio T0/T, the stagnation temperature over the local temperature (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.isentropicTemperatureRatio(1.4, 2));
console.log(flow.f32.isentropicTemperatureRatio(1.4, 2));
```

```text
1.7999999999999998
1.7999999523162842
```

**Method:** Closed formula of the Mach number and gamma.

### `isentropicPressureRatio`

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

**Call:** `flow.f64.isentropicPressureRatio(gamma, mach)` gives a `number`. `flow.f32.isentropicPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** A `number`. The ratio p0/p, the stagnation pressure over the local pressure (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.isentropicPressureRatio(1.4, 2));
console.log(flow.f32.isentropicPressureRatio(1.4, 2));
```

```text
7.824449066867264
7.82444953918457
```

**Method:** Closed formula of the Mach number and gamma.

### `isentropicDensityRatio`

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

**Call:** `flow.f64.isentropicDensityRatio(gamma, mach)` gives a `number`. `flow.f32.isentropicDensityRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** A `number`. The ratio rho0/rho, the stagnation density over the local density (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.isentropicDensityRatio(1.4, 2));
console.log(flow.f32.isentropicDensityRatio(1.4, 2));
```

```text
4.3469161482595915
4.3469157218933105
```

**Method:** Closed formula of the Mach number and gamma.

### `isentropicAreaRatio`

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

**Call:** `flow.f64.isentropicAreaRatio(gamma, mach)` gives a `number`. `flow.f32.isentropicAreaRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

**Result:** A `number`. The ratio A/A*, the flow area over the throat area (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.isentropicAreaRatio(1.4, 2));
console.log(flow.f32.isentropicAreaRatio(1.4, 2));
```

```text
1.6875
1.6874998807907104
```

**Method:** Closed formula of the Mach number and gamma.

### `isentropicMachFromTemperatureRatio`

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

**Call:** `flow.f64.isentropicMachFromTemperatureRatio(gamma, ratio)` gives a `number`. `flow.f32.isentropicMachFromTemperatureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | T0/T, the stagnation temperature over the local temperature. | It is finite and at least 1. |

**Result:** A `number`. The Mach number (no unit), at least 0.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio below 1 gives code `no_value`.
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.isentropicMachFromTemperatureRatio(1.4, 1.8));
console.log(flow.f32.isentropicMachFromTemperatureRatio(1.4, 1.8));
```

```text
2
2
```

**Method:** Inverts the closed formula of the temperature ratio.

### `isentropicMachFromPressureRatio`

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

**Call:** `flow.f64.isentropicMachFromPressureRatio(gamma, ratio)` gives a `number`. `flow.f32.isentropicMachFromPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | p0/p, the stagnation pressure over the local pressure. | It is finite and at least 1. |

**Result:** A `number`. The Mach number (no unit), at least 0.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio below 1 gives code `no_value`.
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.isentropicMachFromPressureRatio(1.4, 7.8));
console.log(flow.f32.isentropicMachFromPressureRatio(1.4, 7.8));
```

```text
1.9979880056720705
1.997987985610962
```

**Method:** Inverts the closed formula of the pressure ratio.

### `isentropicMachFromDensityRatio`

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

**Call:** `flow.f64.isentropicMachFromDensityRatio(gamma, ratio)` gives a `number`. `flow.f32.isentropicMachFromDensityRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | rho0/rho, the stagnation density over the local density. | It is finite and at least 1. |

**Result:** A `number`. The Mach number (no unit), at least 0.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio below 1 gives code `no_value`.
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.isentropicMachFromDensityRatio(1.4, 4.3));
console.log(flow.f32.isentropicMachFromDensityRatio(1.4, 4.3));
```

```text
1.9902308310533225
1.9902307987213135
```

**Method:** Inverts the closed formula of the density ratio.

### `isentropicMachFromAreaRatio`

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

**Call:** `flow.f64.isentropicMachFromAreaRatio(gamma, ratio, regime)` gives a `number`. `flow.f32.isentropicMachFromAreaRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number, regime: Regime) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | A/A*, the flow area over the throat area. | It is finite and at least 1. |
| `regime` | `"subsonic"` or `"supersonic"` | none | which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. | required; there is no default |

**Result:** A `number`. The Mach number (no unit) on the branch that you chose.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio below 1 gives code `no_value`.
- The solver does not finish (`CompressibleError`, code `no_convergence`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.isentropicMachFromAreaRatio(1.4, 1.6875, "supersonic"));
console.log(flow.f32.isentropicMachFromAreaRatio(1.4, 1.6875, "supersonic"));
```

```text
2
2
```

**Method:** Finds the root of the area ratio formula with a bracketing solver on the chosen branch.

### `normalShockMach`

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

**Call:** `flow.f64.normalShockMach(gamma, mach)` gives a `number`. `flow.f32.normalShockMach` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

**Result:** A `number`. The ratio the Mach number after the shock (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.normalShockMach(1.4, 2));
console.log(flow.f32.normalShockMach(1.4, 2));
```

```text
0.5773502691896257
0.5773502588272095
```

**Method:** Closed formula of the Mach number before the shock and gamma.

### `normalShockPressureRatio`

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

**Call:** `flow.f64.normalShockPressureRatio(gamma, mach)` gives a `number`. `flow.f32.normalShockPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

**Result:** A `number`. The ratio p2/p1, the pressure after the shock over the pressure before it (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.normalShockPressureRatio(1.4, 2));
console.log(flow.f32.normalShockPressureRatio(1.4, 2));
```

```text
4.5
4.5
```

**Method:** Closed formula of the Mach number before the shock and gamma.

### `normalShockDensityRatio`

**In plain words:** Tells you how much denser the gas gets across a straight shock.

**Call:** `flow.f64.normalShockDensityRatio(gamma, mach)` gives a `number`. `flow.f32.normalShockDensityRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

**Result:** A `number`. The ratio rho2/rho1, the density after the shock over the density before it (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.normalShockDensityRatio(1.4, 2));
console.log(flow.f32.normalShockDensityRatio(1.4, 2));
```

```text
2.666666666666667
2.6666667461395264
```

**Method:** Closed formula of the Mach number before the shock and gamma.

### `normalShockTemperatureRatio`

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

**Call:** `flow.f64.normalShockTemperatureRatio(gamma, mach)` gives a `number`. `flow.f32.normalShockTemperatureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

**Result:** A `number`. The ratio T2/T1, the temperature after the shock over the temperature before it (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.normalShockTemperatureRatio(1.4, 2));
console.log(flow.f32.normalShockTemperatureRatio(1.4, 2));
```

```text
1.6874999999999998
1.6874998807907104
```

**Method:** Closed formula, the pressure ratio divided by the density ratio.

### `normalShockTotalPressureRatio`

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

**Call:** `flow.f64.normalShockTotalPressureRatio(gamma, mach)` gives a `number`. `flow.f32.normalShockTotalPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

**Result:** A `number`. The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.normalShockTotalPressureRatio(1.4, 2));
console.log(flow.f32.normalShockTotalPressureRatio(1.4, 2));
```

```text
0.7208738614847452
0.7208740711212158
```

**Method:** Closed formula of the Mach number before the shock and gamma. A very small result becomes zero.

### `normalShockPitotRatio`

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

**Call:** `flow.f64.normalShockPitotRatio(gamma, mach)` gives a `number`. `flow.f32.normalShockPitotRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound, before the shock. | It is finite and at least 1. |

**Result:** A `number`. The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.normalShockPitotRatio(1.4, 2));
console.log(flow.f32.normalShockPitotRatio(1.4, 2));
```

```text
5.640440812823318
5.640440940856934
```

**Method:** Closed formula of the Mach number before the shock and gamma.

### `normalShockMachFromPressureRatio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

**Call:** `flow.f64.normalShockMachFromPressureRatio(gamma, ratio)` gives a `number`. `flow.f32.normalShockMachFromPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | p2/p1, the pressure after the shock over that before it. | It is finite and at least 1. |

**Result:** A `number`. The Mach number before the shock (no unit), at least 1.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio below 1 gives code `no_value`.
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.normalShockMachFromPressureRatio(1.4, 4.5));
console.log(flow.f32.normalShockMachFromPressureRatio(1.4, 4.5));
```

```text
2
2
```

**Method:** Inverts the closed formula of the pressure ratio.

### `normalShockMachFromDensityRatio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

**Call:** `flow.f64.normalShockMachFromDensityRatio(gamma, ratio)` gives a `number`. `flow.f32.normalShockMachFromDensityRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | rho2/rho1, the density after the shock over that before it. | It is finite, at least 1 and below (gamma + 1) / (gamma - 1). |

**Result:** A `number`. The Mach number before the shock (no unit), at least 1.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio outside the range gives code `no_value`.
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.normalShockMachFromDensityRatio(1.4, 2.2));
console.log(flow.f32.normalShockMachFromDensityRatio(1.4, 2.2));
```

```text
1.7013926184468013
1.701392650604248
```

**Method:** Inverts the closed formula of the density ratio.

### `normalShockMachFromTemperatureRatio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

**Call:** `flow.f64.normalShockMachFromTemperatureRatio(gamma, ratio)` gives a `number`. `flow.f32.normalShockMachFromTemperatureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | T2/T1, the temperature after the shock over that before it (absolute temperatures). | It is finite and at least 1. |

**Result:** A `number`. The Mach number before the shock (no unit), at least 1.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio below 1 gives code `no_value`.
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.normalShockMachFromTemperatureRatio(1.4, 1.6));
console.log(flow.f32.normalShockMachFromTemperatureRatio(1.4, 1.6));
```

```text
1.8898223650461363
1.8898226022720337
```

**Method:** Inverts the closed formula of the temperature ratio.

### `normalShockMachFromDownstreamMach`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

**Call:** `flow.f64.normalShockMachFromDownstreamMach(gamma, mach2)` gives a `number`. `flow.f32.normalShockMachFromDownstreamMach` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach2: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach2` | `number` | no unit | the Mach number after the shock. | It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1. |

**Result:** A `number`. The Mach number before the shock (no unit), at least 1.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach2` is outside its allowed range (`CompressibleError`, code `invalid_input`). A `mach2` outside the interval gives code `no_value`.
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.normalShockMachFromDownstreamMach(1.4, 0.5773502691896257));
console.log(flow.f32.normalShockMachFromDownstreamMach(1.4, 0.5773502691896257));
```

```text
2
2
```

**Method:** Inverts the closed formula of the downstream Mach number.

### `normalShockMachFromTotalPressureRatio`

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

**Call:** `flow.f64.normalShockMachFromTotalPressureRatio(gamma, ratio)` gives a `number`. `flow.f32.normalShockMachFromTotalPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | p02/p01, the stagnation pressure after the shock over that before it. | It is finite, above 0 and at most 1. |

**Result:** A `number`. The Mach number before the shock (no unit), at least 1.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio of 0 or above 1 gives code `no_value`.
- The solver does not finish (`CompressibleError`, code `no_convergence`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.normalShockMachFromTotalPressureRatio(1.4, 0.72));
console.log(flow.f32.normalShockMachFromTotalPressureRatio(1.4, 0.72));
```

```text
2.001870227637117
2.0018703937530518
```

**Method:** Finds the root of the total pressure ratio formula with a bracketing solver.

### `obliqueShockDeflection`

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

**Call:** `flow.f64.obliqueShockDeflection(gamma, mach, beta)` gives a `number`. `flow.f32.obliqueShockDeflection` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number, beta: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 1. |
| `beta` | `number` | radian | the angle between the shock wave and the flow direction. | It is finite, greater than 0 and at most pi / 2. |

**Result:** A `number`. The flow turning angle (radian).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- An input is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The shock angle is below the Mach angle, so no shock exists (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.obliqueShockDeflection(1.4, 2, 0.8));
console.log(flow.f32.obliqueShockDeflection(1.4, 2, 0.8));
```

```text
0.2681158166305909
0.2681157886981964
```

**Method:** Closed formula that links the shock angle, the Mach number and the turning angle.

### `obliqueShockDownstreamMach`

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

**Call:** `flow.f64.obliqueShockDownstreamMach(gamma, mach, beta)` gives a `number`. `flow.f32.obliqueShockDownstreamMach` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number, beta: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 1. |
| `beta` | `number` | radian | the angle between the shock wave and the flow direction. | It is finite, greater than 0 and at most pi / 2. |

**Result:** A `number`. The Mach number after the shock (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- An input is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The shock angle is below the Mach angle, so no shock exists (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.obliqueShockDownstreamMach(1.4, 2, 0.8));
console.log(flow.f32.obliqueShockDownstreamMach(1.4, 2, 0.8));
```

```text
1.4305889427064626
1.430588960647583
```

**Method:** Closed formula from the part of the Mach number normal to the shock and the turning angle.

### `obliqueShockMaxDeflection`

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

**Call:** `flow.f64.obliqueShockMaxDeflection(gamma, mach)` gives a `number`. `flow.f32.obliqueShockMaxDeflection` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 1. |

**Result:** A `number`. The largest turning angle (radian).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.obliqueShockMaxDeflection(1.4, 2));
console.log(flow.f32.obliqueShockMaxDeflection(1.4, 2));
```

```text
0.4009637700398578
0.4009637236595154
```

**Method:** Closed formula for the maximum of the turning angle.

### `obliqueShockMaxDeflectionWaveAngle`

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

**Call:** `flow.f64.obliqueShockMaxDeflectionWaveAngle(gamma, mach)` gives a `number`. `flow.f32.obliqueShockMaxDeflectionWaveAngle` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 1. |

**Result:** A `number`. The shock angle (radian) at the largest turn.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.obliqueShockMaxDeflectionWaveAngle(1.4, 2));
console.log(flow.f32.obliqueShockMaxDeflectionWaveAngle(1.4, 2));
```

```text
1.1286866219494172
1.1286866664886475
```

**Method:** Closed formula for the shock angle at the maximum turn.

### `obliqueShockSonicWaveAngle`

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

**Call:** `flow.f64.obliqueShockSonicWaveAngle(gamma, mach)` gives a `number`. `flow.f32.obliqueShockSonicWaveAngle` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 1. |

**Result:** A `number`. The shock angle (radian) at which the Mach number after the shock is 1.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.obliqueShockSonicWaveAngle(1.4, 2));
console.log(flow.f32.obliqueShockSonicWaveAngle(1.4, 2));
```

```text
1.0731221769839805
1.0731221437454224
```

**Method:** Closed formula for the shock angle where the Mach number after the shock is 1.

### `obliqueShockSonicDeflection`

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

**Call:** `flow.f64.obliqueShockSonicDeflection(gamma, mach)` gives a `number`. `flow.f32.obliqueShockSonicDeflection` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 1. |

**Result:** A `number`. The turning angle (radian) at which the Mach number after the shock is 1.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.obliqueShockSonicDeflection(1.4, 2));
console.log(flow.f32.obliqueShockSonicDeflection(1.4, 2));
```

```text
0.39629422874683873
0.3962942957878113
```

**Method:** Closed formula for the turning angle where the Mach number after the shock is 1.

### `obliqueShockWaveAngle`

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

**Call:** `flow.f64.obliqueShockWaveAngle(gamma, mach, theta, branch)` gives a `number`. `flow.f32.obliqueShockWaveAngle` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number, theta: number, branch: ShockBranch) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 1. |
| `theta` | `number` | radian | the angle by which the flow turns. | It is finite and at least 0. |
| `branch` | `"weak"` or `"strong"` | none | which of the two possible shocks you want. The weak shock is the usual one. | required; there is no default |

**Result:** A `number`. The shock angle (radian) of the branch that you chose.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma`, `mach` or `theta` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- `theta` is above the largest turn, so the shock is detached (`CompressibleError`, code `no_value`).
- The solver does not finish (`CompressibleError`, code `no_convergence`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.obliqueShockWaveAngle(1.4, 2, 0.2, "weak"));
console.log(flow.f32.obliqueShockWaveAngle(1.4, 2, 0.2, "weak"));
```

```text
0.7146508785260833
0.7146508693695068
```

**Method:** Finds the root of the turn formula with a bracketing solver on the chosen branch.

### `prandtlMeyerAngle`

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

**Call:** `flow.f64.prandtlMeyerAngle(gamma, mach)` gives a `number`. `flow.f32.prandtlMeyerAngle` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 1. |

**Result:** A `number`. The Prandtl-Meyer angle (radian). It is 0 at Mach 1.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.prandtlMeyerAngle(1.4, 2));
console.log(flow.f32.prandtlMeyerAngle(1.4, 2));
```

```text
0.46041368208269473
0.46041369438171387
```

**Method:** Closed formula of the Mach number and gamma.

### `prandtlMeyerMaxAngle`

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

**Call:** `flow.f64.prandtlMeyerMaxAngle(gamma)` gives a `number`. `flow.f32.prandtlMeyerMaxAngle` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |

**Result:** A `number`. The limit angle (radian).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is not finite (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.prandtlMeyerMaxAngle(1.4));
console.log(flow.f32.prandtlMeyerMaxAngle(1.4));
```

```text
2.276853163690696
2.276853322982788
```

**Method:** Closed formula of gamma: the angle at infinite Mach number.

### `prandtlMeyerMach`

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

**Call:** `flow.f64.prandtlMeyerMach(gamma, nu)` gives a `number`. `flow.f32.prandtlMeyerMach` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, nu: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `nu` | `number` | radian | the Prandtl-Meyer angle. | It is finite, at least 0 and below the limit angle. |

**Result:** A `number`. The Mach number (no unit), at least 1.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `nu` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- `nu` is at or above the limit angle (`CompressibleError`, code `no_value`).
- The solver does not finish (`CompressibleError`, code `no_convergence`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.prandtlMeyerMach(1.4, 0.5));
console.log(flow.f32.prandtlMeyerMach(1.4, 0.5));
```

```text
2.0832636491600547
2.083263635635376
```

**Method:** Finds the root of the Prandtl-Meyer formula with a bracketing solver.

### `expansionFanMach`

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

**Call:** `flow.f64.expansionFanMach(gamma, mach, turn)` gives a `number`. `flow.f32.expansionFanMach` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number, turn: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the Mach number before the corner. | It is finite and at least 1. |
| `turn` | `number` | radian | the angle of the corner. | It is finite and at least 0. |

**Result:** A `number`. The Mach number after the corner (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- An input is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The sum of the Prandtl-Meyer angle and the turn reaches the limit angle (`CompressibleError`, code `no_value`).
- The solver does not finish (`CompressibleError`, code `no_convergence`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.expansionFanMach(1.4, 2, 0.3));
console.log(flow.f32.expansionFanMach(1.4, 2, 0.3));
```

```text
2.697554135813767
2.697553873062134
```

**Method:** Adds the turn to the Prandtl-Meyer angle, then inverts the formula.

### `machAngle`

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

**Call:** `flow.f64.machAngle(mach)` gives a `number`. `flow.f32.machAngle` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 1. |

**Result:** A `number`. The Mach angle (radian). It is pi / 2 at Mach 1.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is not finite (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.machAngle(2));
console.log(flow.f32.machAngle(2));
```

```text
0.5235987755982989
0.5235987901687622
```

**Method:** The arcsine of one over the Mach number.

### `fannoTemperatureRatio`

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

**Call:** `flow.f64.fannoTemperatureRatio(gamma, mach)` gives a `number`. `flow.f32.fannoTemperatureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** A `number`. The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.fannoTemperatureRatio(1.4, 2));
console.log(flow.f32.fannoTemperatureRatio(1.4, 2));
```

```text
0.6666666666666667
0.6666666865348816
```

**Method:** Closed formula of the Mach number and gamma.

### `fannoPressureRatio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

**Call:** `flow.f64.fannoPressureRatio(gamma, mach)` gives a `number`. `flow.f32.fannoPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

**Result:** A `number`. The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.fannoPressureRatio(1.4, 2));
console.log(flow.f32.fannoPressureRatio(1.4, 2));
```

```text
0.408248290463863
0.40824830532073975
```

**Method:** Closed formula of the Mach number and gamma.

### `fannoDensityRatio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

**Call:** `flow.f64.fannoDensityRatio(gamma, mach)` gives a `number`. `flow.f32.fannoDensityRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

**Result:** A `number`. The ratio rho/rho*, the density over the density at Mach 1 (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.fannoDensityRatio(1.4, 2));
console.log(flow.f32.fannoDensityRatio(1.4, 2));
```

```text
0.6123724356957945
0.6123723983764648
```

**Method:** Closed formula of the Mach number and gamma.

### `fannoVelocityRatio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

**Call:** `flow.f64.fannoVelocityRatio(gamma, mach)` gives a `number`. `flow.f32.fannoVelocityRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** A `number`. The ratio u/u*, the speed over the speed at Mach 1 (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.fannoVelocityRatio(1.4, 2));
console.log(flow.f32.fannoVelocityRatio(1.4, 2));
```

```text
1.632993161855452
1.632993221282959
```

**Method:** Closed formula of the Mach number and gamma.

### `fannoTotalPressureRatio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

**Call:** `flow.f64.fannoTotalPressureRatio(gamma, mach)` gives a `number`. `flow.f32.fannoTotalPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

**Result:** A `number`. The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.fannoTotalPressureRatio(1.4, 2));
console.log(flow.f32.fannoTotalPressureRatio(1.4, 2));
```

```text
1.6875
1.6874998807907104
```

**Method:** Closed formula of the Mach number and gamma.

### `fannoFrictionParameter`

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

**Call:** `flow.f64.fannoFrictionParameter(gamma, mach)` gives a `number`. `flow.f32.fannoFrictionParameter` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

**Result:** A `number`. The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.fannoFrictionParameter(1.4, 2));
console.log(flow.f32.fannoFrictionParameter(1.4, 2));
```

```text
0.3049965025814797
0.3049965500831604
```

**Method:** Closed formula of the Mach number and gamma.

### `fannoMachFromFrictionParameter`

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

**Call:** `flow.f64.fannoMachFromFrictionParameter(gamma, value, regime)` gives a `number`. `flow.f32.fannoMachFromFrictionParameter` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, value: number, regime: Regime) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `value` | `number` | no unit | the friction parameter. | It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma. |
| `regime` | `"subsonic"` or `"supersonic"` | none | which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. | required; there is no default |

**Result:** A `number`. The Mach number (no unit) on the branch that you chose.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or the input value is outside its allowed range (`CompressibleError`, code `invalid_input`). A supersonic value at or above the limit gives code `no_value`.
- The solver does not finish (`CompressibleError`, code `no_convergence`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.fannoMachFromFrictionParameter(1.4, 0.3, "supersonic"));
console.log(flow.f32.fannoMachFromFrictionParameter(1.4, 0.3, "supersonic"));
```

```text
1.9832969825868259
1.9832968711853027
```

**Method:** Finds the root of the friction parameter formula with a bracketing solver.

### `fannoMachFromTotalPressureRatio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Call:** `flow.f64.fannoMachFromTotalPressureRatio(gamma, ratio, regime)` gives a `number`. `flow.f32.fannoMachFromTotalPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number, regime: Regime) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | p0/p0*, the stagnation pressure over that at Mach 1. | It is finite and at least 1. |
| `regime` | `"subsonic"` or `"supersonic"` | none | which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. | required; there is no default |

**Result:** A `number`. The Mach number (no unit) on the branch that you chose.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio below 1 gives code `no_value`.
- The solver does not finish (`CompressibleError`, code `no_convergence`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.fannoMachFromTotalPressureRatio(1.4, 1.5, "supersonic"));
console.log(flow.f32.fannoMachFromTotalPressureRatio(1.4, 1.5, "supersonic"));
```

```text
1.8541235267373255
1.8541234731674194
```

**Method:** Finds the root of the total pressure formula with a bracketing solver.

### `fannoMachFromTemperatureRatio`

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

**Call:** `flow.f64.fannoMachFromTemperatureRatio(gamma, ratio)` gives a `number`. `flow.f32.fannoMachFromTemperatureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | T/T*, the temperature over that at Mach 1. | It is finite, above 0 and below (gamma + 1) / 2. |

**Result:** A `number`. The Mach number (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio of 0 or above (gamma + 1) / 2 gives code `no_value`.
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.fannoMachFromTemperatureRatio(1.4, 0.8));
console.log(flow.f32.fannoMachFromTemperatureRatio(1.4, 0.8));
```

```text
1.5811388300841895
1.5811388492584229
```

**Method:** Inverts the closed formula of the temperature ratio.

### `fannoMachFromPressureRatio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**Call:** `flow.f64.fannoMachFromPressureRatio(gamma, ratio)` gives a `number`. `flow.f32.fannoMachFromPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | p/p*, the pressure over that at Mach 1. | It is finite and above 0. |

**Result:** A `number`. The Mach number (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio of 0 gives code `no_value`.
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.fannoMachFromPressureRatio(1.4, 0.5));
console.log(flow.f32.fannoMachFromPressureRatio(1.4, 0.5));
```

```text
1.7320508075688772
1.7320507764816284
```

**Method:** Inverts the closed formula of the pressure ratio.

### `rayleighPressureRatio`

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

**Call:** `flow.f64.rayleighPressureRatio(gamma, mach)` gives a `number`. `flow.f32.rayleighPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** A `number`. The ratio p/p*, the pressure over the pressure at Mach 1 (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.rayleighPressureRatio(1.4, 2));
console.log(flow.f32.rayleighPressureRatio(1.4, 2));
```

```text
0.36363636363636365
0.3636363744735718
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleighTemperatureRatio`

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

**Call:** `flow.f64.rayleighTemperatureRatio(gamma, mach)` gives a `number`. `flow.f32.rayleighTemperatureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** A `number`. The ratio T/T*, the temperature over the temperature at Mach 1 (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.rayleighTemperatureRatio(1.4, 2));
console.log(flow.f32.rayleighTemperatureRatio(1.4, 2));
```

```text
0.5289256198347108
0.5289256572723389
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleighDensityRatio`

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

**Call:** `flow.f64.rayleighDensityRatio(gamma, mach)` gives a `number`. `flow.f32.rayleighDensityRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and greater than 0. |

**Result:** A `number`. The ratio rho/rho*, the density over the density at Mach 1 (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.rayleighDensityRatio(1.4, 2));
console.log(flow.f32.rayleighDensityRatio(1.4, 2));
```

```text
0.6875
0.6874999403953552
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleighVelocityRatio`

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

**Call:** `flow.f64.rayleighVelocityRatio(gamma, mach)` gives a `number`. `flow.f32.rayleighVelocityRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** A `number`. The ratio u/u*, the speed over the speed at Mach 1 (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.rayleighVelocityRatio(1.4, 2));
console.log(flow.f32.rayleighVelocityRatio(1.4, 2));
```

```text
1.4545454545454546
1.454545497894287
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleighTotalTemperatureRatio`

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

**Call:** `flow.f64.rayleighTotalTemperatureRatio(gamma, mach)` gives a `number`. `flow.f32.rayleighTotalTemperatureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** A `number`. The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.rayleighTotalTemperatureRatio(1.4, 2));
console.log(flow.f32.rayleighTotalTemperatureRatio(1.4, 2));
```

```text
0.7933884297520661
0.7933884859085083
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleighTotalPressureRatio`

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

**Call:** `flow.f64.rayleighTotalPressureRatio(gamma, mach)` gives a `number`. `flow.f32.rayleighTotalPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, mach: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `mach` | `number` | no unit | the flow speed divided by the speed of sound. | It is finite and at least 0. |

**Result:** A `number`. The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `mach` is outside its allowed range (`CompressibleError`, code `invalid_input`).
- The result is too large for the number type (`CompressibleError`, code `no_value`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.rayleighTotalPressureRatio(1.4, 2));
console.log(flow.f32.rayleighTotalPressureRatio(1.4, 2));
```

```text
1.5030959785260412
1.5030959844589233
```

**Method:** Closed formula of the Mach number and gamma.

### `rayleighMachFromTotalTemperatureRatio`

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Call:** `flow.f64.rayleighMachFromTotalTemperatureRatio(gamma, ratio, regime)` gives a `number`. `flow.f32.rayleighMachFromTotalTemperatureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number, regime: Regime) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | T0/T0*, the stagnation temperature over that at Mach 1. | It is finite and at least 0. The branch gives the upper limit. |
| `regime` | `"subsonic"` or `"supersonic"` | none | which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. | required; there is no default |

**Result:** A `number`. The Mach number (no unit) on the branch that you chose.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio outside the range of the branch gives code `no_value`.
- The solver does not finish (`CompressibleError`, code `no_convergence`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.rayleighMachFromTotalTemperatureRatio(1.4, 0.8, "supersonic"));
console.log(flow.f32.rayleighMachFromTotalTemperatureRatio(1.4, 0.8, "supersonic"));
```

```text
1.9673789625378926
1.9673789739608765
```

**Method:** Finds the root of the total temperature formula with a bracketing solver.

### `rayleighMachFromTotalPressureRatio`

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

**Call:** `flow.f64.rayleighMachFromTotalPressureRatio(gamma, ratio, regime)` gives a `number`. `flow.f32.rayleighMachFromTotalPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number, regime: Regime) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | p0/p0*, the stagnation pressure over that at Mach 1. | It is finite and at least 0. The branch gives the range. |
| `regime` | `"subsonic"` or `"supersonic"` | none | which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1. | required; there is no default |

**Result:** A `number`. The Mach number (no unit) on the branch that you chose.

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio outside the range of the branch gives code `no_value`.
- The solver does not finish (`CompressibleError`, code `no_convergence`).
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.rayleighMachFromTotalPressureRatio(1.4, 1.2, "supersonic"));
console.log(flow.f32.rayleighMachFromTotalPressureRatio(1.4, 1.2, "supersonic"));
```

```text
1.6397357560268973
1.6397358179092407
```

**Method:** Finds the root of the total pressure formula with a bracketing solver.

### `rayleighMachFromPressureRatio`

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

**Call:** `flow.f64.rayleighMachFromPressureRatio(gamma, ratio)` gives a `number`. `flow.f32.rayleighMachFromPressureRatio` takes the same arguments, rounds each to 32 bits and gives a 32-bit result. The TypeScript signature is `(gamma: number, ratio: number) => number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `number` | no unit | the ratio of specific heats of the gas. | It is finite and greater than 1. Air is about 1.4. |
| `ratio` | `number` | no unit | p/p*, the pressure over that at Mach 1. | It is finite, above 0 and below gamma + 1. |

**Result:** A `number`. The Mach number (no unit).

**Errors:** Each error is a thrown `CompressibleError`. Correct the input that its `input` field names.

- `gamma` or `ratio` is outside its allowed range (`CompressibleError`, code `invalid_input`). A ratio of 0 or at least gamma + 1 gives code `no_value`.
- A wrong number of arguments, an argument that is not a number, or a missing or wrong `regime` or `branch` gives status 100 (code `bad_call`). Pass each argument in the order above.

**Example:**

```js
console.log(flow.f64.rayleighMachFromPressureRatio(1.4, 0.5));
console.log(flow.f32.rayleighMachFromPressureRatio(1.4, 0.5));
```

```text
1.647508942095828
1.647508978843689
```

**Method:** Inverts the closed formula of the pressure ratio.

## Errors

A failed call throws `CompressibleError`. It is in the package, with `STATUS`.
It has these fields:

- `name`: the text `CompressibleError`.
- `status`: a number.
- `code`: a text.
- `input`: the name of the bad input, or an empty string.
- `reason`: a text that tells what is wrong.

| `status` | `code` | When it is thrown |
| --- | --- | --- |
| 1 | `invalid_input` | An input is outside its allowed range. Correct the input that `input` names. |
| 2 | `no_value` | No answer exists, or the answer is too large for the number type. |
| 3 | `no_convergence` | The solver did not finish. |
| 100 | `bad_call` | An unknown name, a wrong argument count, an argument that is not a number, or a missing or wrong `regime` or `branch`. |

`STATUS` also holds 0 OK, 4 NULL_POINTER, 5 PANIC and 6 UNKNOWN_ERROR.
A Rust panic is a `WebAssembly.RuntimeError`, not a `CompressibleError`.

## Measured inputs (optional)

A worked example in each language is in the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Use this section only when an input is a measurement with a known error. You do not need it for the plain calls above.
A call with a measured input has the same name. Give a number for an exact input, or a record
`{ value, stdDev }` for a measured input (`stdDev` is the standard deviation, in the unit of the value).
The call returns `value`, `stdDev` and `gradient` (the slope of the result for each input, in argument order).

```js
// The plain call and the measured call, side by side.
const plain = flow.f64.isentropicPressureRatio(1.4, 2);                       // 7.824449066867264
const r = flow.f64.isentropicPressureRatio(1.4, { value: 2, stdDev: 0.02 });
// r.value 7.824449066867264, r.stdDev 0.2434273043025371, r.gradient [1.683995402127093, 12.171365215126855]
```

- Plain calls do not change: the same value bits, the same errors and no extra argument. Records are looked at only when an argument is not a number.
- The inputs are independent, and a plain number is exact (its deviation is zero). Here `stdDev` is `|gradient[1]| * 0.02`.
- `r.value` is the bits of the plain result.
- `r.warnings` holds `{ kind: "near_limit", input }` when two deviations from the value leave the range of the input. The call also writes the same text with `console.warn`.
- An output that has no correct deviation (for example at a seam that jumps) is `unavailable`: because these functions have one output, the call throws a `CompressibleError` with the reason. `r.unavailable` is an empty object when the call succeeds.
- A negative, infinite or NaN `stdDev` throws a `CompressibleError` that names `stdDev` and the input.
- A RiceMath `Uncertain` object is rejected: it would lose the correlation between inputs. Pass records.
- Measured inputs are computed in `f64`. The `f32` object throws a `bad_call` for a record.

For correlated inputs, use the full `gradient` and your correlation matrix `C`. The variance is `g^T S C S g`, where `S` holds the `stdDev` values on its diagonal. Do not use `r.stdDev`, which assumes no correlation.

```js
const q = flow.f64.isentropicPressureRatio({ value: 1.4, stdDev: 0.01 }, { value: 2, stdDev: 0.02 });
const [sg, sm] = [0.01, 0.02];
const rho = 0.5; // correlation of the two inputs
const variance = (q.gradient[0] * sg) ** 2 + (q.gradient[1] * sm) ** 2 + 2 * rho * q.gradient[0] * sg * q.gradient[1] * sm;
console.log(Math.sqrt(variance)); // 0.25226918389572506
```

The file `wasm/js/measured-example.mjs` runs these examples.

## Number types

Plain functions use JavaScript `number` values. `f64` computes with 64-bit numbers;
`f32` computes with single precision. The ending `F32` explicitly rounds every
numeric input and output with `Math.fround`, including fields of input and output
records. Both precision groups offer these endings.

```js
console.log(flow.f64.isentropicTemperatureRatio(1.4, 0));
console.log(flow.f64.isentropicTemperatureRatioF32(1.4, 0));
console.log(flow.f64.isentropicTemperatureRatioRatio(7n, 0n));
console.log(flow.f64.isentropicTemperatureRatioRatio({ num: 7n, den: 5n }, 0n));
console.log(flow.compression.f64.compressionPowerRatio(3n, { num: 1n, den: 2n }));
```

```text
1
1
1
1
{ num: 3n, den: 2n }
```

`Ratio` accepts a `bigint` integer or a record `{ num, den }` with `bigint` parts
for each real argument; the two forms can be mixed. Each input part must fit a
signed 64-bit integer, and the denominator must be nonzero. Exact operations
return a reduced `{ num, den }` with a positive denominator. Other operations
convert each reduced part exactly to a JavaScript number, then divide and call
the plain `f64` function. They return its usual number or result record. An
integer that cannot convert exactly, such as `9007199254740993n`, throws a
`CompressibleError`. Exact operations preserve that integer. Values outside
single precision's finite range are subject to the existing domain errors.
Branch and regime arguments keep their existing types and are never ratios.
Ratios have no unit; angles are in radians.

The number-form table has no ratio or integer form for
`isentropic_mach_from_area_ratio`, `oblique_shock_wave_angle` and
`conical_shock_wave_angle_taylor_maccoll`: these branched solver forms are absent
from the table. Pipeline operations `pipeline_flow`, `pipeline_flow_all`,
`pipeline_inlet_pressure`, `pipeline_outlet_pressure`, `pipeline_length` and
`pipeline_diameter` have `F32` forms; their input structure has no ratio or integer
form in the table. `batch_kernel` takes a Rust kernel type and has no JavaScript
binding. No form is added where the table marks it `-`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/validation-report.json) lists each function that has independent reference values, with its rows in `f64` and `f32`.
It compares the results with mpmath at 70 digits, and also with numpy and scipy.
The value `worst` is the largest of `|y - o| / (eps * scale)` for a function, where `y` is the result, `o` is the reference value and `eps` is the machine epsilon of the number type.
The largest `worst` of all rows is 127.9 (`oblique_shock_wave_angle`, `f64`).
It is not a guarantee of relative error.
The module gives the same bits as the native Rust build.
All transcendental math goes through `libm`, so the result bits are the same on every platform.
There is no comparison with the printed NACA Report 1135 tables or with another gas-dynamics package.

The batch functions and `batch_kernel` are in the Rust library only.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, isentropic_temperature_ratio_u, isentropic_temperature_ratio_propagate, isentropic_pressure_ratio_u, isentropic_pressure_ratio_propagate, isentropic_density_ratio_u, isentropic_density_ratio_propagate, isentropic_area_ratio_u, isentropic_area_ratio_propagate, fanno_temperature_ratio_u, fanno_temperature_ratio_propagate, fanno_pressure_ratio_u, fanno_pressure_ratio_propagate, fanno_density_ratio_u, fanno_density_ratio_propagate, fanno_velocity_ratio_u, fanno_velocity_ratio_propagate, fanno_total_pressure_ratio_u, fanno_total_pressure_ratio_propagate, fanno_friction_parameter_u, fanno_friction_parameter_propagate, fanno_mach_from_friction_parameter_u, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_total_pressure_ratio_u, fanno_mach_from_total_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_u, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_pressure_ratio_u, fanno_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_u, isentropic_mach_from_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_area_ratio_u, isentropic_mach_from_density_ratio_propagate, isentropic_mach_from_density_ratio_u, normal_shock_density_ratio_propagate, normal_shock_density_ratio_u, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_density_ratio_u, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_downstream_mach_u, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_pressure_ratio_u, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_temperature_ratio_u, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_u, normal_shock_mach_propagate, normal_shock_mach_u, normal_shock_pitot_ratio_propagate, normal_shock_pitot_ratio_u, normal_shock_pressure_ratio_propagate, normal_shock_pressure_ratio_u, normal_shock_temperature_ratio_propagate, normal_shock_temperature_ratio_u, normal_shock_total_pressure_ratio_propagate, normal_shock_total_pressure_ratio_u, oblique_shock_deflection_propagate, oblique_shock_deflection_u, oblique_shock_downstream_mach_propagate, oblique_shock_downstream_mach_u, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_u, rayleigh_pressure_ratio_u, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_u, rayleigh_temperature_ratio_propagate, rayleigh_density_ratio_u, rayleigh_density_ratio_propagate, rayleigh_velocity_ratio_u, rayleigh_velocity_ratio_propagate, prandtl_meyer_angle_u, prandtl_meyer_angle_propagate, prandtl_meyer_max_angle_u, prandtl_meyer_max_angle_propagate, prandtl_meyer_mach_u, prandtl_meyer_mach_propagate, expansion_fan_mach_u, expansion_fan_mach_propagate, mach_angle_u, mach_angle_propagate, oblique_shock_max_deflection_wave_angle_u, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_wave_angle_u, oblique_shock_sonic_wave_angle_propagate, oblique_shock_sonic_deflection_u, oblique_shock_sonic_deflection_propagate, oblique_shock_wave_angle_u, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, isentropic_mach_from_pressure_ratio_u, isentropic_mach_from_pressure_ratio_propagate, rayleigh_total_temperature_ratio_u, rayleigh_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_u, rayleigh_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_u, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_u, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_pressure_ratio_u, rayleigh_mach_from_pressure_ratio_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, vibrational_gamma_u, vibrational_gamma_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate

## Pipe flow with friction

The object `pipeFlow` (`m.pipeFlow.f64` and `m.pipeFlow.f32`) has the six functions for the flow of an ideal gas through a long pipe of constant inner diameter. They are not in `m.f64`, because they take up to seven numbers and two of them return an object. Units are SI: pressure in Pa, temperature in K, gas constant `R` in J/(kg K), length and diameter in m, mass flux `G` in kg/(m^2 s), mass flow in kg/s. `friction_factor` is the Darcy factor (4 times the Fanning factor). `loss` is the loss number `f L / D`; add the loss coefficient `K` of fittings to it. A bad input throws `CompressibleError` with the name of the input. `NO_VALUE` means that the inputs are valid but have no answer.

- `isothermalChokePressureRatio(loss)` returns `p1/p2*` at the choke (no unit, at least 1).
- `isothermalMassFlux(p1, p2, temperature, gasConstant, friction, length, diameter)` returns `{ massFlux, outletPressure, choked }`. `p2` must not exceed `p1`.
- `isothermalOutletPressure(p1, massFlux, temperature, gasConstant, friction, length, diameter)` returns the outlet pressure in Pa.
- `isothermalInletPressure(p2, massFlux, temperature, gasConstant, friction, length, diameter)` returns the inlet pressure in Pa.
- `adiabaticMassFlux(gamma, p1, t1, p2, gasConstant, loss)` returns `{ massFlux, mach1, mach2, temperature2, outletPressure, choked }`. The flow is subsonic.
- `volumetricFlowAtReference(massFlow, gasConstant, referencePressure, referenceTemperature)` returns the volume flow in m^3/s.

Example (`wasm/tests/pipe.mjs` replays the reference rows of `tests/pipe_flow/refs.rs` through these calls):

```js
const flow = m.pipeFlow.f64.isothermalMassFlux(5.0e5, 4.5e5, 300, 287.05, 0.02, 100, 0.05);
console.log(flow.massFlux.toPrecision(6), flow.outletPressure, flow.choked); // 117.121 450000 false
```

## Nozzle flow, pipeline formulas and compressor work

The objects `m.nozzle`, `m.compression` and `m.pipeline` (each with `.f64` and `.f32`) have the plain functions for a perfect-gas nozzle, for compressor work and for eight empirical gas-pipeline formulas. Units are SI: pressure in Pa, temperature in K, area in m^2, gas constant `R` in J/(kg K), flow in kg/s (the pipeline flow is in m^3/s at the standard state). A bad input throws `CompressibleError` with the name of the input. `NO_VALUE` means that the inputs are valid but have no answer, for example a shock position when the regime has no shock.

- `m.nozzle`: `massFlowParameter(mach, k)`, `chokedFlowParameter(k)`, `massFlow(area, mach, p0, t0, k, r)`, `chokedMassFlow(throatArea, p0, t0, k, r)`, `throatAreaForMassFlow(mdot, p0, t0, k, r)`, `criticalPressureRatio(k)`, `dischargeMassFlow(area, p0, t0, backPressure, k, r, dischargeCoefficient)` returns `{ massFlow, choked }`, `pressureRatios(areaRatio, k)` returns `{ r1, r2, r3 }`, `regime(areaRatio, backPressureRatio, k)` returns one of `"subsonic"`, `"shockInside"`, `"overexpanded"`, `"design"`, `"underexpanded"`, `shockLocation(areaRatio, backPressureRatio, k)` returns `{ shockMach, shockAreaRatio, exitMach, totalPressureRatio }`, `thrustCoefficient(areaRatio, ambientPressureRatio, k)`, `thrust(throatArea, p0, coefficient)`, `characteristicVelocity(t0, k, r)` and `specificImpulse(thrustCoefficient, characteristicVelocity)`.
- `m.compression`: `isothermalWorkCompression(p1, p2, t, z)`, `isentropicWorkCompression(t1, k, p1, p2, z, eta)`, `isentropicTRiseCompression(t1, p1, p2, k, eta)`, `polytropicExponent(k, etaP)`, `polytropicEfficiencyFromExponent(k, n)`, `isentropicEfficiencyFromPolytropic(pressureRatio, k, etaP)`, `polytropicEfficiencyFromIsentropic(pressureRatio, k, etaS)`, `compressionPower(workPerMol, molarFlow)` and `compressionPowerMass(workPerMol, molarMass, massFlow)`.
- `m.pipeline`: `flow(formula, input)`, `flowAll(input)` (an object with the eight flows), `inletPressure(formula, input, q)`, `outletPressure(formula, input, q)`, `length(formula, input, q)` and `diameter(formula, input, q)`. The formula is a name from `m.pipeline.f64.formulas`: `"weymouth"`, `"panhandleA"`, `"panhandleB"`, `"spitzglassHigh"`, `"oliphant"`, `"fritzsche"`, `"muller"`, `"igt"`. The input is an object `{ sg, tAvg, length, diameter, p1, p2 }` with the optional `zAvg` (1), `efficiency` (1), `viscosity` (1e-5 Pa s), `tStd` (288.7 K) and `pStd` (101325 Pa).

The forms with uncertainty (`_u`) of these functions are in the Rust library only.

Example (`wasm/tests/nozzle_pipeline.mjs` replays the reference files of `tests/` through these calls):

```js
console.log(m.nozzle.f64.chokedMassFlow(0.001, 1e6, 300, 1.4, 287.05)); // 2.333355315510635
console.log(m.nozzle.f64.regime(2, 0.7, 1.4)); // shockInside
console.log(m.pipeline.f64.flow("weymouth", { sg: 0.693, tAvg: 277.15, length: 160000, diameter: 0.340, p1: 9.0e6, p2: 2.0e6 })); // 34.86661992053716
console.log(m.compression.f64.polytropicExponent(1.4, 0.78)); // 1.5780346820809246
```

### `nozzleMassFlowParameter`

**In plain words:** Gives the dimensionless mass flow of the gas at a Mach number. Multiply it by the area and the stagnation pressure and divide by the square root of R times T0 to get kg/s.

**Call:** `m.nozzle.f64.massFlowParameter(...)`; `m.nozzle.f32.massFlowParameter` takes the same arguments and gives a 32-bit result.

**Inputs:**
- `mach` (no unit): finite and at least 0.
- `k` (no unit): ratio of specific heats, finite and greater than 1.

**Result:** The dimensionless mass flow (no unit).

**Errors:** Each error is a thrown `CompressibleError`.
- `k` or `mach` is outside its range (`CompressibleError`, code `invalidInput`).
- The result is not finite (`CompressibleError`, code `noValue`).

**Example:**

```js
console.log(m.nozzle.f64.massFlowParameter(1.0, 1.4)); // 0.6847314563772704
```

### `nozzleChokedFlowParameter`

**In plain words:** Gives the dimensionless mass flow of a throat at Mach 1.

**Call:** `m.nozzle.f64.chokedFlowParameter(...)`; `m.nozzle.f32.chokedFlowParameter` takes the same arguments and gives a 32-bit result.

**Inputs:**
- `k` (no unit): finite and greater than 1.

**Result:** The dimensionless choked mass flow (no unit).

**Errors:** Each error is a thrown `CompressibleError`.
- `k` is outside its range (`CompressibleError`, code `invalidInput`).

**Example:**

```js
console.log(m.nozzle.f64.chokedFlowParameter(1.4)); // 0.6847314563772704
```

### `nozzleMassFlow`

**In plain words:** Gives the mass flow through an area at a Mach number.

**Call:** `m.nozzle.f64.massFlow(...)`; `m.nozzle.f32.massFlow` takes the same arguments and gives a 32-bit result.

**Inputs:**
- `area` (m^2), `p0` (Pa), `t0` (K): greater than 0.
- `mach` (no unit): at least 0.
- `k` (no unit): greater than 1; `r` (J/(kg K)): greater than 0.

**Result:** The mass flow in kg/s.

**Errors:** Each error is a thrown `CompressibleError`.
- An input is outside its range (`CompressibleError`, code `invalidInput`, named by the argument).
- The result is not finite (`CompressibleError`, code `noValue`).

**Example:**

```js
console.log(m.nozzle.f64.massFlow(0.001, 1.0, 1e6, 300.0, 1.4, 287.05)); // 2.333355315510635 kg/s
```

### `nozzleChokedMassFlow`

**In plain words:** Gives the mass flow of a choked throat: the largest flow that the stagnation state and the throat area allow.

**Call:** `m.nozzle.f64.chokedMassFlow(...)`; `m.nozzle.f32.chokedMassFlow` takes the same arguments and gives a 32-bit result.

**Inputs:**
- `throatArea` (m^2), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0.
- `k` (no unit): greater than 1.

**Result:** The mass flow in kg/s.

**Errors:** Each error is a thrown `CompressibleError`.
- An input is outside its range (`CompressibleError`, code `invalidInput`).
- The result is not finite (`CompressibleError`, code `noValue`).

**Example:**

```js
console.log(m.nozzle.f64.chokedMassFlow(0.001, 1e6, 300.0, 1.4, 287.05)); // 2.333355315510635 kg/s
```

### `nozzleThroatAreaForMassFlow`

**In plain words:** Gives the throat area that passes a wanted choked mass flow.

**Call:** `m.nozzle.f64.throatAreaForMassFlow(...)`; `m.nozzle.f32.throatAreaForMassFlow` takes the same arguments and gives a 32-bit result.

**Inputs:**
- `mdot` (kg/s), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0.
- `k` (no unit): greater than 1.

**Result:** The throat area in m^2.

**Errors:** Each error is a thrown `CompressibleError`.
- An input is outside its range (`CompressibleError`, code `invalidInput`).
- The result is not finite (`CompressibleError`, code `noValue`).

**Example:**

```js
console.log(m.nozzle.f64.throatAreaForMassFlow(2.333355315510635, 1e6, 300.0, 1.4, 287.05)); // 0.001 m^2
```

### `nozzleCriticalPressureRatio`

**In plain words:** Gives the pressure ratio p/p0 at which a nozzle chokes.

**Call:** `m.nozzle.f64.criticalPressureRatio(...)`; `m.nozzle.f32.criticalPressureRatio` takes the same arguments and gives a 32-bit result.

**Inputs:**
- `k` (no unit): greater than 1.

**Result:** The critical ratio p*/p0 (no unit).

**Errors:** Each error is a thrown `CompressibleError`.
- `k` is outside its range (`CompressibleError`, code `invalidInput`).

**Example:**

```js
console.log(m.nozzle.f64.criticalPressureRatio(1.4)); // 0.5282817877171742
```

### `nozzleDischargeMassFlow`

**In plain words:** Gives the mass flow of a convergent nozzle or an orifice from the back pressure, and tells whether it is choked.

**Call:** `m.nozzle.f64.dischargeMassFlow(...)`; `m.nozzle.f32.dischargeMassFlow` takes the same arguments and gives a 32-bit result.

**Inputs:**
- `area` (m^2), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0.
- `backPressure` (Pa): greater than 0 and at most `p0`.
- `k` (no unit): greater than 1; `dischargeCoefficient`: greater than 0 (1 for the ideal nozzle).

**Result:** The pair (mass flow in kg/s, choked).

**Errors:** Each error is a thrown `CompressibleError`.
- An input is outside its range (`CompressibleError`, code `invalidInput`).
- The result is not finite (`CompressibleError`, code `noValue`).

**Example:**

```js
console.log(m.nozzle.f64.dischargeMassFlow(0.001, 1e6, 300.0, 0.8e6, 1.4, 287.05, 1.0)); // { massFlow: 1.910561223890074, choked: false }
```

### `nozzleThrustCoefficient`

**In plain words:** Gives the thrust coefficient F/(p0 A*) of a nozzle with the supersonic design solution.

**Call:** `m.nozzle.f64.thrustCoefficient(...)`; `m.nozzle.f32.thrustCoefficient` takes the same arguments and gives a 32-bit result.

**Inputs:**
- `areaRatio` (no unit): at least 1.
- `ambientPressureRatio` (no unit): pa/p0, at least 0 (0 is vacuum).
- `k` (no unit): greater than 1.

**Result:** The thrust coefficient (no unit).

**Errors:** Each error is a thrown `CompressibleError`.
- An input is outside its range (`CompressibleError`, code `invalidInput`).

**Example:**

```js
console.log(m.nozzle.f64.thrustCoefficient(2.0, 0.0, 1.4)); // 1.4576000969485472
```

### `nozzleThrust`

**In plain words:** Gives the thrust from the thrust coefficient.

**Call:** `m.nozzle.f64.thrust(...)`; `m.nozzle.f32.thrust` takes the same arguments and gives a 32-bit result.

**Inputs:**
- `throatArea` (m^2) and `p0` (Pa): greater than 0.
- `coefficient` (no unit): finite.

**Result:** The thrust in N.

**Errors:** Each error is a thrown `CompressibleError`.
- An input is outside its range (`CompressibleError`, code `invalidInput`).
- The result is not finite (`CompressibleError`, code `noValue`).

**Example:**

```js
console.log(m.nozzle.f64.thrust(0.001, 1e6, 1.5)); // 1500.0 N
```

### `nozzleCharacteristicVelocity`

**In plain words:** Gives the characteristic velocity c* of the gas in the chamber.

**Call:** `m.nozzle.f64.characteristicVelocity(...)`; `m.nozzle.f32.characteristicVelocity` takes the same arguments and gives a 32-bit result.

**Inputs:**
- `t0` (K), `r` (J/(kg K)): greater than 0.
- `k` (no unit): greater than 1.

**Result:** The characteristic velocity in m/s.

**Errors:** Each error is a thrown `CompressibleError`.
- An input is outside its range (`CompressibleError`, code `invalidInput`).

**Example:**

```js
console.log(m.nozzle.f64.characteristicVelocity(3000.0, 1.2, 400.0)); // 1689.1171380665114 m/s
```

### `nozzleSpecificImpulse`

**In plain words:** Gives the specific impulse in seconds from the thrust coefficient and the characteristic velocity.

**Call:** `m.nozzle.f64.specificImpulse(...)`; `m.nozzle.f32.specificImpulse` takes the same arguments and gives a 32-bit result.

**Inputs:**
- `thrustCoefficient` (no unit): finite.
- `characteristicVelocity` (m/s): greater than 0.

**Result:** The specific impulse in seconds.

**Errors:** Each error is a thrown `CompressibleError`.
- An input is outside its range (`CompressibleError`, code `invalidInput`).

**Example:**

```js
console.log(m.nozzle.f64.specificImpulse(1.5, 1500.0)); // 229.4 s
```

### `pipelineFlowAll`

**In plain words:** Gives the flow of all eight formulas at once, in the order of the enum, so you see how far they differ.

**Call:** `m.pipeline.f64.flowAll(input)`; `m.pipeline.f32.flowAll` takes the same input and gives 32-bit results.

**Inputs:**
- `input`: an object `{ sg, tAvg, length, diameter, p1, p2 }` with the optional `zAvg` (1), `efficiency` (1), `viscosity` (1e-5 Pa s), `tStd` (288.7 K) and `pStd` (101325 Pa). Each value is finite and above 0, and `p2` is below `p1`.

**Result:** An object with the eight flows in m^3/s: `weymouth`, `panhandleA`, `panhandleB`, `spitzglassHigh`, `oliphant`, `fritzsche`, `muller` and `igt`.

**Errors:** Each error is a thrown `CompressibleError`.
- An input is not finite or not above 0, or `p2` is not below `p1` (`CompressibleError`, code `invalid_input`, with the name of the input).
- The result is not finite (`CompressibleError`, code `no_value`).

**Example:**

```js
console.log(m.pipeline.f64.flowAll({ sg: 0.693, tAvg: 277.15, length: 160000, diameter: 0.340, p1: 9.0e6, p2: 2.0e6 }).weymouth); // 34.86661992053716
```

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-12):** First release on npm, as `@ricemath/fluid-compressible`. It is a WebAssembly module with a JavaScript wrapper. It gives the same results, bit for bit, as the Rust library.

## Help

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-fluid-compressible/issues).

## Technical notes

- Every number comes from the packaged `.wasm` file. The JavaScript file is a thin wrapper around it.
- The wrapper maps `regime` and `branch` to the integer 0 or 1 that the module takes.
- The tests compare the module with the native build bit for bit.
- The full description of the module ABI, the wrapper and the tests is in [docs/wasm.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

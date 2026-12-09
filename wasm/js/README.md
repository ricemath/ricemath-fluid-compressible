# @ricemath/fluid-compressible

This package calculates compressible flow relations: isentropic flow, normal and oblique shocks, Prandtl-Meyer flow, Fanno flow and Rayleigh flow.
Every number comes from the packaged .wasm file.
The JavaScript file is a thin wrapper around that file.

## Install

```sh
npm install @ricemath/fluid-compressible
```

Use Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import { load } from "@ricemath/fluid-compressible";

const flow = await load();
console.log(flow.f64.isentropicAreaRatio(1.4, 1));
// 1
console.log(flow.f64.normalShockMach(1.4, 2));
// 0.5773502691896257
console.log(flow.f64.normalShockTotalPressureRatio(1.4, 2));
// 0.7208738614847452
```

## Example (browser)

With no argument, `load()` reads the file compressible.wasm that is next to compressible.js.
In a browser it uses `fetch` for this.
A bundler can move the .wasm file.
Then fetch or read the bytes yourself.
Pass the bytes, or a compiled `WebAssembly.Module`, to `load()`.

```js
import { load } from "@ricemath/fluid-compressible";

const bytes = await (await fetch("/assets/compressible.wasm")).arrayBuffer();
const flow = await load(bytes);
```

## Functions

`load()` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
The objects `f64` and `f32` have the same functions.
The first argument of most functions is `gamma`, the ratio of specific heats.

| Function or group | What it does |
| --- | --- |
| `call(name, args, branch)` | Calls a function by its snake_case name |
| `isentropic*Ratio` | Isentropic ratios of pressure, density, temperature and area from the Mach number |
| `isentropicMachFrom*` | Mach number from an isentropic ratio; the area ratio needs a regime |
| `normalShock*` | Ratios and Mach numbers across a normal shock, and the Pitot ratio |
| `normalShockMachFrom*` | Upstream Mach number from a normal shock result |
| `obliqueShock*` | Wave angle, deflection, downstream Mach number and limits of an oblique shock |
| `prandtlMeyerAngle`, `prandtlMeyerMach`, `prandtlMeyerMaxAngle` | Prandtl-Meyer expansion |
| `expansionFanMach` | Mach number after an expansion fan |
| `machAngle` | Mach angle |
| `fanno*` | Fanno flow ratios and friction parameter |
| `fannoMachFrom*` | Mach number from a Fanno ratio |
| `rayleigh*` | Rayleigh flow ratios |
| `rayleighMachFrom*` | Mach number from a Rayleigh ratio |

A function with two answers needs a `regime` (`"subsonic"` or `"supersonic"`) or a shock `branch` (`"weak"` or `"strong"`).
There is no default.
The exports `STATUS` and `CompressibleError` are also in the package.

## Errors

A failed call throws `CompressibleError`.
It has `name`, `status` (a number), `code` (text), `input` (the name of the bad input, or an empty string) and `reason`.
The status codes are in `STATUS`:
0 OK, 1 INVALID_INPUT, 2 NO_VALUE, 3 NO_CONVERGENCE, 4 NULL_POINTER, 5 PANIC, 6 UNKNOWN_ERROR, 100 BAD_CALL.
An unknown name, a wrong argument count, an argument that is not a number, or a missing or wrong branch gives status 100.
A Rust panic is a `WebAssembly.RuntimeError`.

## Numbers and accuracy

All values are JavaScript numbers.
The `f64` object computes in 64-bit floating point.
The `f32` object rounds each argument to 32-bit floating point and gives 32-bit results.
Ratios have no unit.
Angles are in radians.
All transcendental math goes through `libm`, so the result bits are the same on every platform.
The tests compare the module with the native build bit for bit.

## Documentation

The full description is in [docs/wasm.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.

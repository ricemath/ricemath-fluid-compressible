# WebAssembly module and JavaScript wrapper

The module is a thin layer over the Rust crate. It has no import. The npm package is `@ricemath/fluid-compressible`.

## Status

| Part | Content | Status |
| --- | --- | --- |
| 1 | Crate `wasm/` with call exports for all 50 functions | done |
| 2 | JavaScript wrapper `wasm/js/` with types | done |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 4 | Document, Node example, README | done |

## Install from npm

```sh
npm install @ricemath/fluid-compressible
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/fluid-compressible.
The repository is https://github.com/ricemath/ricemath-fluid-compressible.

## Build from source

Add the target once. This is an owner step: the gate does not install it.

```sh
rustup target add wasm32-unknown-unknown
```

Then build the module from the repository root:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-fluid-compressible-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_fluid_compressible_wasm.wasm`.
The build uses no wasm-bindgen, no wasm-pack and no npm.

## Module ABI

| Export | Meaning |
| --- | --- |
| `rm_comp_wasm_call(function, branch, count, a0, a1, a2) -> i32` | Calls function number `function` in f64 on the first `count` arguments; returns the status |
| `rm_comp_wasm_call_f32(...)` | The same, computed in f32 |
| `rm_comp_wasm_result() -> f64` | Value of the last call (NaN after a failure) |
| `rm_comp_wasm_error_ptr() -> u32` | Address of the error record of the last call |
| `rm_comp_wasm_function_count() -> u32` | 50 |
| `rm_comp_wasm_function_name(function) -> u32` | Address of the NUL-terminated name; 0 above 49 |
| `rm_comp_wasm_function_arity(function) -> u32` | Argument count; 0 above 49 |
| `rm_comp_wasm_function_branch(function) -> u32` | Branch kind; 0 above 49 |
| `rm_comp_wasm_status_name(status) -> u32` | Address of the status name |
| `rm_comp_wasm_version() -> u32` | Address of the version text |

Call order: call `rm_comp_wasm_call` (or `_f32`), read the status, then read `rm_comp_wasm_result()` and, on
a failure, the record at `rm_comp_wasm_error_ptr()`. One instance is for one thread. A Rust panic is a trap
(`WebAssembly.RuntimeError`).

Error record: size 128; `status` (i32) at 0, `name` (28 bytes, NUL-terminated) at 4, `reason` (96 bytes,
NUL-terminated) at 32.

Status codes: 0 ok, 1 invalid_input, 2 no_value, 3 no_convergence, 4 null_pointer, 5 panic, 6 unknown_error,
100 bad_call (unknown number, wrong argument count, branch code not 0 or 1 for a function with a branch).

The arguments are `gamma` (not for `mach_angle`), then the other numbers. Branch kind: none, regime
(0 subsonic, 1 supersonic) or shock branch (0 weak, 1 strong).

| Number | Function | Arguments | Branch |
| --- | --- | --- | --- |
| 0 | `expansion_fan_mach` | gamma, a1, a2 | none |
| 1 | `fanno_density_ratio` | gamma, a1 | none |
| 2 | `fanno_friction_parameter` | gamma, a1 | none |
| 3 | `fanno_mach_from_friction_parameter` | gamma, a1 | regime |
| 4 | `fanno_mach_from_pressure_ratio` | gamma, a1 | none |
| 5 | `fanno_mach_from_temperature_ratio` | gamma, a1 | none |
| 6 | `fanno_mach_from_total_pressure_ratio` | gamma, a1 | regime |
| 7 | `fanno_pressure_ratio` | gamma, a1 | none |
| 8 | `fanno_temperature_ratio` | gamma, a1 | none |
| 9 | `fanno_total_pressure_ratio` | gamma, a1 | none |
| 10 | `fanno_velocity_ratio` | gamma, a1 | none |
| 11 | `isentropic_area_ratio` | gamma, a1 | none |
| 12 | `isentropic_density_ratio` | gamma, a1 | none |
| 13 | `isentropic_mach_from_area_ratio` | gamma, a1 | regime |
| 14 | `isentropic_mach_from_density_ratio` | gamma, a1 | none |
| 15 | `isentropic_mach_from_pressure_ratio` | gamma, a1 | none |
| 16 | `isentropic_mach_from_temperature_ratio` | gamma, a1 | none |
| 17 | `isentropic_pressure_ratio` | gamma, a1 | none |
| 18 | `isentropic_temperature_ratio` | gamma, a1 | none |
| 19 | `mach_angle` | a1 | none |
| 20 | `normal_shock_density_ratio` | gamma, a1 | none |
| 21 | `normal_shock_mach` | gamma, a1 | none |
| 22 | `normal_shock_mach_from_density_ratio` | gamma, a1 | none |
| 23 | `normal_shock_mach_from_downstream_mach` | gamma, a1 | none |
| 24 | `normal_shock_mach_from_pressure_ratio` | gamma, a1 | none |
| 25 | `normal_shock_mach_from_temperature_ratio` | gamma, a1 | none |
| 26 | `normal_shock_mach_from_total_pressure_ratio` | gamma, a1 | none |
| 27 | `normal_shock_pitot_ratio` | gamma, a1 | none |
| 28 | `normal_shock_pressure_ratio` | gamma, a1 | none |
| 29 | `normal_shock_temperature_ratio` | gamma, a1 | none |
| 30 | `normal_shock_total_pressure_ratio` | gamma, a1 | none |
| 31 | `oblique_shock_deflection` | gamma, a1, a2 | none |
| 32 | `oblique_shock_downstream_mach` | gamma, a1, a2 | none |
| 33 | `oblique_shock_max_deflection` | gamma, a1 | none |
| 34 | `oblique_shock_max_deflection_wave_angle` | gamma, a1 | none |
| 35 | `oblique_shock_sonic_deflection` | gamma, a1 | none |
| 36 | `oblique_shock_sonic_wave_angle` | gamma, a1 | none |
| 37 | `oblique_shock_wave_angle` | gamma, a1, a2 | shock branch |
| 38 | `prandtl_meyer_angle` | gamma, a1 | none |
| 39 | `prandtl_meyer_mach` | gamma, a1 | none |
| 40 | `prandtl_meyer_max_angle` | gamma | none |
| 41 | `rayleigh_density_ratio` | gamma, a1 | none |
| 42 | `rayleigh_mach_from_pressure_ratio` | gamma, a1 | none |
| 43 | `rayleigh_mach_from_total_pressure_ratio` | gamma, a1 | regime |
| 44 | `rayleigh_mach_from_total_temperature_ratio` | gamma, a1 | regime |
| 45 | `rayleigh_pressure_ratio` | gamma, a1 | none |
| 46 | `rayleigh_temperature_ratio` | gamma, a1 | none |
| 47 | `rayleigh_total_pressure_ratio` | gamma, a1 | none |
| 48 | `rayleigh_total_temperature_ratio` | gamma, a1 | none |
| 49 | `rayleigh_velocity_ratio` | gamma, a1 | none |

## JavaScript wrapper

`wasm/js/compressible.js` is an ES module for Node 22 and browsers. Its exports are `STATUS` (frozen
status codes from the ABI), `CompressibleError` and `load`. Declarations are in `compressible.d.ts`.
The package has no dependencies. `wasm/build-npm.sh` builds the module and copies it to
`wasm/js/compressible.wasm` (git-ignored) with the licence files; `load()` with no argument loads that
file, and `load(bytes)` takes module bytes or a compiled module.

`await load(source)` accepts an `ArrayBuffer`, a typed array (including a Node Buffer) or a compiled
`WebAssembly.Module`. It instantiates with no imports and returns exactly `version` (text), `exports`
(the instance exports), `functionNames` (the frozen array of 50 ABI names), `f64` and `f32`.

Both function objects have `call(name, args, branch)` and the following 50 named members in ABI order.
`name` is a snake_case name from `functionNames`; `args` is an array of numbers in the order shown below,
without the final regime or branch. Named members return a number and use camelCase parameter names.

| Member | Parameters |
| --- | --- |
| `call` | name, args, branch (only for a function with a branch) |
| `expansionFanMach` | gamma, mach, turn |
| `fannoDensityRatio` | gamma, mach |
| `fannoFrictionParameter` | gamma, mach |
| `fannoMachFromFrictionParameter` | gamma, value, regime |
| `fannoMachFromPressureRatio` | gamma, ratio |
| `fannoMachFromTemperatureRatio` | gamma, ratio |
| `fannoMachFromTotalPressureRatio` | gamma, ratio, regime |
| `fannoPressureRatio` | gamma, mach |
| `fannoTemperatureRatio` | gamma, mach |
| `fannoTotalPressureRatio` | gamma, mach |
| `fannoVelocityRatio` | gamma, mach |
| `isentropicAreaRatio` | gamma, mach |
| `isentropicDensityRatio` | gamma, mach |
| `isentropicMachFromAreaRatio` | gamma, ratio, regime |
| `isentropicMachFromDensityRatio` | gamma, ratio |
| `isentropicMachFromPressureRatio` | gamma, ratio |
| `isentropicMachFromTemperatureRatio` | gamma, ratio |
| `isentropicPressureRatio` | gamma, mach |
| `isentropicTemperatureRatio` | gamma, mach |
| `machAngle` | mach |
| `normalShockDensityRatio` | gamma, mach |
| `normalShockMach` | gamma, mach |
| `normalShockMachFromDensityRatio` | gamma, ratio |
| `normalShockMachFromDownstreamMach` | gamma, mach2 |
| `normalShockMachFromPressureRatio` | gamma, ratio |
| `normalShockMachFromTemperatureRatio` | gamma, ratio |
| `normalShockMachFromTotalPressureRatio` | gamma, ratio |
| `normalShockPitotRatio` | gamma, mach |
| `normalShockPressureRatio` | gamma, mach |
| `normalShockTemperatureRatio` | gamma, mach |
| `normalShockTotalPressureRatio` | gamma, mach |
| `obliqueShockDeflection` | gamma, mach, beta |
| `obliqueShockDownstreamMach` | gamma, mach, beta |
| `obliqueShockMaxDeflection` | gamma, mach |
| `obliqueShockMaxDeflectionWaveAngle` | gamma, mach |
| `obliqueShockSonicDeflection` | gamma, mach |
| `obliqueShockSonicWaveAngle` | gamma, mach |
| `obliqueShockWaveAngle` | gamma, mach, theta, branch |
| `prandtlMeyerAngle` | gamma, mach |
| `prandtlMeyerMach` | gamma, nu |
| `prandtlMeyerMaxAngle` | gamma |
| `rayleighDensityRatio` | gamma, mach |
| `rayleighMachFromPressureRatio` | gamma, ratio |
| `rayleighMachFromTotalPressureRatio` | gamma, ratio, regime |
| `rayleighMachFromTotalTemperatureRatio` | gamma, ratio, regime |
| `rayleighPressureRatio` | gamma, mach |
| `rayleighTemperatureRatio` | gamma, mach |
| `rayleighTotalPressureRatio` | gamma, mach |
| `rayleighTotalTemperatureRatio` | gamma, mach |
| `rayleighVelocityRatio` | gamma, mach |

The caller must choose `regime`: `"subsonic"` or `0`, `"supersonic"` or `1`. The shock `branch` is
`"weak"` or `0`, `"strong"` or `1`. The generic `call` accepts either text alias for each numeric code.
There is no default. For functions without a branch, omit it.
All angles are in radians. The `f32` object uses the module's f32 computation: the module rounds each
argument to f32 and each result is an f32 value represented as a JavaScript number.

Failures throw `CompressibleError`, with `name` equal to `"CompressibleError"`, numeric `status`,
status text `code`, invalid input name `input` (or `""`) and explanation `reason`. The message is
`code (status N)`, followed by nonempty input and reason text. An unknown name, wrong argument count,
non-number argument or invalid or missing branch throws status `STATUS.BAD_CALL` (100) before a
numeric call. Core errors retain their ABI record fields; for example invalid gamma has status 1
and input `"gamma"`. Rust panic traps remain `WebAssembly.RuntimeError`.

```js
import { load } from './wasm/js/compressible.js';
// Supply bytes from the application's local asset loader; load itself does no I/O.
const flow = await load(wasmBytes);
console.log(flow.f64.isentropicAreaRatio(1.4, 1)); // 1
console.log(flow.f64.isentropicMachFromAreaRatio(1.4, 2, 'supersonic'));
```

## Use from Node

Read the module file with `readFileSync` and give the bytes to `load`. The paths below are relative
to a script in the repository root, run from the repository root after the build.

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/compressible.js';

const bytes = readFileSync('target/wasm32-unknown-unknown/release/ricemath_fluid_compressible_wasm.wasm');
const flow = await load(bytes);
console.log(flow.f64.isentropicAreaRatio(1.4, 2));
```

## Measured inputs (optional)

The plain calls above are unchanged. A call can also take `{ value, stdDev }` records in place of numbers, and
returns `value`, `stdDev` and `gradient` (the slope for each input, in argument order). The JavaScript page
`wasm/js/README.md` has the examples and the rules; this section gives the module part.

| Export | Meaning |
| --- | --- |
| `rm_comp_wasm_u_input_ptr() -> u32` | Address of six `f64`: three values, then three standard deviations |
| `rm_comp_wasm_u_call(function, branch, count) -> i32` | Calls the `_propagate` form of the C library for independent inputs; returns 0 or the C status |
| `rm_comp_wasm_u_output_ptr() -> u32` | Address of seven `f64`: value, deviation, three gradient places, note, count |
| `rm_comp_wasm_u_error_ptr() -> u32` | Address of the error record (same layout as the plain one) |
| `rm_comp_wasm_u_status_name(status) -> u32` | Text of a status, including `bad_std_dev`, `bad_correlation` and `unavailable` |
| `rm_comp_wasm_u_arg_names(function) -> u32` | Space separated argument names of a function |

Paired calls (plain, then measured). The inputs are independent, and a plain number is exact:

```js
const plain = flow.f64.isentropicPressureRatio(1.4, 2);
const measured = flow.f64.isentropicPressureRatio(1.4, { value: 2, stdDev: 0.02 });
```

For correlated inputs use `measured.gradient` and the correlation matrix: the variance is the product of the
gradient, the deviations, the matrix and the same terms again (`g^T S C S g`). `stdDev` assumes no correlation.
`tools/wasm/gen_dts_overloads.py` writes the measured overloads of `wasm/js/compressible.d.ts`, plain signature first.

## Rules

- One instance is for one thread.
- The module has no import.
- The `f32` object rounds each argument to f32 and gives f32 values.
- A function with two answers needs `regime` or `branch`. The caller chooses; there is no default.
- Ratios have no unit. Angles are in radians.
- A Rust panic is a `WebAssembly.RuntimeError` (a trap).
- `@ricemath/fluid-compressible` is published only by `.github/workflows/npm.yml` (tag `npm-v*`, npm
  trusted publishing); the owner does the first publish.
- A browser example page is not made yet.

## Tests and proof of equal bits

A WebAssembly step of `tools/gate.sh` builds the module for `wasm32-unknown-unknown`, copies it to
`target/wasm/` and runs the three files below. The step after it runs the [example](#example) and
compares its output with this document. Without `node` or without the target each step prints a
`SKIPPED:` line.

| File | What it checks |
| --- | --- |
| `wasm/tests/check-types.mjs` | The value exports of `compressible.js` against the declarations of `compressible.d.ts`, the members of `Functions` and `Compressible` against the loaded module, and the fixed fields of `package.json` |
| `wasm/examples/fixture_results.rs` | Native build: every fixture row meets its route O bound or its error tag; writes one line for each row |
| `wasm/tests/replay.mjs` | The module has no import; every line gives the same status, result bits and invalid input name in the module; all 50 functions have a row; named members of the wrapper |

The lines are tab-separated: `R`, `f64` or `f32`, function, branch code (-1 for none), the arguments
as 16 hex digits of the f64 bits joined by `,`, status, result bits (`-` for an error), name of the
invalid input (else `-`). The last line is `END <count of R lines>`.

The native example checks all 13262 rows (f64 6653, f32 6609) and ends with `END 13262`.
The scripts printed:

```text
types check: 3 exports, 7 declarations, 56 members match
wasm replay: 13262 fixture rows with equal bits (f64 6653, f32 6609), 15 wrapper checks
```

Both failure checks were also exercised: removing `machAngle` from `Functions` made the types
check exit 1 and name `machAngle`; substituting the temperature ratio for `fanno_pressure_ratio`
only in the wasm32 build made replay exit 1 and name `fanno_pressure_ratio`. The correct sources
were restored. The complete WebAssembly gate step took 1.05 seconds with build artifacts cached.

## Example

[wasm/js/example.mjs](../wasm/js/example.mjs) calls f64 and f32 functions, selects both regimes and
shock branches, and reads a `CompressibleError`. After the module is in `target/wasm/` (the gate
copies it there), run from the repository root:

```sh
node wasm/js/example.mjs target/wasm/ricemath_fluid_compressible_wasm.wasm
```

The gate runs this command and compares the output with the block below.

<!-- expected output of wasm/js/example.mjs -->
```text
isentropic p0/p (f64): 7.8244490668672642
isentropic A/A* (f32): 1.68749988
normal shock M2: 0.5773502691896257
normal shock p02/p01: 0.7208738614847452
M at A/A* = 1.6875, subsonic: 0.37224448620275014
M at A/A* = 1.6875, supersonic: 2
oblique shock wave angle, weak: 0.7146508785260833
oblique shock wave angle, strong: 1.4426572346584614
Prandtl-Meyer angle: 0.46041368208269473
error: status 1, code invalid_input, input gamma, reason must be finite and greater than 1
```

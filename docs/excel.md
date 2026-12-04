# Excel Office.js add-in

Perfect-gas compressible flow as worksheet formulas in the `COMPRESSIBLE` namespace.
The add-in calls the same Rust functions as the [WebAssembly wrapper](wasm.md).

## Status

The five Office.js parts are implemented: dispatch, forward functions, inverse functions,
metadata and runtime build, and this checked guide and example. Nothing is published to
AppSource or npm. The Excel XLL chain follows; see [the XLL guide](excel-xll.md) for that binding.

## Functions

Use `=COMPRESSIBLE.<ID>(arguments)` in a worksheet. The table lists every metadata id,
arguments in call order, and the corresponding Rust function. Computation is double precision
(`f64`) only. Ratios, Mach numbers and gamma have no unit; angles are in radians.
All numeric inputs must be finite. A star denotes the sonic state of the same Fanno or
Rayleigh flow; index 0 denotes stagnation conditions. For `4 f L* / D`, `f` is the Fanning
friction factor (the Darcy factor is `4 f`).

Choose `regime` explicitly: `0` subsonic or `1` supersonic. Choose the oblique shock
`branch` explicitly: `0` weak or `1` strong. These arguments must be whole numbers;
there is no default. Use Excel's local argument separator if it differs from the commas below.

| Excel name | Arguments, units and ranges | Rust function |
| --- | --- | --- |
| `COMPRESSIBLE.EXPANSION_FAN_MACH` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 1.; `turn`: Turn (radians), finite, at least 0; prandtl_meyer_angle + turn below its limit. | `expansion_fan_mach` |
| `COMPRESSIBLE.FANNO_DENSITY_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and greater than 0. | `fanno_density_ratio` |
| `COMPRESSIBLE.FANNO_FRICTION_PARAMETER` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and greater than 0. | `fanno_friction_parameter` |
| `COMPRESSIBLE.FANNO_MACH_FROM_FRICTION_PARAMETER` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `value`: Friction parameter 4 f L* / D (no unit), finite and at least 0; on the supersonic branch below (gamma + 1)/(2 gamma) ln((gamma + 1)/(gamma - 1)) - 1/gamma.; `regime`: Branch (no unit): 0 subsonic, 1 supersonic; finite whole number. | `fanno_mach_from_friction_parameter` |
| `COMPRESSIBLE.FANNO_MACH_FROM_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: Pressure ratio p/p* (no unit), finite and greater than 0. | `fanno_mach_from_pressure_ratio` |
| `COMPRESSIBLE.FANNO_MACH_FROM_TEMPERATURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: Temperature ratio T/T* (no unit), finite, greater than 0, at most (gamma + 1)/2. | `fanno_mach_from_temperature_ratio` |
| `COMPRESSIBLE.FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: Total pressure ratio p0/p0* (no unit), finite and at least 1.; `regime`: Branch (no unit): 0 subsonic, 1 supersonic; finite whole number. | `fanno_mach_from_total_pressure_ratio` |
| `COMPRESSIBLE.FANNO_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and greater than 0. | `fanno_pressure_ratio` |
| `COMPRESSIBLE.FANNO_TEMPERATURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 0. | `fanno_temperature_ratio` |
| `COMPRESSIBLE.FANNO_TOTAL_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and greater than 0. | `fanno_total_pressure_ratio` |
| `COMPRESSIBLE.FANNO_VELOCITY_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 0. | `fanno_velocity_ratio` |
| `COMPRESSIBLE.ISENTROPIC_AREA_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and greater than 0. | `isentropic_area_ratio` |
| `COMPRESSIBLE.ISENTROPIC_DENSITY_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 0. | `isentropic_density_ratio` |
| `COMPRESSIBLE.ISENTROPIC_MACH_FROM_AREA_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: Area ratio A/A* (no unit), finite and at least 1.; `regime`: Branch (no unit): 0 subsonic, 1 supersonic; finite whole number. | `isentropic_mach_from_area_ratio` |
| `COMPRESSIBLE.ISENTROPIC_MACH_FROM_DENSITY_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: Density ratio rho0/rho (no unit), finite and at least 1. | `isentropic_mach_from_density_ratio` |
| `COMPRESSIBLE.ISENTROPIC_MACH_FROM_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: Pressure ratio p0/p (no unit), finite and at least 1. | `isentropic_mach_from_pressure_ratio` |
| `COMPRESSIBLE.ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: Temperature ratio T0/T (no unit), finite and at least 1. | `isentropic_mach_from_temperature_ratio` |
| `COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 0. | `isentropic_pressure_ratio` |
| `COMPRESSIBLE.ISENTROPIC_TEMPERATURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 0. | `isentropic_temperature_ratio` |
| `COMPRESSIBLE.MACH_ANGLE` | `mach`: Mach number (no unit), finite and at least 1. | `mach_angle` |
| `COMPRESSIBLE.NORMAL_SHOCK_DENSITY_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Upstream Mach number (no unit), finite and at least 1. | `normal_shock_density_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Upstream Mach number (no unit), finite and at least 1. | `normal_shock_mach` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: Density ratio rho2/rho1 (no unit), finite and at least 1; below (gamma + 1)/(gamma - 1). | `normal_shock_mach_from_density_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach2`: Downstream Mach (no unit), finite, sqrt((gamma - 1)/(2 gamma)) < mach2 <= 1. | `normal_shock_mach_from_downstream_mach` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: Pressure ratio p2/p1 (no unit), finite and at least 1. | `normal_shock_mach_from_pressure_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: Temperature ratio T2/T1 (no unit), finite and at least 1. | `normal_shock_mach_from_temperature_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: Total pressure ratio p02/p01 (no unit), finite, 0 < ratio <= 1. | `normal_shock_mach_from_total_pressure_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_PITOT_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Upstream Mach number (no unit), finite and at least 1. | `normal_shock_pitot_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Upstream Mach number (no unit), finite and at least 1. | `normal_shock_pressure_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_TEMPERATURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Upstream Mach number (no unit), finite and at least 1. | `normal_shock_temperature_ratio` |
| `COMPRESSIBLE.NORMAL_SHOCK_TOTAL_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Upstream Mach number (no unit), finite and at least 1. | `normal_shock_total_pressure_ratio` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_DEFLECTION` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 1.; `beta`: Wave angle (radians), finite, 0 < beta <= pi/2 and mach sin(beta) >= 1. | `oblique_shock_deflection` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_DOWNSTREAM_MACH` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 1.; `beta`: Wave angle (radians), finite, 0 < beta <= pi/2 and mach sin(beta) >= 1. | `oblique_shock_downstream_mach` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 1. | `oblique_shock_max_deflection` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 1. | `oblique_shock_max_deflection_wave_angle` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_DEFLECTION` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 1. | `oblique_shock_sonic_deflection` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_SONIC_WAVE_ANGLE` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 1. | `oblique_shock_sonic_wave_angle` |
| `COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 1.; `theta`: Deflection (radians), finite, at least 0, at most oblique_shock_max_deflection.; `branch`: Shock branch (no unit): 0 weak, 1 strong; finite whole number. | `oblique_shock_wave_angle` |
| `COMPRESSIBLE.PRANDTL_MEYER_ANGLE` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 1. | `prandtl_meyer_angle` |
| `COMPRESSIBLE.PRANDTL_MEYER_MACH` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `nu`: Angle (radians), finite, at least 0 and below prandtl_meyer_max_angle. | `prandtl_meyer_mach` |
| `COMPRESSIBLE.PRANDTL_MEYER_MAX_ANGLE` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1. | `prandtl_meyer_max_angle` |
| `COMPRESSIBLE.RAYLEIGH_DENSITY_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and greater than 0. | `rayleigh_density_ratio` |
| `COMPRESSIBLE.RAYLEIGH_MACH_FROM_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: p/p* (no unit), finite, 0 < ratio <= gamma + 1. | `rayleigh_mach_from_pressure_ratio` |
| `COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: p0/p0* (no unit), finite, at least 1; subsonic: at most the ratio at Mach 0.; `regime`: Branch (no unit): 0 subsonic, 1 supersonic; finite whole number. | `rayleigh_mach_from_total_pressure_ratio` |
| `COMPRESSIBLE.RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `ratio`: T0/T0* (no unit), finite, in [0, 1]; supersonic: ((gamma^2 - 1)/gamma^2, 1].; `regime`: Branch (no unit): 0 subsonic, 1 supersonic; finite whole number. | `rayleigh_mach_from_total_temperature_ratio` |
| `COMPRESSIBLE.RAYLEIGH_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 0. | `rayleigh_pressure_ratio` |
| `COMPRESSIBLE.RAYLEIGH_TEMPERATURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 0. | `rayleigh_temperature_ratio` |
| `COMPRESSIBLE.RAYLEIGH_TOTAL_PRESSURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 0. | `rayleigh_total_pressure_ratio` |
| `COMPRESSIBLE.RAYLEIGH_TOTAL_TEMPERATURE_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 0. | `rayleigh_total_temperature_ratio` |
| `COMPRESSIBLE.RAYLEIGH_VELOCITY_RATIO` | `gamma`: Ratio of specific heats (no unit), finite and greater than 1.; `mach`: Mach number (no unit), finite and at least 0. | `rayleigh_velocity_ratio` |

## Errors

| Failure | Worksheet cell |
| --- | --- |
| Invalid input (`invalid_input`, status 1) | `#NUM!` |
| No physical value or unrepresentable result (`no_value`, status 2) | `#NUM!` |
| Solver did not converge (`no_convergence`, status 3) | `#VALUE!` |
| Other `CompressibleError`, including invalid branch or bad call (status 100) | `#VALUE!` |

Hover over the error cell to read its message. The wrapper retains the status text and
number, input name when present, and reason; for example invalid gamma says that `gamma`
must be finite and greater than one. The browser runtime creates a `CustomFunctions.Error`
with that message. In Node the default error factory produces an `Error` prefixed with the
cell code. `#N/A` is supported by the host error factory but is not currently emitted by
these mappings. Other JavaScript exceptions and wasm traps propagate as exceptions.

## How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and the compiled
`register.js` module. On `Office.onReady`, registration fetches the wasm asset, calls
`setEngine`, installs the Excel error factory, then associates every uppercase function id.
`excel/generated/functions.json` supplies descriptions and parameter information to Excel;
`excel/tools/addin.mjs` generates it from the JSDoc of `excel/src/functions.ts` and checks for
drift. Do not edit the generated metadata by hand.

Each worksheet function calls the `f64` object in `wasm/js/compressible.js`. That wrapper
calls the plain ABI in `wasm/`, which uses `capi/` and the core Rust crate. There is no
runtime npm dependency. The manifest declares the `COMPRESSIBLE` namespace and a shared
runtime with long lifetime. One wasm instance serves that runtime.

## Build and sideload

These are owner steps; the gate does not run them as a sideload or install anything.
The gate does check the build separately. Run from the repository root with the Rust wasm
target and the host JavaScript tools installed:

```sh
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-fluid-compressible-wasm
node excel/tools/addin.mjs build target/excel/dist
```

The output preserves `excel/src/`, `excel/generated/` and `wasm/js/`, and puts `manifest.xml`
at the build root. The wasm asset is copied beside `register.js`; build the module first
so the add-in build does not report it as skipped.

1. Serve `target/excel/dist` over HTTPS on `localhost:3000`, using a certificate trusted by
   the Excel host. The repository does not start an HTTPS server.
2. The manifest URLs `https://localhost:3000/excel/src/functions.html` and
   `https://localhost:3000/excel/generated/functions.json` are sideload placeholders.
   Keep the served paths consistent with them, or update the owner's deployment copy.
3. In a host with custom functions and shared runtime support, choose **Insert > Add-ins >
   Upload My Add-in**, then select `target/excel/dist/manifest.xml`.
4. Enter `=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2)` in a cell and compare with the
   checked example below.

The online `office-addin-manifest validate target/excel/dist/manifest.xml` command is an
owner check, separate from the offline gate. The gate checks XML, resources and namespace
locally; it does not prove Excel host compatibility or perform a real sideload.

## Lint and tests

Install host tools once as an owner step (the gate never runs `npm install`):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate uses that prefix by default; `RICEMATH_JS_TOOLS` can select another host tool
prefix. No package installation is needed in `excel/`. Run the repository gate:

```sh
nice -n 10 tools/gate.sh
```

Its Excel steps check `functions.json` against JSDoc, run `tsc --strict --noEmit`, run
ESLint with typescript-eslint strict rules and Prettier, check the manifest, run all
`excel/tests/*.test.ts` under Node over the wasm module, and build `target/excel/dist`.
Lint exceptions must use exactly `// eslint-disable-next-line <rule> -- <reason>`.
TypeScript must remain erasable; tests await each `node:test` call and type their callbacks.

The Node tests need no Excel. They cover dispatch and error mapping, fixture replay,
inverse branches and edge cases, metadata and manifest rejection, registration ordering,
build outputs, and this guide's source and output. `excel/tests/docs.test.ts` compares
output line by line and names the document line if it differs; it also tests altered,
missing and extra output lines, every metadata id and argument, and the required sections.
A green gate exits zero and ends with `GATE GREEN`.

To run only the documentation tests after building the wasm module:

```sh
RICEMATH_FLUID_COMPRESSIBLE_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_fluid_compressible_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

## Example

Run the checked Node example from the repository root, passing the module path as its
first argument. It prints five formulas from different flow modules with 12 significant
digits, followed by a `#NUM!` cell with its message and a `#VALUE!` cell for an invalid branch.
Excel displays the error code in the cell and its explanatory message on hover; Node prints
both together. Excel's numeric display depends on the cell's number format.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_fluid_compressible_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->

```text
=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2) = 7.82444906687
=COMPRESSIBLE.NORMAL_SHOCK_MACH(1.4,2) = 0.577350269190
=COMPRESSIBLE.FANNO_FRICTION_PARAMETER(1.4,2) = 0.304996502581
=COMPRESSIBLE.PRANDTL_MEYER_ANGLE(1.4,2) = 0.460413682083
=COMPRESSIBLE.RAYLEIGH_TEMPERATURE_RATIO(1.4,2) = 0.528925619835
=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1,2) = #NUM!: invalid_input (status 1): gamma: must be finite and greater than 1
=COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE(1.4,2,0.2,2) = #VALUE!: bad_call (status 100): an explicit valid branch is required
```

Source (`excel/examples/example.ts`):

```ts
// Example for docs/excel.md.
// Usage: node --experimental-strip-types excel/examples/example.ts <wasm module>
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/compressible.js";
import { setEngine } from "../src/engine.ts";
import * as flow from "../src/functions.ts";

function wasmPath(): string {
  const path = process.argv[2];
  if (path === undefined || path.length === 0) {
    throw new Error(
      "usage: node --experimental-strip-types excel/examples/example.ts <wasm module>",
    );
  }
  return path;
}

function show(formula: string, value: () => number): void {
  try {
    console.log(`${formula} = ${value().toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} = ${error.message}`);
  }
}

setEngine(await load(readFileSync(wasmPath())));

show("=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1.4,2)", (): number =>
  flow.isentropic_pressure_ratio(1.4, 2),
);
show("=COMPRESSIBLE.NORMAL_SHOCK_MACH(1.4,2)", (): number => flow.normal_shock_mach(1.4, 2));
show("=COMPRESSIBLE.FANNO_FRICTION_PARAMETER(1.4,2)", (): number =>
  flow.fanno_friction_parameter(1.4, 2),
);
show("=COMPRESSIBLE.PRANDTL_MEYER_ANGLE(1.4,2)", (): number => flow.prandtl_meyer_angle(1.4, 2));
show("=COMPRESSIBLE.RAYLEIGH_TEMPERATURE_RATIO(1.4,2)", (): number =>
  flow.rayleigh_temperature_ratio(1.4, 2),
);
show("=COMPRESSIBLE.ISENTROPIC_PRESSURE_RATIO(1,2)", (): number =>
  flow.isentropic_pressure_ratio(1, 2),
);
show("=COMPRESSIBLE.OBLIQUE_SHOCK_WAVE_ANGLE(1.4,2,0.2,2)", (): number =>
  flow.oblique_shock_wave_angle(1.4, 2, 0.2, 2),
);
```

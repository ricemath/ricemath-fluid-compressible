# @ricemath/fluid-compressible

Compressible flow relations (isentropic flow, normal and oblique shocks, Fanno and Rayleigh flow)
for JavaScript. The package holds a WebAssembly module with no imports and a thin wrapper; all
computing happens in the module. Node 22 or later, or a browser.

## Install

```sh
npm install @ricemath/fluid-compressible
```

## Example (Node)

```js
import { load } from "@ricemath/fluid-compressible";

// With no argument, load() reads the compressible.wasm file of the package.
const m = await load();
console.log(m.version);
// Rayleigh flow: static pressure ratio p/p* at Mach 2 for gamma 1.4.
console.log(m.f64.rayleighPressureRatio(1.4, 2.0));
// load(bytes) also takes module bytes or a compiled WebAssembly.Module.
```

The functions, branches, error codes and the f32 set are described in
[docs/wasm.md](https://github.com/ricemath/ricemath-fluid-compressible-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.

// Example of docs/wasm.md. Usage: node wasm/js/example.mjs <path of the .wasm file>
import { readFileSync } from 'node:fs';
import { CompressibleError, load } from './compressible.js';

const m = await load(readFileSync(process.argv[2]));

console.log(`isentropic p0/p (f64): ${m.f64.isentropicPressureRatio(1.4, 2).toPrecision(17)}`);
console.log(`isentropic A/A* (f32): ${m.f32.isentropicAreaRatio(1.4, 2).toPrecision(9)}`);
console.log(`normal shock M2: ${m.f64.normalShockMach(1.4, 2)}`);
console.log(`normal shock p02/p01: ${m.f64.normalShockTotalPressureRatio(1.4, 2)}`);
for (const regime of ['subsonic', 'supersonic']) {
  console.log(`M at A/A* = 1.6875, ${regime}: ${m.f64.isentropicMachFromAreaRatio(1.4, 1.6875, regime)}`);
}
for (const branch of ['weak', 'strong']) {
  console.log(`oblique shock wave angle, ${branch}: ${m.f64.obliqueShockWaveAngle(1.4, 2, 0.2, branch)}`);
}
console.log(`Prandtl-Meyer angle: ${m.f64.prandtlMeyerAngle(1.4, 2)}`);

try {
  m.f64.isentropicPressureRatio(1, 2);
  process.exitCode = 1;
} catch (error) {
  if (!(error instanceof CompressibleError)) throw error;
  const { status, code, input, reason } = error;
  console.log(`error: status ${status}, code ${code}, input ${input}, reason ${reason}`);
}

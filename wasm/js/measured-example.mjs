// The measured example of docs/wasm.md and wasm/js/README.md. Usage: node measured-example.mjs <module.wasm>
import { readFileSync } from "node:fs";
import { load } from "./compressible.js";

const flow = await load(readFileSync(process.argv[2]));
console.log(flow.f64.isentropicPressureRatio(1.4, 2));
const r = flow.f64.isentropicPressureRatio(1.4, { value: 2, stdDev: 0.02 });
console.log(r.value, r.stdDev, r.gradient);
// Correlated inputs: variance = g^T C g, with the full gradient g and the correlation matrix C.
const q = flow.f64.isentropicPressureRatio({ value: 1.4, stdDev: 0.01 }, { value: 2, stdDev: 0.02 });
const [sg, sm] = [0.01, 0.02];
const rho = 0.5;
const variance = (q.gradient[0] * sg) ** 2 + (q.gradient[1] * sm) ** 2 + 2 * rho * q.gradient[0] * sg * q.gradient[1] * sm;
console.log(Math.sqrt(variance));

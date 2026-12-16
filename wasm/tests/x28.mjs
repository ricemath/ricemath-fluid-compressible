// Replays the lines of wasm/examples/x28_results.rs (stdin) through m.highSpeed and requires the
// same status and result bits. Usage: node x28.mjs <module.wasm> < lines
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { CompressibleError, load } from "../js/compressible.js";

const m = await load(readFileSync(process.argv[2]));
const view = new DataView(new ArrayBuffer(8));
/** @param {number} value */
const toBits = (value) => (view.setFloat64(0, value), view.getBigUint64(0).toString(16).padStart(16, "0"));
const names = Object.keys(m.highSpeed.f64);
const seen = new Set();
for (const line of readFileSync(0, "utf8").trim().split("\n")) {
  const [type, number, branch, args, status, bits] = line.split("\t");
  const name = names[Number(number)];
  const values = args.split(",").map(Number);
  if (number === "2" || number === "5") values.push(Number(branch));
  const functions = /** @type {Record<string, (...a: number[]) => number | object>} */ (
    /** @type {unknown} */ (m.highSpeed[type === "f64" ? "f64" : "f32"]));
  let got;
  try {
    const result = functions[name](...values);
    got = `0 ${(typeof result === "number" ? [result] : Object.values(result)).map(toBits).join(",")}`;
    seen.add(name);
  } catch (error) {
    if (!(error instanceof CompressibleError)) throw error;
    got = `${error.status} `;
  }
  assert.equal(got, `${status} ${bits}`, `${type} ${name}(${values.join(", ")})`);
}
assert.equal(seen.size, 11, "a function has no successful row");
assert.throws(() => m.highSpeed.f64.conicalShockWaveAngleTaylorMaccoll(1.4, 3, 0.3, /** @type {any} */ (undefined)),
  (e) => e instanceof CompressibleError && e.status === 100, "missing branch");

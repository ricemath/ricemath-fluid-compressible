// Replays the lines of wasm/examples/x28_results.rs (stdin) through m.highSpeed and requires the
// same status and result bits. Usage: node x28.mjs <module.wasm> < lines
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { CompressibleError, load } from "../js/compressible.js";

const view = new DataView(new ArrayBuffer(8));
/** @param {string} hex */
function fromBits(hex) {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}
/** @param {number} value */
function toBits(value) {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

// The wrapper names in the order of the function numbers.
const NAMES = [
  "conicalShockFlowTaylorMaccoll", "conicalShockMaxConeAngleTaylorMaccoll",
  "conicalShockWaveAngleTaylorMaccoll", "shockPolarVelocity", "shockPolarPressure",
  "obliqueShockRegularReflection", "endWallReflectedShockPressureRatio", "vibrationalGamma",
  "vibrationalIsentropicMach", "vibrationalIsentropicPressureRatio", "vibrationalNormalShock",
];
const BRANCHED = [2, 5];

const m = await load(readFileSync(process.argv[2]));
assert.deepEqual(Object.keys(m.highSpeed.f64), NAMES);
assert.deepEqual(Object.keys(m.highSpeed.f32), NAMES);

const seen = new Set();
let rows = 0;
let end = -1;
for (const line of readFileSync(0, "utf8").split("\n")) {
  if (line.startsWith("END ")) end = Number(line.slice(4));
  if (!line.startsWith("R\t")) continue;
  const [, type, number, branch, argBits, status, resultBits] = line.split("\t");
  const name = NAMES[Number(number)];
  const args = argBits.split(",").map(fromBits);
  const values = BRANCHED.includes(Number(number)) ? [...args, Number(branch)] : args;
  const functions = /** @type {Record<string, (...a: number[]) => number | Record<string, number>>} */ (
    /** @type {unknown} */ (m.highSpeed[type === "f64" ? "f64" : "f32"]));
  let got;
  try {
    const result = functions[name](...values);
    const list = typeof result === "number" ? [result] : Object.values(result);
    got = `0 ${list.map(toBits).join(",")}`;
  } catch (error) {
    if (!(error instanceof CompressibleError)) throw error;
    got = `${error.status} `;
  }
  assert.equal(got, `${status} ${resultBits}`, `${type} ${name}(${values.join(", ")})`);
  if (status === "0") seen.add(name);
  rows += 1;
}
assert.equal(rows, end, "row count");
assert.equal(seen.size, NAMES.length, "a function has no successful row");
assert.throws(() => m.highSpeed.f64.conicalShockWaveAngleTaylorMaccoll(1.4, 3, 0.3, /** @type {any} */ (undefined)),
  (e) => e instanceof CompressibleError && e.status === 100, "missing branch");

console.log(`x28 replay: ${rows} rows with equal bits`);

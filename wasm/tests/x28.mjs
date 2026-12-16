// Replays wasm/examples/x28_results.rs (stdin) through m.highSpeed; status and bits must agree.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { CompressibleError, load } from "../js/compressible.js";

const m = await load(readFileSync(process.argv[2]));
const view = new DataView(new ArrayBuffer(8));
/** @param {number} value */
const toBits = (value) => (view.setFloat64(0, value), view.getBigUint64(0).toString(16).padStart(16, "0"));
const seen = new Set();
for (const line of readFileSync(0, "utf8").split("\n").filter(Boolean)) {
  const [type, number, branch, args, status, bits] = line.split("\t");
  const functions = /** @type {any} */ (m.highSpeed)[type];
  const name = Object.keys(functions)[Number(number)];
  const values = args.split(",").map(Number);
  if (number === "2" || number === "5") values.push(Number(branch));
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

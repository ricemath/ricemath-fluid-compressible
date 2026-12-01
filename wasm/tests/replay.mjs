// Replays the lines of wasm/examples/fixture_results.rs (stdin) in the module and requires the
// same status, result bits and invalid input name. Usage: node replay.mjs <module.wasm> < lines
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { CompressibleError, load } from "../js/compressible.js";

const EXPECTED_ROWS = 13262;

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

const module = new WebAssembly.Module(readFileSync(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module), [], "the module has an import");
const m = await load(module);

const seen = new Set();
const differences = [];
const rows = { f64: 0, f32: 0 };
let end = -1;
for (const line of readFileSync(0, "utf8").split("\n")) {
  if (line.startsWith("END ")) end = Number(line.slice(4));
  if (!line.startsWith("R\t")) continue;
  const [, type, name, code, argBits, status, result, input] = line.split("\t");
  assert.ok(type === "f64" || type === "f32", `unknown type in line: ${line}`);
  rows[type] += 1;
  seen.add(name);
  const args = argBits.split(",").map(fromBits);
  const branch = code === "-1" ? undefined : /** @type {0 | 1} */ (Number(code));
  const want = status === "0" ? `0 ${result}` : `${status} ${input === "-" ? "" : input}`;
  let got;
  try {
    got = `0 ${toBits(m[type].call(name, args, branch))}`;
  } catch (error) {
    got = error instanceof CompressibleError ? `${error.status} ${error.input}` : String(error);
  }
  if (got !== want) {
    differences.push(`${type} ${name}(${args.join(", ")}) branch ${code}: native ${want}, wasm ${got}`);
  }
}

const count = rows.f64 + rows.f32;
const faults = [];
if (differences.length) faults.push(`${differences.length} rows differ`, ...differences.slice(0, 20));
if (count !== end || count !== EXPECTED_ROWS) {
  faults.push(`${count} R lines, END ${end}, expected ${EXPECTED_ROWS}`);
}
if (m.functionNames.length !== 50) faults.push(`${m.functionNames.length} function names, not 50`);
for (const name of m.functionNames) {
  if (!seen.has(name)) faults.push(`no row for ${name}`);
}
if (faults.length) {
  console.error(`wasm replay failed:\n${faults.join("\n")}`);
  process.exit(1);
}

let checks = 0;
/** @param {unknown} actual @param {unknown} expected @param {string} what */
function same(actual, expected, what) {
  assert.strictEqual(actual, expected, what);
  checks += 1;
}
/** @param {() => number} run @param {number} status @param {string} what */
function throwsStatus(run, status, what) {
  assert.throws(run, (e) => e instanceof CompressibleError && e.status === status, what);
  checks += 1;
}

same(m.f64.isentropicTemperatureRatio(1.4, 1), 1.2, "isentropicTemperatureRatio");
same(m.f64.rayleighPressureRatio(3, 0), 4, "rayleighPressureRatio");
/** @type {[string, string, number[], ("supersonic" | "weak")?][]} */
const members = [
  ["isentropicMachFromAreaRatio", "isentropic_mach_from_area_ratio", [1.4, 2], "supersonic"],
  ["fannoMachFromFrictionParameter", "fanno_mach_from_friction_parameter", [1.4, 0.5], "supersonic"],
  ["obliqueShockWaveAngle", "oblique_shock_wave_angle", [1.4, 2, 0.1], "weak"],
  ["obliqueShockDeflection", "oblique_shock_deflection", [1.4, 2, 0.8]],
  ["machAngle", "mach_angle", [2]],
];
for (const type of /** @type {const} */ (["f64", "f32"])) {
  for (const [member, name, args, branch] of members) {
    const values = branch === undefined ? args : [...args, branch];
    same(m[type][member](...values), m[type].call(name, args, branch), `${type}.${member}`);
  }
}
throwsStatus(() => m.f64.obliqueShockWaveAngle(1.4, 2, 1, "weak"), 2, "detached shock");
throwsStatus(() => m.f64.isentropicMachFromAreaRatio(1.4, 2, "transonic"), 100, "bad regime");
const manifest = readFileSync(new URL("../../Cargo.toml", import.meta.url), "utf8");
same(m.version, /^version\s*=\s*"([^"]+)"/m.exec(manifest)?.[1], "version");

console.log(`wasm replay: ${count} fixture rows with equal bits (f64 ${rows.f64}, f32 ${rows.f32}), ${checks} wrapper checks`);

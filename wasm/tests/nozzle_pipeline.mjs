// Replays the reference files of tests/ (read in place) through m.nozzle, m.compression and m.pipeline, with
// the tolerances of tests/nozzle.rs, tests/pipeline.rs and tests/compression.rs, and tests invalid input.
// Usage: node nozzle_pipeline.mjs <module.wasm>
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { CompressibleError, STATUS, load } from "../js/compressible.js";

const m = await load(readFileSync(process.argv[2]));
const root = (/** @type {string} */ rel) => readFileSync(new URL(`../../${rel}`, import.meta.url), "utf8");
/** @param {number} got @param {number} want @param {number} tol @param {string} what */
function close(got, want, tol, what) {
  assert.ok(Math.abs(got - want) <= tol * Math.max(Math.abs(want), 1e-300), `${what}: got ${got}, want ${want}`);
}
/** @param {string} name @returns {number[][]} */
function tsv(name) {
  const rows = root("tests/data/nozzle_reference.tsv").split("\n")
    .filter((l) => l && !l.startsWith("#")).map((l) => l.split("\t")).filter((f) => f[0] === name)
    .map((f) => f.slice(1).map(Number));
  assert.ok(rows.length > 0, `rows ${name}`);
  return rows;
}
/** @param {string} rel @param {string} name @returns {number[][]} */
function rustRows(rel, name) {
  const out = [];
  let inside = false;
  for (const raw of root(rel).split("\n")) {
    const line = raw.trim();
    if (line.includes(`const ${name}:`)) inside = true;
    else if (inside && line.startsWith("[")) out.push(line.replace(/^\[|\],?$/g, "").split(",").map((x) => Number(x.replaceAll("_", ""))));
    else if (inside && line.startsWith("]")) return out;
  }
  throw new Error(`no block ${name}`);
}
/** @param {string} name */
function rustConst(name) {
  const line = root("tests/pipeline/refs_compression.rs").split("\n").find((l) => l.includes(`const ${name}:`));
  assert.ok(line, name);
  return Number(line.slice(line.indexOf("=") + 1).replace(";", "").replaceAll("_", "").trim());
}
const nz = m.nozzle.f64;
const loose = (/** @type {number} */ x, /** @type {number} */ strict, /** @type {number} */ weak) => (x < 1.01 ? weak : strict);
for (const r of tsv("critical")) close(nz.criticalPressureRatio(r[0]), r[1], 1e-11, "critical");
for (const r of tsv("choked_param")) close(nz.chokedFlowParameter(r[0]), r[1], 1e-11, "choked_param");
for (const r of tsv("param")) close(nz.massFlowParameter(r[1], r[0]), r[2], 1e-11, "param");
for (const r of tsv("ratios")) {
  const g = nz.pressureRatios(r[1], r[0]);
  const tol = loose(r[1], 1e-11, 1e-8);
  close(g.r1, r[2], tol, "r1"); close(g.r2, r[3], tol, "r2"); close(g.r3, r[4], tol, "r3");
}
for (const r of tsv("cf")) close(nz.thrustCoefficient(r[1], r[2], r[0]), r[3], loose(r[1], 1e-11, 1e-8), "cf");
const names = ["subsonic", "shockInside", "overexpanded", "design", "underexpanded"];
for (const r of tsv("regime")) assert.equal(nz.regime(r[1], r[2], r[0]), names[Math.round(r[3])], "regime");
for (const r of tsv("shock")) {
  const g = nz.shockLocation(r[1], r[2], r[0]);
  const tol = loose(r[1], 1e-10, 1e-7);
  close(g.shockMach, r[3], tol, "ms"); close(g.shockAreaRatio, r[4], tol, "as");
  close(g.exitMach, r[5], tol, "me"); close(g.totalPressureRatio, r[6], tol, "pt");
}
for (const r of tsv("choked_mdot")) {
  close(nz.chokedMassFlow(r[0], r[1], r[2], r[3], r[4]), r[5], 1e-11, "mdot");
  close(nz.throatAreaForMassFlow(r[5], r[1], r[2], r[3], r[4]), r[0], 1e-11, "area");
}
for (const r of tsv("discharge")) {
  const g = nz.dischargeMassFlow(r[0], r[1], r[2], r[3], r[4], r[5], r[6]);
  close(g.massFlow, r[7], 1e-11, "discharge");
  assert.equal(g.choked, Math.round(r[8]) === 1);
}
for (const r of tsv("cstar")) close(nz.characteristicVelocity(r[0], r[1], r[2]), r[3], 1e-11, "c*");
for (const r of tsv("isp")) close(nz.specificImpulse(r[0], r[1]), r[2], 1e-11, "isp");
close(nz.thrust(0.001, 1e6, 1.5), 1500, 1e-15, "thrust");
close(nz.massFlow(1, 1, 1e6, 300, 1.4, 287), nz.chokedMassFlow(1, 1e6, 300, 1.4, 287), 1e-12, "mass flow at Mach 1");

const pl = m.pipeline.f64;
for (const r of rustRows("tests/pipeline/refs.rs", "PAGE")) {
  const input = { sg: 0.693, tAvg: 277.15, length: 160000, diameter: 0.340, p1: 9.0e6, p2: 2.0e6, efficiency: r[1] };
  const q = pl.flow(pl.formulas[r[0]], input);
  close(q, r[3], 1e-12, "page"); close(q, r[2], 1e-5, "page text");
}
const cases = rustRows("tests/pipeline/refs.rs", "CASES");
assert.equal(cases.length, 60);
for (const r of cases) {
  const f = pl.formulas[Math.round(r[0])];
  const input = { sg: r[1], tAvg: r[2], length: r[3], diameter: r[4], p1: r[5], p2: r[6], zAvg: r[7], efficiency: r[8], viscosity: r[9] };
  const want = r[10];
  close(pl.flow(f, input), want, 1e-12, "flow");
  close(pl.inletPressure(f, input, want), input.p1, 1e-10, "p1");
  close(pl.outletPressure(f, input, want), input.p2, 1e-10, "p2");
  close(pl.length(f, input, want), input.length, 1e-10, "length");
  close(pl.diameter(f, input, want), input.diameter, 1e-10, "diameter");
}
const page = { sg: 0.693, tAvg: 277.15, length: 160000, diameter: 0.340, p1: 9.0e6, p2: 2.0e6 };
const all = pl.flowAll(page);
assert.equal(Object.keys(all).length, 8);
for (const f of pl.formulas) assert.equal(all[f], pl.flow(f, page));

const cp = m.compression.f64;
close(cp.isothermalWorkCompression(1e5, 1e6, 300, 1), rustConst("ISO_WORK"), 1e-13, "iso");
close(cp.isentropicWorkCompression(300, 1.4, 1e5, 1e6, 1, 0.78), rustConst("ISEN_WORK"), 1e-13, "isen");
close(cp.isentropicTRiseCompression(286.8, 54050, 432400, 1.4, 1), rustConst("T_RISE_ETA1"), 1e-13, "trise1");
close(cp.isentropicTRiseCompression(286.8, 54050, 432400, 1.4, 0.78), rustConst("T_RISE_ETA078"), 1e-13, "trise078");
const n = cp.polytropicExponent(1.4, 0.78);
close(n, rustConst("POLY_EXP"), 1e-13, "n");
close(cp.polytropicEfficiencyFromExponent(1.4, n), 0.78, 1e-13, "eta_p");
const es = cp.isentropicEfficiencyFromPolytropic(10, 1.4, 0.78);
close(es, rustConst("ETA_S"), 1e-13, "eta_s");
close(cp.polytropicEfficiencyFromIsentropic(10, 1.4, es), 0.78, 1e-12, "eta_p back");
close(cp.compressionPower(100, 2), 200, 1e-15, "power");
close(cp.compressionPowerMass(100, 0.02, 4), 20000, 1e-15, "power mass");
// f32 agrees with f64 to 1e-4.
close(m.nozzle.f32.criticalPressureRatio(1.4), nz.criticalPressureRatio(1.4), 1e-4, "f32 critical");
close(m.pipeline.f32.flow("weymouth", page), pl.flow("weymouth", page), 1e-4, "f32 weymouth");

// Invalid input: an error of the module with the name of the input, not a trap.
/** @param {() => unknown} fn @param {string} input */
const invalid = (fn, input) => assert.throws(fn, (e) => e instanceof CompressibleError && e.status === STATUS.INVALID_INPUT && e.input === input);
invalid(() => nz.criticalPressureRatio(1), "gamma");
invalid(() => nz.massFlow(0, 1, 1e6, 300, 1.4, 287), "area");
invalid(() => nz.dischargeMassFlow(1, 1e6, 300, 2e6, 1.4, 287, 1), "back_pressure");
invalid(() => nz.pressureRatios(0.5, 1.4), "area_ratio");
invalid(() => pl.flow("weymouth", { ...page, sg: 0 }), "sg");
invalid(() => pl.flowAll({ ...page, p2: page.p1 }), "p2");
invalid(() => cp.isentropicWorkCompression(300, 1, 1e5, 1e6, 1, 0.78), "k");
invalid(() => cp.compressionPower(0, 1), "work_per_mol");
assert.throws(() => nz.shockLocation(2, 0.95, 1.4), (e) => e instanceof CompressibleError && e.status === STATUS.NO_VALUE);
assert.throws(() => pl.outletPressure("weymouth", page, 1e9), (e) => e instanceof CompressibleError && e.status === STATUS.NO_VALUE);
assert.throws(() => nz.criticalPressureRatio(), (e) => e instanceof CompressibleError && e.status === STATUS.BAD_CALL);
assert.throws(() => pl.flow("nope", page), (e) => e instanceof CompressibleError && e.status === STATUS.BAD_CALL);
console.log("nozzle, pipeline and compression: reference rows replayed");

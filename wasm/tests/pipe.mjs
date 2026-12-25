// Replays the reference rows of tests/pipe_flow/refs.rs (read in place) through m.pipeFlow, with the
// tolerances of tests/pipe_flow.rs, and tests invalid input. Usage: node pipe.mjs <module.wasm>
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { CompressibleError, STATUS, load } from "../js/compressible.js";

const m = await load(readFileSync(process.argv[2]));
const text = readFileSync(new URL("../../tests/pipe_flow/refs.rs", import.meta.url), "utf8");
/** @type {number[][][]} */
const tables = [];
for (const line of text.split("\n")) {
  if (line.includes("pub(crate) const")) tables.push([]);
  const row = /^\s*\[(.*)\],\s*$/.exec(line);
  if (row && tables.length) tables[tables.length - 1].push(row[1].split(",").map((x) => Number(x.replaceAll("_", ""))));
}
const [iso, adi] = tables;
assert.ok(iso.length > 0 && adi.length > 0, "reference rows read");
/** @param {number} got @param {number} want @param {number} tol @param {string} what */
function close(got, want, tol, what) {
  assert.ok(Math.abs(got - want) <= tol * Math.abs(want), `${what}: got ${got}, want ${want}`);
}
const p = m.pipeFlow.f64;
for (const [p1, g, t, r, f, l, d, p2] of iso) {
  const flow = p.isothermalMassFlux(p1, p2, t, r, f, l, d);
  assert.equal(flow.choked, false);
  close(flow.massFlux, g, 1e-9, "isothermal flux");
  close(p.isothermalOutletPressure(p1, g, t, r, f, l, d), p2, 1e-9, "outlet pressure");
  close(p.isothermalInletPressure(p2, g, t, r, f, l, d), p1, 1e-9, "inlet pressure");
}
for (const [gamma, m1, n, m2, pr, tr] of adi) {
  const flow = p.adiabaticMassFlux(gamma, 3.0e5, 300.0, 3.0e5 * pr, 287.05, n);
  assert.equal(flow.choked, false);
  close(flow.mach1, m1, 1e-8, "mach1");
  close(flow.mach2, m2, 1e-8, "mach2");
  close(flow.temperature2, 300.0 * tr, 1e-9, "temperature2");
  close(flow.massFlux, 3.0e5 * m1 * Math.sqrt(gamma / (287.05 * 300.0)), 1e-8, "flux");
}
assert.equal(p.isothermalChokePressureRatio(0), 1);
const choked = p.adiabaticMassFlux(1.4, 3e5, 300, 1e3, 287.05, 32);
assert.ok(choked.choked && choked.mach2 === 1);
close(p.volumetricFlowAtReference(2, 287.05, 101325, 273.15), (2 * 287.05 * 273.15) / 101325, 1e-14, "volume");
// f32 agrees with f64 to 1e-3 on the first isothermal row.
const [p1, g, t, r, f, l, d, p2] = iso[0];
close(m.pipeFlow.f32.isothermalMassFlux(p1, p2, t, r, f, l, d).massFlux, g, 1e-3, "f32 flux");
// Invalid input: an error of the module, not a trap.
assert.throws(() => p.isothermalMassFlux(0, 4.5e5, 300, 287.05, 0.02, 100, 0.05),
  (e) => e instanceof CompressibleError && e.status === STATUS.INVALID_INPUT && e.input === "p1");
assert.throws(() => p.isothermalChokePressureRatio(-1),
  (e) => e instanceof CompressibleError && e.input === "loss");
assert.throws(() => p.adiabaticMassFlux(1, 3e5, 300, 2e5, 287.05, 32),
  (e) => e instanceof CompressibleError && e.input === "gamma");
assert.throws(() => p.isothermalInletPressure(1e5, 1000, 300, 287.05, 0.02, 100, 0.05),
  (e) => e instanceof CompressibleError && e.status === STATUS.NO_VALUE);
assert.throws(() => p.volumetricFlowAtReference(1, 287.05, 1e5), (e) => e instanceof CompressibleError && e.status === STATUS.BAD_CALL);
console.log(`pipe flow: ${iso.length} isothermal and ${adi.length} adiabatic rows`);

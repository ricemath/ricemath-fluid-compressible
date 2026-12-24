// Measured inputs through the WebAssembly module. Usage: node uncertain.mjs <module.wasm>
// Scenarios: plain calls unchanged, results against tests/data/uncertain_reference.tsv, rejected inputs,
// near_limit warnings, unavailable outputs.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load } from "../js/compressible.js";

const m = await load(readFileSync(process.argv[2]));
const camel = (/** @type {string} */ name) => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const branches = { sub: "subsonic", sup: "supersonic", super: "supersonic", weak: "weak", strong: "strong" };

// Plain calls: same bits, same errors.
assert.equal(Object.is(m.f64.isentropicPressureRatio(1.4, 2), m.f64.call("isentropic_pressure_ratio", [1.4, 2])), true);
assert.throws(() => m.f64.isentropicPressureRatio(1.4, "2"), /arguments must be numbers/);
assert.throws(() => m.f64.isentropicPressureRatio(1.4, null), /arguments must be numbers/);
assert.throws(() => m.f64.isentropicPressureRatio(1.4), /wrong argument count/);

// Reference rows with two inputs: value bits, deviation and gradient in argument order.
const rows = readFileSync(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url), "utf8")
  .split("\n").filter((line) => line && !line.startsWith("#")).map((line) => line.split("\t")).filter((f) => f.length === 10);
assert.ok(rows.length >= 100);
const close = (/** @type {number} */ got, /** @type {number} */ want) =>
  assert.ok(Math.abs(got - want) <= 1e-9 * Math.max(1, Math.abs(want)), `${got} against ${want}`);
for (const [name, branch, g, x, ug, ux, value, dg, dx, sd] of rows) {
  const f = m.f64[camel(name)];
  const extra = branch === "-" ? [] : [branches[/** @type {keyof typeof branches} */ (branch)]];
  const plain = f(Number(g), Number(x), ...extra);
  const r = f({ value: Number(g), stdDev: Number(ug) }, { value: Number(x), stdDev: Number(ux) }, ...extra);
  assert.equal(r.value, plain, name);
  assert.equal(Object.is(r.value, plain), true, name);
  close(r.gradient[0], Number(dg)); close(r.gradient[1], Number(dx)); close(r.stdDev, Number(sd));
  close(r.stdDev ** 2, (r.gradient[0] * Number(ug)) ** 2 + (r.gradient[1] * Number(ux)) ** 2);
  const mixed = f(Number(g), { value: Number(x), stdDev: Number(ux) }, ...extra);
  close(mixed.stdDev, Math.abs(mixed.gradient[1]) * Number(ux));
  assert.equal(f({ value: Number(g), stdDev: 0 }, { value: Number(x), stdDev: 0 }, ...extra).stdDev, 0);
}

// Rejected inputs.
class Uncertain { constructor() { this.value = 2; this.stdDev = 0.1; } }
assert.throws(() => m.f64.machAngle(new Uncertain()), /Uncertain object.*correlation/);
for (const bad of [-1, Infinity, NaN]) {
  assert.throws(() => m.f64.isentropicPressureRatio(1.4, { value: 2, stdDev: bad }), /stdDev/);
}
assert.throws(() => m.f64.isentropicPressureRatio(1.4, { value: 2 }), /value and stdDev/);
assert.throws(() => m.f64.isentropicPressureRatio(1.4, { value: 2, stdDev: 0.1, extra: 1 }), /value and stdDev/);
assert.throws(() => m.f64.isentropicPressureRatio({ value: 1, stdDev: 0.01 }, 2), /invalid_input.*gamma/);
assert.throws(() => m.f32.isentropicPressureRatio(1.4, { value: 2, stdDev: 0.1 }), /f64 only/);

// near_limit through warnings and console.warn.
const seen = [];
const warn = console.warn;
console.warn = (/** @type {string} */ text) => seen.push(text);
const near = m.f64.isentropicPressureRatio(1.4, { value: 0.01, stdDev: 0.01 });
console.warn = warn;
assert.deepEqual(near.warnings, [{ kind: "near_limit", input: "mach" }]);
assert.equal(seen.length, 1);
assert.match(seen[0], /near_limit.*mach/);
assert.ok(Number.isFinite(near.stdDev) && near.gradient.length === 2);
assert.deepEqual(m.f64.isentropicPressureRatio(1.4, { value: 2, stdDev: 0.01 }).warnings, []);
console.log("uncertain: ok");

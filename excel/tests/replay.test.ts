import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, STATUS } from "../../wasm/js/compressible.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fixtures, fromBits, results, toBits } from "./lib/fixtures.ts";

const native = await results();
const path = process.env.RICEMATH_FLUID_COMPRESSIBLE_WASM;
assert.ok(path, "RICEMATH_FLUID_COMPRESSIBLE_WASM must name the wasm module");
const wasm = await load(await readFile(path));
setEngine(wasm);
// The pipe-flow functions take 4 to 7 arguments and two of them return a row, so they are tested in pipe_flow.test.ts.
const pipeFlow = new Set([
  "isothermal_choke_pressure_ratio",
  "isothermal_mass_flux",
  "isothermal_outlet_pressure",
  "isothermal_inlet_pressure",
  "adiabatic_mass_flux",
  "volumetric_flow_at_reference",
]);
const bindings = Object.fromEntries(
  Object.entries(functions).filter(([name]): boolean => !pipeFlow.has(name)),
) as Record<string, ((...args: number[]) => number) | undefined>;

const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
const ids = [...source.matchAll(/@customfunction ([A-Z_]+)/g)]
  .map((match): string => match[1] ?? "")
  .filter((id): boolean => !pipeFlow.has(id.toLowerCase()));

// F32 uses explicit single precision; Ratio needs bigint inputs, which Office custom functions cannot carry.
function checkCoverage(available: typeof bindings): void {
  for (const member of Object.keys(wasm.f64).filter(
    (name): boolean =>
      name !== "call" &&
      !name.endsWith("F32") &&
      !(name.endsWith("Ratio") && Object.hasOwn(wasm.f64, name.slice(0, -"Ratio".length))),
  )) {
    const name = member.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
    assert.equal(typeof available[name], "function", `Missing custom function for ${member}`);
    assert.equal(ids.filter((id): boolean => id === name.toUpperCase()).length, 1, member);
  }
  assert.deepEqual(Object.keys(available).sort(), [...wasm.functionNames].sort());
  assert.equal(ids.length, wasm.functionNames.length);
}

await test("Given the f64 wrapper, when checked, then every member has one custom function", (): void => {
  checkCoverage(bindings);
});

await test("Given a missing custom function, when checked, then failure names the member", (): void => {
  const available = { ...bindings };
  delete available.oblique_shock_wave_angle;
  assert.throws((): void => {
    checkCoverage(available);
  }, /Missing custom function for obliqueShockWaveAngle/);
});

await test("Given fixtures, when replayed, then every f64 row has equal bits or Excel error", async (): Promise<void> => {
  const [f64, f32] = await Promise.all([fixtures("values.tsv"), fixtures("values_f32.tsv")]);
  assert.equal(native.rows.length, f64.length);
  assert.equal(native.total, f64.length + f32.length);
  let replayed = 0;
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  for (const [i, row] of native.rows.entries()) {
    const [, , name, branch, args, status, bits, input] = row;
    assert.ok(name && branch && args && status && bits && input);
    assert.equal(name, f64[i]?.function);
    const fn = bindings[name];
    assert.ok(fn, `Missing custom function for ${name}`);
    const values = args.split(",").map((hex): number => {
      const value = fromBits(hex);
      assert.ok(value !== undefined);
      return value;
    });
    if (branch !== "-1") values.push(Number(branch));
    if (Number(status) === STATUS.OK) {
      assert.notEqual(fromBits(bits), undefined);
      assert.equal(toBits(fn(...values)), bits, `${name} row ${String(i)}`);
    } else {
      assert.equal(fromBits(bits), undefined);
      const code =
        Number(status) === STATUS.INVALID_INPUT || Number(status) === STATUS.NO_VALUE
          ? "#NUM!"
          : "#VALUE!";
      assert.throws(
        (): number => fn(...values),
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(`${code}:`) &&
          (input === "-" || error.message.includes(input)),
        `${name} row ${String(i)}`,
      );
    }
    replayed++;
  }
  assert.equal(replayed, native.rows.length);
  console.log(`Excel replay: ${String(replayed)} f64 lines; 0 unbound`);
});

await test("Given absent result bits, when decoded, then no hex conversion occurs", (): void => {
  assert.equal(fromBits("-"), undefined);
  assert.throws((): unknown => fromBits("invalid"));
});

await test("Given invalid regimes, when called, then branched functions map BAD_CALL to VALUE", (): void => {
  for (const name of [
    "fanno_mach_from_friction_parameter",
    "fanno_mach_from_total_pressure_ratio",
    "isentropic_mach_from_area_ratio",
    "rayleigh_mach_from_total_temperature_ratio",
    "rayleigh_mach_from_total_pressure_ratio",
  ]) {
    const fn = bindings[name];
    assert.ok(fn, name);
    for (const regime of [-1, 2, 0.5, NaN, Infinity]) {
      assert.throws((): number => fn(1.4, 1, regime), /#VALUE!.*branch/);
    }
  }
});

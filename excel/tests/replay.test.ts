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
const bindings: Record<string, ((...args: number[]) => number) | undefined> = functions;

await test("Given part 2, when exports load, then all 27 custom functions exist", (): void => {
  const required = wasm.functionNames.filter(
    (name): boolean =>
      /^(fanno_|isentropic_|normal_shock_)/.test(name) &&
      !/normal_shock_mach_from_(downstream_mach|total_pressure_ratio)$/.test(name),
  );
  assert.equal(required.length, 27);
  for (const name of required) assert.equal(typeof bindings[name], "function", name);
});

await test("Given fixtures, when replayed, then every bound f64 row has equal bits or Excel error", async (): Promise<void> => {
  const [f64, f32] = await Promise.all([fixtures("values.tsv"), fixtures("values_f32.tsv")]);
  assert.equal(native.rows.length, f64.length);
  assert.equal(native.total, f64.length + f32.length);
  let replayed = 0;
  const unbound = new Map<string, number>();
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  for (const [i, row] of native.rows.entries()) {
    const [, , name, branch, args, status, bits, input] = row;
    assert.ok(name && branch && args && status && bits && input);
    assert.equal(name, f64[i]?.function);
    const fn = bindings[name];
    if (!fn) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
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
  assert.ok(replayed > 0);
  console.log(
    `Excel replay: ${String(replayed)} f64 lines; ${String(native.rows.length - replayed)} unbound`,
    Object.fromEntries(unbound),
  );
});

await test("Given absent result bits, when decoded, then no hex conversion occurs", (): void => {
  assert.equal(fromBits("-"), undefined);
  assert.throws((): unknown => fromBits("invalid"));
});

await test("Given invalid regimes, when called, then branched functions map BAD_CALL to VALUE", (): void => {
  for (const fn of Object.values(functions).filter((fn): boolean => fn.length === 3)) {
    for (const regime of [-1, 2, 0.5, NaN, Infinity]) {
      assert.throws((): number => fn(1.4, 1, regime), /#VALUE!.*branch/);
    }
  }
});

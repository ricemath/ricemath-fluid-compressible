import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/compressible.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";

const path = process.env.RICEMATH_FLUID_COMPRESSIBLE_WASM;
assert.ok(path, "RICEMATH_FLUID_COMPRESSIBLE_WASM must name the wasm module");
setEngine(await load(await readFile(path)));
setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
type Fn = (...args: number[]) => (number | string)[][];
const bound = uncertain as unknown as Record<string, Fn | undefined>;
const plainFns = plain as unknown as Record<string, ((...args: number[]) => number) | undefined>;
const branchCode: Record<string, number> = { sub: 0, sup: 1, super: 1, weak: 0, strong: 1 };

const text = await readFile(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
);
const rows = text
  .split("\n")
  .filter((line) => line && !line.startsWith("#"))
  .map((line) => line.split("\t"))
  .filter((f) => f.length === 10);
const close = (got: number, want: number): void => {
  assert.ok(
    Math.abs(got - want) <= 1e-9 * Math.max(1, Math.abs(want)),
    `${String(got)} against ${String(want)}`,
  );
};

await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  let used = 0;
  for (const [name = "", branch = "-", g, x, ug, ux, value, , , sd] of rows) {
    const f = bound[`${name}_u`];
    if (!f) continue;
    used += 1;
    const extra = branch === "-" ? [] : [branchCode[branch] ?? 0];
    const out = f(Number(g), Number(x), Number(ug), Number(ux), ...extra);
    assert.equal(out.length, 1, name);
    const cells = out[0] ?? [];
    assert.equal(cells.length, 3, name);
    close(Number(cells[0]), Number(value));
    close(Number(cells[1]), Number(sd));
    // The value has the bits of the plain call.
    const p = plainFns[name];
    if (p) assert.ok(Object.is(cells[0], p(Number(g), Number(x), ...extra)), name);
  }
  assert.ok(used >= 40, `only ${String(used)} reference rows compared`);
});

const pressure = (...args: number[]): (number | string)[] => {
  const f = bound.isentropic_pressure_ratio_u;
  assert.ok(f);
  return f(...args)[0] ?? [];
};

await test("Given empty std_dev cells, when called, then the std_dev is 0", (): void => {
  const row = pressure(1.4, 2, null as unknown as number, "" as unknown as number);
  assert.equal(row[1], 0);
  assert.equal(row[2], "");
});

await test("Given a bad std_dev, when called, then the error names std_dev", (): void => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws((): unknown => pressure(1.4, 2, 0, bad), /std_dev|stdDev/);
  }
});

await test("Given a value near a limit, when called, then the note names the input", (): void => {
  const row = pressure(1.4, 0.01, 0, 0.01);
  assert.match(String(row[2]), /near_limit: mach/);
  assert.ok(Number.isFinite(Number(row[0])) && Number.isFinite(Number(row[1])));
});

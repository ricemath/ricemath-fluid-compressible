import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/compressible.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as highSpeed from "../src/high_speed.ts";
import { toBits } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_FLUID_COMPRESSIBLE_WASM;
assert.ok(path, "RICEMATH_FLUID_COMPRESSIBLE_WASM must name the wasm module");
setEngine(await load(await readFile(path)));
setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
const bindings: Record<string, ((...args: number[]) => number | number[][]) | undefined> =
  highSpeed;

// Result bits of the Rust crate, three pinned points for each function.
const text = await readFile(new URL("../../tests/data/plain_api.txt", import.meta.url), "utf8");
const reference = new Map<string, string[]>();
for (const line of text.split(/\r?\n/)) {
  const [key, value] = line.split("\t");
  if (key?.startsWith("bits:") && value) reference.set(key, value.split(","));
}
const g = [1.3, 1.4, 1.6];
const m = [2.0, 2.5, 3.0];
const points: Record<string, number[][]> = {
  conical_shock_flow_taylor_maccoll: [0.7, 0.8, 0.9].map((b, i) => [g[i] ?? 0, m[i] ?? 0, b]),
  shock_polar_velocity: [0.7, 0.8, 0.9].map((b, i) => [g[i] ?? 0, m[i] ?? 0, b]),
  shock_polar_pressure: [0.7, 0.8, 0.9].map((b, i) => [g[i] ?? 0, m[i] ?? 0, b]),
  conical_shock_max_cone_angle_taylor_maccoll: [0, 1, 2].map((i) => [g[i] ?? 0, m[i] ?? 0]),
  end_wall_reflected_shock_pressure_ratio: [0, 1, 2].map((i) => [g[i] ?? 0, m[i] ?? 0]),
  conical_shock_wave_angle_taylor_maccoll: [
    [1.3, 2.0, 0.15, 0],
    [1.4, 2.5, 0.2, 1],
    [1.6, 3.0, 0.25, 0],
  ],
  oblique_shock_regular_reflection: [
    [1.3, 2.0, 0.6, 0],
    [1.4, 2.5, 0.55, 1],
    [1.6, 3.0, 0.5, 0],
  ],
  vibrational_isentropic_mach: [
    [1.3, 3055, 2000, 500],
    [1.4, 3055, 2000, 800],
    [1.6, 3055, 2000, 1000],
  ],
  vibrational_isentropic_pressure_ratio: [
    [1.3, 3055, 2000, 500],
    [1.4, 3055, 2000, 800],
    [1.6, 3055, 2000, 1000],
  ],
  vibrational_normal_shock: [
    [1.3, 3055, 2.0, 500],
    [1.4, 3055, 2.5, 800],
    [1.6, 3055, 3.0, 1000],
  ],
  vibrational_gamma: [
    [1.3, 3055, 500],
    [1.4, 3055, 800],
    [1.6, 3055, 1000],
  ],
};

await test("Given the Rust bits, when each X28 function runs, then the bits are equal", (): void => {
  for (const [name, rows] of Object.entries(points)) {
    const fn = bindings[name];
    assert.ok(fn, `Missing custom function for ${name}`);
    for (const [i, args] of rows.entries()) {
      const got: number | number[][] = fn(...args);
      const flat: number[] = typeof got === "number" ? [got] : (got[0] ?? []);
      const want = reference.get(`bits:${name}:f64:${String(i)}`);
      assert.ok(want, `no reference for ${name} point ${String(i)}`);
      assert.deepEqual(
        flat.map((value: number): string => BigInt(`0x${toBits(value)}`).toString()),
        want,
        `${name} point ${String(i)}`,
      );
    }
  }
});

await test("Given a result of several numbers, when called, then it is one row", (): void => {
  const row = highSpeed.shock_polar_pressure(1.4, 2.5, 0.8);
  assert.equal(row.length, 1);
  assert.equal(row[0]?.length, 2);
});

await test("Given an invalid input, when a function runs, then the caller gets an Excel error", (): void => {
  assert.throws((): unknown => highSpeed.shock_polar_pressure(0.5, 2, 0.7), /#NUM!/);
  assert.throws(
    (): unknown => highSpeed.end_wall_reflected_shock_pressure_ratio(1.4, 0.5),
    /#NUM!/,
  );
  assert.throws((): unknown => highSpeed.vibrational_normal_shock(1.4, -1, 2, 500), /#NUM!/);
});

await test("Given the C header, when read, then every X28 function has a custom function", async (): Promise<void> => {
  const header = await readFile(
    new URL("../../capi/include/ricemath_fluid_compressible_x28.h", import.meta.url),
    "utf8",
  );
  const names = new Set(
    [...header.matchAll(/^int32_t rm_comp_(\w+?)(?:_f32)?\(/gm)].map(
      (match): string => match[1] ?? "",
    ),
  );
  assert.ok(names.size >= 11);
  const missing = [...names].filter((name): boolean => typeof bindings[name] !== "function");
  assert.deepEqual(missing, []);
});

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/compressible.js";
import { setEngine } from "../src/engine.ts";
import * as np from "../src/nozzle_pipeline.ts";

const path = process.env.RICEMATH_FLUID_COMPRESSIBLE_WASM;
assert.ok(path, "RICEMATH_FLUID_COMPRESSIBLE_WASM must name the wasm module");
setEngine(await load(await readFile(path)));

// The reference files of tests/ are read in place.
const nozzle = (
  await readFile(new URL("../../tests/data/nozzle_reference.tsv", import.meta.url), "utf8")
)
  .split("\n")
  .filter((line): boolean => line !== "" && !line.startsWith("#"))
  .map((line): string[] => line.split("\t"));
const rows = (name: string): number[][] =>
  nozzle.filter((f): boolean => f[0] === name).map((f): number[] => f.slice(1).map(Number));
const refs = await readFile(new URL("../../tests/pipeline/refs.rs", import.meta.url), "utf8");
const cases: number[][] = [];
let inside = false;
for (const raw of refs.split("\n")) {
  const line = raw.trim();
  if (line.includes("const CASES:")) inside = true;
  else if (inside && line.startsWith("[")) {
    cases.push(
      line
        .replace(/^\[|\],?$/g, "")
        .split(",")
        .map((x): number => Number(x.replaceAll("_", ""))),
    );
  } else if (inside && line.startsWith("]")) inside = false;
}

function close(got: number | undefined, want: number | undefined, tol: number): void {
  assert.ok(got !== undefined && want !== undefined);
  assert.ok(
    Math.abs(got - want) <= tol * Math.abs(want),
    `got ${String(got)}, want ${String(want)}`,
  );
}
const names = [
  "weymouth",
  "panhandle_a",
  "panhandle_b",
  "spitzglass_high",
  "oliphant",
  "fritzsche",
  "muller",
  "igt",
];

await test("Given the nozzle reference rows, when the functions run, then they agree with tests/nozzle.rs", (): void => {
  for (const r of rows("critical"))
    close(np.nozzle_critical_pressure_ratio(r[0] ?? 0), r[1], 1e-11);
  for (const r of rows("param"))
    close(np.nozzle_mass_flow_parameter(r[1] ?? 0, r[0] ?? 0), r[2], 1e-11);
  for (const r of rows("cf")) {
    const tol = (r[1] ?? 0) < 1.01 ? 1e-8 : 1e-11;
    close(np.nozzle_thrust_coefficient(r[1] ?? 0, r[2] ?? 0, r[0] ?? 0), r[3], tol);
  }
  for (const r of rows("ratios")) {
    const tol = (r[1] ?? 0) < 1.01 ? 1e-8 : 1e-11;
    const row = np.nozzle_pressure_ratios(r[1] ?? 0, r[0] ?? 0)[0];
    close(row?.[0], r[2], tol);
    close(row?.[1], r[3], tol);
    close(row?.[2], r[4], tol);
  }
});

await test("Given the regime, shock and discharge rows, when the functions run, then they agree with tests/nozzle.rs", (): void => {
  for (const r of rows("regime")) {
    assert.equal(np.nozzle_regime(r[1] ?? 0, r[2] ?? 0, r[0] ?? 0), Math.round(r[3] ?? -1));
  }
});

await test("Given the shock rows, when the function runs, then it agrees with tests/nozzle.rs", (): void => {
  for (const r of rows("shock")) {
    const tol = (r[1] ?? 0) < 1.01 ? 1e-7 : 1e-10;
    const row = np.nozzle_shock_location(r[1] ?? 0, r[2] ?? 0, r[0] ?? 0)[0];
    [3, 4, 5, 6].forEach((k, i): void => {
      close(row?.[i], r[k], tol);
    });
  }
});

await test("Given the discharge rows, when the function runs, then it agrees with tests/nozzle.rs", (): void => {
  for (const r of rows("discharge")) {
    const row = np.nozzle_discharge_mass_flow(
      r[0] ?? 0,
      r[1] ?? 0,
      r[2] ?? 0,
      r[3] ?? 0,
      r[4] ?? 0,
      r[5] ?? 0,
      r[6] ?? 0,
    )[0];
    close(row?.[0], r[7], 1e-11);
    assert.equal(row?.[1], Math.round(r[8] ?? -1));
  }
  close(np.nozzle_thrust(0.001, 1e6, 1.5), 1500, 1e-15);
});

await test("Given the pipeline cases, when flow and the inverses run, then they agree with tests/pipeline.rs", (): void => {
  assert.equal(cases.length, 60);
  for (const r of cases) {
    const [f, sg, t, l, d, p1, p2, z, e, v, want] = r as [
      number,
      number,
      number,
      number,
      number,
      number,
      number,
      number,
      number,
      number,
      number,
    ];
    const name = names[f] ?? "";
    close(np.pipeline_flow(name, sg, t, l, d, p1, p2, z, e, v, 288.7, 101325), want, 1e-12);
    close(
      np.pipeline_inlet_pressure(name, sg, t, l, d, p1, p2, z, e, v, 288.7, 101325, want),
      p1,
      1e-10,
    );
    close(
      np.pipeline_outlet_pressure(name, sg, t, l, d, p1, p2, z, e, v, 288.7, 101325, want),
      p2,
      1e-10,
    );
    close(np.pipeline_length(name, sg, t, l, d, p1, p2, z, e, v, 288.7, 101325, want), l, 1e-10);
    close(np.pipeline_diameter(name, sg, t, l, d, p1, p2, z, e, v, 288.7, 101325, want), d, 1e-10);
  }
  const all =
    np.pipeline_flow_all(0.693, 277.15, 160000, 0.34, 9e6, 2e6, 1, 1, 1e-5, 288.7, 101325)[0] ?? [];
  assert.equal(all.length, 8);
  names.forEach((name, i): void => {
    assert.equal(
      all[i],
      np.pipeline_flow(name, 0.693, 277.15, 160000, 0.34, 9e6, 2e6, 1, 1, 1e-5, 288.7, 101325),
    );
  });
});

await test("Given the compression values, when the functions run, then the results are those of tests/compression.rs", (): void => {
  const n = np.polytropic_exponent(1.4, 0.78);
  close(np.polytropic_efficiency_from_exponent(1.4, n), 0.78, 1e-13);
  const s = np.isentropic_efficiency_from_polytropic(10, 1.4, 0.78);
  close(np.polytropic_efficiency_from_isentropic(10, 1.4, s), 0.78, 1e-12);
  close(np.compression_power(100, 2), 200, 1e-15);
  close(np.compression_power_mass(100, 0.02, 4), 20000, 1e-15);
  assert.ok(np.isothermal_work_compression(1e5, 1e6, 300, 1) > 0);
});

await test("Given invalid input, when a function runs, then the cell gets #NUM! or #VALUE!", (): void => {
  assert.throws((): unknown => np.nozzle_critical_pressure_ratio(1), /#NUM!/);
  assert.throws((): unknown => np.nozzle_shock_location(2, 0.95, 1.4), /#NUM!/);
  assert.throws((): unknown => np.compression_power(0, 1), /#NUM!/);
  assert.throws(
    (): unknown =>
      np.pipeline_flow("weymouth", 0, 277.15, 160000, 0.34, 9e6, 2e6, 1, 1, 1e-5, 288.7, 101325),
    /#NUM!/,
  );
  assert.throws(
    (): unknown =>
      np.pipeline_flow(
        "no_such_formula",
        0.693,
        277.15,
        160000,
        0.34,
        9e6,
        2e6,
        1,
        1,
        1e-5,
        288.7,
        101325,
      ),
    /#VALUE!/,
  );
});

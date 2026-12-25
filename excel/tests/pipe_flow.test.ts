import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/compressible.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.env.RICEMATH_FLUID_COMPRESSIBLE_WASM;
assert.ok(path, "RICEMATH_FLUID_COMPRESSIBLE_WASM must name the wasm module");
setEngine(await load(await readFile(path)));

// The reference rows of tests/pipe_flow/refs.rs, read in place: first ISO, then ADI.
const refs = await readFile(new URL("../../tests/pipe_flow/refs.rs", import.meta.url), "utf8");
const tables: number[][][] = [];
for (const line of refs.split("\n")) {
  if (line.includes("pub(crate) const")) tables.push([]);
  const row = /^\s*\[(.*)\],\s*$/.exec(line);
  const table = tables.at(-1);
  if (row?.[1] !== undefined && table) {
    table.push(row[1].split(",").map((x) => Number(x.replaceAll("_", ""))));
  }
}
const iso = tables[0] ?? [];
const adi = tables[1] ?? [];

function close(got: number | undefined, want: number | undefined, tol: number): void {
  assert.ok(got !== undefined && want !== undefined);
  assert.ok(
    Math.abs(got - want) <= tol * Math.abs(want),
    `got ${String(got)}, want ${String(want)}`,
  );
}

await test("Given the isothermal reference rows, when the functions run, then they agree to 1e-9", (): void => {
  assert.ok(iso.length > 0);
  for (const [p1, g, t, r, f, l, d, p2] of iso as [
    number,
    number,
    number,
    number,
    number,
    number,
    number,
    number,
  ][]) {
    const row = functions.isothermal_mass_flux(p1, p2, t, r, f, l, d)[0];
    close(row?.[0], g, 1e-9);
    assert.equal(row?.[2], 0);
    close(functions.isothermal_outlet_pressure(p1, g, t, r, f, l, d), p2, 1e-9);
    close(functions.isothermal_inlet_pressure(p2, g, t, r, f, l, d), p1, 1e-9);
  }
});

await test("Given the adiabatic reference rows, when the function runs, then it agrees to 1e-8", (): void => {
  assert.ok(adi.length > 0);
  for (const [gamma, m1, n, m2, pr, tr] of adi as [
    number,
    number,
    number,
    number,
    number,
    number,
  ][]) {
    const row = functions.adiabatic_mass_flux(gamma, 3.0e5, 300.0, 3.0e5 * pr, 287.05, n)[0];
    close(row?.[1], m1, 1e-8);
    close(row?.[2], m2, 1e-8);
    close(row?.[3], 300.0 * tr, 1e-9);
    assert.equal(row?.[5], 0);
  }
});

await test("Given edge cases, when called, then the choke, the volume flow and an invalid input behave", (): void => {
  assert.equal(functions.isothermal_choke_pressure_ratio(0), 1);
  assert.equal(functions.adiabatic_mass_flux(1.4, 3e5, 300, 1e3, 287.05, 32)[0]?.[5], 1);
  close(
    functions.volumetric_flow_at_reference(2, 287.05, 101325, 273.15),
    (2 * 287.05 * 273.15) / 101325,
    1e-14,
  );
  assert.throws(
    (): unknown => functions.isothermal_mass_flux(0, 4.5e5, 300, 287.05, 0.02, 100, 0.05),
    /#NUM!.*p1/,
  );
  assert.throws((): unknown => functions.isothermal_choke_pressure_ratio(-1), /#NUM!.*loss/);
});

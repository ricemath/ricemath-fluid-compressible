import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/compressible.js";
import type { Functions } from "../../wasm/js/compressible.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { toBits } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_FLUID_COMPRESSIBLE_WASM;
assert.ok(path, "RICEMATH_FLUID_COMPRESSIBLE_WASM must name the wasm module");
const wasm = await load(await readFile(path));
setEngine(wasm);
setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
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
const cases: [string, number[], number[]][] = [
  ["normal_shock_mach_from_downstream_mach", [1.4, 1], [1.3, 0.7]],
  ["normal_shock_mach_from_total_pressure_ratio", [1.4, 1], [1.3, 0.8]],
  ["oblique_shock_deflection", [1.4, 2, 0.8], [1.3, 3, 1]],
  ["oblique_shock_downstream_mach", [1.4, 2, 0.8], [1.3, 3, 1]],
  ["oblique_shock_max_deflection", [1.4, 1], [1.3, 3]],
  ["oblique_shock_max_deflection_wave_angle", [1.4, 1], [1.3, 3]],
  ["oblique_shock_sonic_wave_angle", [1.4, 1], [1.3, 3]],
  ["oblique_shock_sonic_deflection", [1.4, 1], [1.3, 3]],
  ["oblique_shock_wave_angle", [1.4, 2, 0, 0], [1.3, 3, 0.1, 1]],
  ["prandtl_meyer_angle", [1.4, 1], [1.3, 3]],
  ["prandtl_meyer_max_angle", [1.4], [1.3]],
  ["prandtl_meyer_mach", [1.4, 0], [1.3, 0.5]],
  ["expansion_fan_mach", [1.4, 1, 0], [1.3, 3, 0.1]],
  ["mach_angle", [1], [3]],
  ["rayleigh_pressure_ratio", [1.4, 0], [1.3, 3]],
  ["rayleigh_temperature_ratio", [1.4, 0], [1.3, 3]],
  ["rayleigh_density_ratio", [1.4, 1], [1.3, 3]],
  ["rayleigh_velocity_ratio", [1.4, 0], [1.3, 3]],
  ["rayleigh_total_temperature_ratio", [1.4, 0], [1.3, 3]],
  ["rayleigh_total_pressure_ratio", [1.4, 0], [1.3, 3]],
  ["rayleigh_mach_from_total_temperature_ratio", [1.4, 0, 0], [1.3, 0.8, 1]],
  ["rayleigh_mach_from_total_pressure_ratio", [1.4, 1.1, 0], [1.3, 2, 1]],
  ["rayleigh_mach_from_pressure_ratio", [1.4, 2.4], [1.3, 0.5]],
];

for (const [name, ...inputs] of cases) {
  await test(`Given ${name}, when called with two valid inputs, then wrapper bits match`, (): void => {
    const fn = bindings[name];
    assert.ok(fn, name);
    const camel = name.replace(/_([a-z])/g, (_, letter: string): string => letter.toUpperCase());
    const member = wasm.f64[camel as keyof Omit<Functions, "call">].bind(wasm.f64) as (
      ...args: number[]
    ) => number;
    for (const args of inputs) assert.equal(toBits(fn(...args)), toBits(member(...args)), name);
  });
}

await test("Given invalid input in each module, when called, then Excel NUM errors result", (): void => {
  for (const [name, args] of [
    ["normal_shock_mach_from_downstream_mach", [1.4, 0]],
    ["oblique_shock_deflection", [1.4, 2, 0]],
    ["oblique_shock_wave_angle", [1.4, 2, 1, 0]],
    ["prandtl_meyer_mach", [1.4, -1]],
    ["rayleigh_density_ratio", [1.4, 0]],
    ["rayleigh_mach_from_pressure_ratio", [1.4, 0]],
  ] satisfies [string, number[]][]) {
    const fn = bindings[name];
    assert.ok(fn, name);
    assert.throws((): number => fn(...args), /#NUM!/, name);
  }
});

await test("Given invalid branch numbers, when called, then Excel VALUE errors result", (): void => {
  for (const name of [
    "oblique_shock_wave_angle",
    "rayleigh_mach_from_total_temperature_ratio",
    "rayleigh_mach_from_total_pressure_ratio",
  ]) {
    const fn = bindings[name];
    assert.ok(fn, name);
    for (const branch of [-1, 2, 0.5, NaN, Infinity]) {
      const args = name === "oblique_shock_wave_angle" ? [1.4, 2, 0] : [1.4, 1];
      assert.throws((): number => fn(...args, branch), /#VALUE!.*branch/, name);
    }
  }
});

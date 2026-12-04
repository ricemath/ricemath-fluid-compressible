import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { CompressibleError, load, STATUS } from "../../wasm/js/compressible.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("Given no engine, when engine is read, then it throws", (): void => {
  assert.throws((): unknown => engine(), /engine.*set/i);
});

const path = process.env.RICEMATH_FLUID_COMPRESSIBLE_WASM;
assert.ok(path, "RICEMATH_FLUID_COMPRESSIBLE_WASM must name the wasm module");
const wasm = await load(await readFile(path));
setEngine(wasm);

await test("Given wasm, when four custom functions run, then f64 bits match", (): void => {
  const pairs = [
    [functions.isentropic_temperature_ratio, wasm.f64.isentropicTemperatureRatio.bind(wasm.f64)],
    [functions.isentropic_pressure_ratio, wasm.f64.isentropicPressureRatio.bind(wasm.f64)],
    [functions.isentropic_density_ratio, wasm.f64.isentropicDensityRatio.bind(wasm.f64)],
    [functions.isentropic_area_ratio, wasm.f64.isentropicAreaRatio.bind(wasm.f64)],
  ] as const;
  for (const [excel, direct] of pairs) {
    for (const gamma of [1 + 2 ** -20, 1.4, 5 / 3]) {
      for (const mach of [2 ** -20, 0.5, 1, 1 + 2 ** -20, 2, 10]) {
        assert.ok(Object.is(excel(gamma, mach), direct(gamma, mach)));
      }
    }
  }
  for (const fn of pairs.slice(0, 3)) assert.equal(fn[0](1.4, 0), fn[1](1.4, 0));
  assert.equal(engine(), wasm);
});

await test("Given invalid inputs or overflow, when called, then NUM names the input", (): void => {
  assert.throws((): number => functions.isentropic_temperature_ratio(1, 2), /#NUM!.*gamma/);
  assert.throws((): number => functions.isentropic_area_ratio(1.4, 0), /#NUM!.*mach/);
  assert.throws((): number => functions.isentropic_density_ratio(1.4, NaN), /#NUM!.*mach/);
  assert.throws((): number => functions.isentropic_pressure_ratio(1.4, 1e200), /#NUM!/);
});

await test("Given other failures, when called, then VALUE or the original exception escapes", (): void => {
  for (const status of [STATUS.NO_CONVERGENCE, STATUS.BAD_CALL, STATUS.PANIC]) {
    assert.throws(
      (): never =>
        call((): never => {
          throw new CompressibleError(status, "failure", "gamma", "reason");
        }),
      /#VALUE!.*gamma.*reason/,
    );
  }
  const original = new Error("original");
  assert.throws(
    (): never =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  assert.equal(
    call((): number => 42),
    42,
  );
});

await test("Given an Excel error factory, when called, then its error is thrown", (): void => {
  setErrorFactory((code, message): Error => new Error(`Excel ${code}: ${message}`));
  try {
    assert.throws((): number => functions.isentropic_area_ratio(1.4, 0), /Excel #NUM!:.*mach/);
  } finally {
    setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  }
});

await test("Given an Office error object, when mapped, then its identity is preserved", (): void => {
  const officeError = { code: "#NUM!", message: "invalid mach" };
  setErrorFactory((): typeof officeError => officeError);
  try {
    assert.throws(
      (): number => functions.isentropic_area_ratio(1.4, 0),
      (error: unknown): boolean => error === officeError,
    );
  } finally {
    setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  }
});

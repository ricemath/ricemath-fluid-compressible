import { load } from "../../wasm/js/compressible.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as highSpeed from "./high_speed.ts";
import * as nozzlePipeline from "./nozzle_pipeline.ts";
import * as uncertain from "./uncertain.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(
    id: string,
    fn: (...args: never[]) => number | number[][] | (number | string)[][],
  ): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const registrations = Object.fromEntries(
  Object.entries({ ...functions, ...highSpeed, ...nozzlePipeline, ...uncertain }).map(([name, fn]) => [
    name.toUpperCase(),
    fn,
  ]),
);

export async function register(): Promise<void> {
  const response = await fetch(new URL("ricemath_fluid_compressible_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Cannot load wasm: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
}

if (typeof Office !== "undefined") Office.onReady(register);

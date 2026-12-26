import { CompressibleError, STATUS } from "../../wasm/js/compressible.js";
import type { Compressible } from "../../wasm/js/compressible.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;

let currentEngine: Compressible | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Compressible): void {
  currentEngine = value;
}

export function engine(): Compressible {
  if (!currentEngine) throw new Error("Engine must be set with setEngine before use");
  return currentEngine;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof CompressibleError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}

/** The cell value of an unavailable output: the host error #N/A (a cell can hold an error object). */
export function noValue(): number | string {
  return errorFactory("#N/A", "unavailable") as number | string;
}

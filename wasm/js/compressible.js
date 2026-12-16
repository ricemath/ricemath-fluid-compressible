/** Stable status codes returned by the module. */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NO_CONVERGENCE: 3,
  NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100,
});

/** An ABI error or a rejected JavaScript call. */
export class CompressibleError extends Error {
  /** @override */
  name = "CompressibleError";
  /**
   * @param {number} status Numeric status code.
   * @param {string} code Status text from the module.
   * @param {string} [input] Invalid input name.
   * @param {string} [reason] Explanation of the failure.
   */
  constructor(status, code, input = "", reason = "") {
    const detail = [input, reason].filter(Boolean).join(": ");
    super(`${code} (status ${status})${detail ? `: ${detail}` : ""}`);
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/** @typedef {"subsonic" | "supersonic" | "weak" | "strong" | 0 | 1} Branch */
/** @typedef {{call: (name: string, args: number[], branch?: Branch) => number} & Record<string, (...args: any[]) => number>} Functions */
/**
 * @typedef {object} ModuleExports
 * @property {WebAssembly.Memory} memory
 * @property {(functionNumber: number, branch: number, count: number, a0: number, a1: number, a2: number) => number} rm_comp_wasm_call
 * @property {(functionNumber: number, branch: number, count: number, a0: number, a1: number, a2: number) => number} rm_comp_wasm_call_f32
 * @property {() => number} rm_comp_wasm_result
 * @property {() => number} rm_comp_wasm_error_ptr
 * @property {() => number} rm_comp_wasm_function_count
 * @property {(index: number) => number} rm_comp_wasm_function_name
 * @property {(index: number) => number} rm_comp_wasm_function_arity
 * @property {(index: number) => number} rm_comp_wasm_function_branch
 * @property {(status: number) => number} rm_comp_wasm_status_name
 * @property {() => number} rm_comp_wasm_version
 * @property {(functionNumber: number, branch: number, count: number, a0: number, a1: number, a2: number, a3: number) => number} rm_comp_wasm_x28_call
 * @property {(functionNumber: number, branch: number, count: number, a0: number, a1: number, a2: number, a3: number) => number} rm_comp_wasm_x28_call_f32
 * @property {(index: number) => number} rm_comp_wasm_x28_result
 * @property {() => number} rm_comp_wasm_x28_error_ptr
 */

/** File name of the module that the npm package holds next to this file. */
const PACKAGED_MODULE = "compressible.wasm";

/**
 * Read the bytes of the packaged module: the file system in Node, fetch in a browser.
 * @returns {Promise<BufferSource>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_MODULE, import.meta.url);
  if (url.protocol === "file:") {
    // Module names in variables: a browser bundle and the type check need no Node types.
    const fsName = "node:fs/promises";
    const urlName = "node:url";
    const { readFile } = /** @type {{readFile: (path: string) => Promise<Uint8Array<ArrayBuffer>>}} */ (await import(fsName));
    const { fileURLToPath } = /** @type {{fileURLToPath: (url: URL) => string}} */ (await import(urlName));
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate bytes or a compiled module with no imports. With no argument, load the module
 * file that the npm package holds next to this file.
 * @param {BufferSource | WebAssembly.Module} [source] Module bytes or a compiled module.
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: Functions, f32: Functions, highSpeed: {readonly f64: object, readonly f32: object}}>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const instance = source instanceof WebAssembly.Module
    ? await WebAssembly.instantiate(source, {})
    : (await WebAssembly.instantiate(source, {})).instance;
  const abi = /** @type {ModuleExports} */ (/** @type {unknown} */ (instance.exports));
  const decoder = new TextDecoder();
  /** @param {number} pointer @param {number} [limit] */
  function text(pointer, limit) {
    const bytes = new Uint8Array(abi.memory.buffer, pointer, limit);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  }
  const functionNames = Object.freeze(Array.from(
    { length: abi.rm_comp_wasm_function_count() },
    (_, index) => text(abi.rm_comp_wasm_function_name(index)),
  ));
  const metadata = new Map(functionNames.map((name, index) => [name, {
    index, arity: abi.rm_comp_wasm_function_arity(index),
    kind: abi.rm_comp_wasm_function_branch(index),
  }]));
  /** @param {string} reason @returns {never} */
  function badCall(reason) {
    throw new CompressibleError(STATUS.BAD_CALL,
      text(abi.rm_comp_wasm_status_name(STATUS.BAD_CALL)), "", reason);
  }
  /** @param {ModuleExports["rm_comp_wasm_call"]} invoke @returns {Functions} */
  function functions(invoke) {
    /** @type {Functions} */
    const result = {
      call(name, args, branch) {
        const shape = metadata.get(name);
        if (!shape) badCall("unknown function name");
        if (!Array.isArray(args) || args.length !== shape.arity) badCall("wrong argument count");
        for (let i = 0; i < args.length; i++) {
          if (typeof args[i] !== "number") badCall("arguments must be numbers");
        }
        let code = 0;
        if (shape.kind !== 0) {
          if (branch === 0 || branch === "subsonic" || branch === "weak") code = 0;
          else if (branch === 1 || branch === "supersonic" || branch === "strong") code = 1;
          else badCall("an explicit valid branch is required");
        } else if (branch !== undefined) badCall("function has no branch");
        const status = invoke(shape.index, code, args.length, args[0] ?? 0, args[1] ?? 0, args[2] ?? 0);
        if (status === STATUS.OK) return abi.rm_comp_wasm_result();
        const pointer = abi.rm_comp_wasm_error_ptr();
        const record = new DataView(abi.memory.buffer);
        const errorStatus = record.getInt32(pointer, true);
        const input = text(pointer + 4, 28);
        const reason = text(pointer + 32, 96);
        throw new CompressibleError(errorStatus,
          text(abi.rm_comp_wasm_status_name(errorStatus)), input, reason);
      },
    };
    for (const name of functionNames) {
      // Every function name was inserted into metadata above; the map is unchanged.
      const { arity, kind } = /** @type {NonNullable<ReturnType<typeof metadata.get>>} */ (metadata.get(name));
      const camelCase = name.replace(/_([a-z])/g, (_, letter) => letter.toUpperCase());
      result[camelCase] = (...values) => result.call(
        name, kind === 0 ? values : values.slice(0, -1), kind === 0 ? undefined : values[values.length - 1],
      );
      // Arity is module metadata; missing branch arguments must never become defaults.
      Object.defineProperty(result[camelCase], "length", { value: arity + (kind === 0 ? 0 : 1) });
    }
    return result;
  }
  /**
   * Conical shocks, shock polars, reflected shocks and the vibrating gas. The place in the list is
   * the function number; each entry is name, argument count, result keys, has a shock branch.
   * @type {[string, number, string?, boolean?][]}
   */
  const highSpeedShapes = [
    ["conicalShockFlowTaylorMaccoll", 3, "coneAngle surfaceMach surfacePressureRatio"],
    ["conicalShockMaxConeAngleTaylorMaccoll", 2],
    ["conicalShockWaveAngleTaylorMaccoll", 3, "", true],
    ["shockPolarVelocity", 3, "u v"],
    ["shockPolarPressure", 3, "deflection pressureRatio"],
    ["obliqueShockRegularReflection", 3,
      "deflection intermediateMach reflectedWaveAngle wallAngle downstreamMach pressureRatio", true],
    ["endWallReflectedShockPressureRatio", 2],
    ["vibrationalGamma", 3],
    ["vibrationalIsentropicMach", 4],
    ["vibrationalIsentropicPressureRatio", 4],
    ["vibrationalNormalShock", 4, "pressureRatio densityRatio temperatureRatio"],
  ];
  /** @param {ModuleExports["rm_comp_wasm_x28_call"]} invoke @returns {any} */
  function highSpeed(invoke) {
    return Object.freeze(Object.fromEntries(highSpeedShapes.map(([name, arity, keys, branched], number) => [
      name, (/** @type {any[]} */ ...values) => {
        if (values.length !== arity + (branched ? 1 : 0)) badCall("wrong argument count");
        const branch = branched ? values.pop() : 0;
        if (![0, 1, "weak", "strong"].includes(branch)) badCall("an explicit valid branch is required");
        if (values.some((value) => typeof value !== "number")) badCall("arguments must be numbers");
        const [a0 = 0, a1 = 0, a2 = 0, a3 = 0] = values;
        const code = branch === 1 || branch === "strong" ? 1 : 0;
        if (invoke(number, code, arity, a0, a1, a2, a3) !== STATUS.OK) {
          const pointer = abi.rm_comp_wasm_x28_error_ptr();
          const status = new DataView(abi.memory.buffer).getInt32(pointer, true);
          throw new CompressibleError(status,
            text(abi.rm_comp_wasm_status_name(status)), text(pointer + 4, 28), text(pointer + 32, 96));
        }
        if (!keys) return abi.rm_comp_wasm_x28_result(0);
        return Object.fromEntries(keys.split(" ").map((key, i) => [key, abi.rm_comp_wasm_x28_result(i)]));
      },
    ])));
  }
  return {
    version: text(abi.rm_comp_wasm_version()), exports: instance.exports, functionNames,
    f64: functions(abi.rm_comp_wasm_call), f32: functions(abi.rm_comp_wasm_call_f32),
    highSpeed: Object.freeze({
      f64: highSpeed(abi.rm_comp_wasm_x28_call), f32: highSpeed(abi.rm_comp_wasm_x28_call_f32),
    }),
  };
}

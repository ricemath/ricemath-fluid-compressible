// @generated number-form regions: tools/wasm/gen_number_forms.py; other code is maintained by hand.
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
/** @typedef {import("./compressible.js").MeasuredInput} MeasuredInput */
/** @typedef {import("./compressible.js").Measured} Measured */
/** @typedef {{call: (name: string, args: (number | MeasuredInput)[], branch?: Branch) => number | Measured} & Record<string, (...args: any[]) => number | Measured>} Functions */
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
 * @property {(single: number, functionNumber: number, branch: number, count: number, a0: number, a1: number, a2: number, a3: number) => number} rm_comp_wasm_x28_call
 * @property {(index: number) => number} rm_comp_wasm_x28_result
 * @property {(single: number, functionNumber: number, count: number, a0: number, a1: number, a2: number, a3: number, a4: number, a5: number, a6: number) => number} rm_comp_wasm_pipe_call
 * @property {(single: number, functionNumber: number, count: number, a0: number, a1: number, a2: number, a3: number, a4: number, a5: number, a6: number) => number} rm_comp_wasm_np_call
 * @property {(single: number, formula: number, op: number, ...a: number[]) => number} rm_comp_wasm_pipeline_call
 * @property {() => number} rm_comp_wasm_u_input_ptr
 * @property {() => number} rm_comp_wasm_u_output_ptr
 * @property {() => number} rm_comp_wasm_u_error_ptr
 * @property {(status: number) => number} rm_comp_wasm_u_status_name
 * @property {(functionNumber: number) => number} rm_comp_wasm_u_arg_names
 * @property {(functionNumber: number, branch: number, count: number) => number} rm_comp_wasm_u_call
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
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: Functions, f32: Functions, highSpeed: {readonly f64: object, readonly f32: object}, pipeFlow: {readonly f64: object, readonly f32: object}, nozzle: {readonly f64: any, readonly f32: any}, compression: {readonly f64: any, readonly f32: any}, pipeline: {readonly f64: any, readonly f32: any}}>}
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
  /** Throws the error record of the last call. @returns {never} */
  function fail() {
    const pointer = abi.rm_comp_wasm_error_ptr();
    const status = new DataView(abi.memory.buffer).getInt32(pointer, true);
    throw new CompressibleError(status,
      text(abi.rm_comp_wasm_status_name(status)), text(pointer + 4, 28), text(pointer + 32, 96));
  }
  /** @param {number} kind @param {Branch | undefined} branch @returns {number} */
  function branchCode(kind, branch) {
    if (kind !== 0) {
      if (branch === 0 || branch === "subsonic" || branch === "weak") return 0;
      if (branch === 1 || branch === "supersonic" || branch === "strong") return 1;
      badCall("an explicit valid branch is required");
    } else if (branch !== undefined) badCall("function has no branch");
    return 0;
  }
  /** @param {number} index @returns {string[]} */
  function argumentNames(index) {
    return text(abi.rm_comp_wasm_u_arg_names(index)).split(" ");
  }
  /**
   * A call with measured inputs. Plain numbers are exact; records `{ value, stdDev }` are independent.
   * Reached only when the plain path finds an argument that is not a number.
   * @param {string} name @param {{index: number, arity: number, kind: number}} shape
   * @param {any[]} args @param {Branch | undefined} branch @param {boolean} single
   */
  function measuredCall(name, shape, args, branch, single) {
    const names = argumentNames(shape.index);
    const input = new Float64Array(abi.memory.buffer, abi.rm_comp_wasm_u_input_ptr(), 6);
    args.forEach((arg, i) => {
      if (typeof arg === "number") { input[i] = arg; input[3 + i] = 0; return; }
      const label = names[i] ?? String(i);
      if (arg !== null && typeof arg === "object" && (arg.isUncertain === true || arg.constructor?.name === "Uncertain")) {
        badCall(`${label}: a RiceMath Uncertain object is rejected because it would lose the correlation between inputs; `
          + "pass { value, stdDev } records for independent inputs, or apply the gradient and the correlation matrix yourself");
      }
      const proto = arg === null || typeof arg !== "object" ? undefined : Object.getPrototypeOf(arg);
      const keys = proto === Object.prototype || proto === null ? Object.keys(arg).sort().join() : "";
      if (keys !== "stdDev,value" || typeof arg.value !== "number" || typeof arg.stdDev !== "number") {
        badCall(typeof arg === "object" && keys ? `${label}: a record needs the numbers value and stdDev` : "arguments must be numbers or { value, stdDev } records");
      }
      input[i] = arg.value; input[3 + i] = arg.stdDev;
    });
    const code = branchCode(shape.kind, branch);
    if (single) badCall("measured inputs are computed in f64 only");
    const status = abi.rm_comp_wasm_u_call(shape.index, code, args.length);
    if (status !== STATUS.OK) {
      const pointer = abi.rm_comp_wasm_u_error_ptr();
      const kind = status & 255;
      const label = names[(status >> 8) - 1] ?? "";
      const reason = text(pointer + 32, 96);
      throw new CompressibleError(status, text(abi.rm_comp_wasm_u_status_name(status)),
        kind === 7 ? `stdDev of ${label}` : (text(pointer + 4, 28) || label),
        kind === 7 ? "stdDev must be finite and not negative" : reason);
    }
    const out = new Float64Array(abi.memory.buffer, abi.rm_comp_wasm_u_output_ptr(), 7);
    const note = out[5];
    /** @type {import("./compressible.js").MeasuredWarning[]} */
    const warnings = [];
    if (note !== 0) {
      warnings.push({ kind: "near_limit", input: names[(note >> 8) - 1] ?? "" });
      console.warn(`${name}: near_limit: ${warnings[0].input} is within two standard deviations of a limit`);
    }
    return { value: out[0], stdDev: out[1], gradient: Array.from(out.subarray(2, 2 + args.length)), warnings, unavailable: {} };
  }
  /** @param {ModuleExports["rm_comp_wasm_call"]} invoke @param {boolean} [single] @returns {Functions} */
  function functions(invoke, single = false) {
    /** @type {Functions} */
    const result = {
      call(name, args, branch) {
        const shape = metadata.get(name);
        if (!shape) badCall("unknown function name");
        if (!Array.isArray(args) || args.length !== shape.arity) badCall("wrong argument count");
        for (let i = 0; i < args.length; i++) {
          if (typeof args[i] !== "number") return measuredCall(name, shape, args, branch, single);
        }
        // The loop above routes every non-number to measuredCall before this plain call.
        const numbers = /** @type {number[]} */ (args);
        const code = branchCode(shape.kind, branch);
        const status = invoke(shape.index, code, args.length, numbers[0] ?? 0, numbers[1] ?? 0, numbers[2] ?? 0);
        if (status === STATUS.OK) return abi.rm_comp_wasm_result();
        fail();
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
  // Name, argument count, result keys, has a shock branch; the place is the function number.
  /** @type {[string, number, string?, boolean?][]} */
  const highSpeedShapes = [
    ["conicalShockFlowTaylorMaccoll", 3, "coneAngle surfaceMach surfacePressureRatio"],
    ["conicalShockMaxConeAngleTaylorMaccoll", 2], ["conicalShockWaveAngleTaylorMaccoll", 3, "", true],
    ["shockPolarVelocity", 3, "u v"], ["shockPolarPressure", 3, "deflection pressureRatio"],
    ["obliqueShockRegularReflection", 3,
      "deflection intermediateMach reflectedWaveAngle wallAngle downstreamMach pressureRatio", true],
    ["endWallReflectedShockPressureRatio", 2], ["vibrationalGamma", 3],
    ["vibrationalIsentropicMach", 4], ["vibrationalIsentropicPressureRatio", 4],
    ["vibrationalNormalShock", 4, "pressureRatio densityRatio temperatureRatio"],
  ];
  /** @param {number} single @returns {any} */
  function highSpeed(single) {
    return Object.freeze(Object.fromEntries(highSpeedShapes.map(([name, arity, keys, branched], number) => [
      name, (/** @type {any[]} */ ...values) => {
        if (values.length !== arity + (branched ? 1 : 0)) badCall("wrong argument count");
        const branch = branched ? values.pop() : 0;
        if (![0, 1, "weak", "strong"].includes(branch)) badCall("an explicit valid branch is required");
        if (values.some((value) => typeof value !== "number")) badCall("arguments must be numbers");
        const [a0 = 0, a1 = 0, a2 = 0, a3 = 0] = values;
        const code = branch === 1 || branch === "strong" ? 1 : 0;
        if (abi.rm_comp_wasm_x28_call(single, number, code, arity, a0, a1, a2, a3) !== STATUS.OK) fail();
        if (!keys) return abi.rm_comp_wasm_x28_result(0);
        return Object.fromEntries(keys.split(" ").map((key, i) => [key, abi.rm_comp_wasm_x28_result(i)]));
      },
    ])));
  }
  // Name, argument count, result keys; the place is the function number of rm_comp_wasm_pipe_call.
  /** @type {[string, number, string?][]} */
  const pipeFlowShapes = [
    ["isothermalChokePressureRatio", 1], ["isothermalMassFlux", 7, "massFlux outletPressure choked"],
    ["isothermalOutletPressure", 7], ["isothermalInletPressure", 7],
    ["adiabaticMassFlux", 6, "massFlux mach1 mach2 temperature2 outletPressure choked"],
    ["volumetricFlowAtReference", 4],
  ];
  /** @param {number} single @returns {any} */
  function pipeFlow(single) {
    return Object.freeze(Object.fromEntries(pipeFlowShapes.map(([name, arity, keys], number) => [
      name, (/** @type {any[]} */ ...values) => {
        if (values.length !== arity) badCall("wrong argument count");
        if (values.some((value) => typeof value !== "number")) badCall("arguments must be numbers");
        const a = Array.from({ length: 7 }, (_, i) => values[i] ?? 0);
        if (abi.rm_comp_wasm_pipe_call(single, number, arity, a[0], a[1], a[2], a[3], a[4], a[5], a[6]) !== STATUS.OK) fail();
        if (!keys) return abi.rm_comp_wasm_x28_result(0);
        return Object.fromEntries(keys.split(" ").map((key, i) => [
          key, key === "choked" ? abi.rm_comp_wasm_x28_result(i) !== 0 : abi.rm_comp_wasm_x28_result(i)]));
      },
    ])));
  }
  // Name, argument count, result keys; the place is the function number of rm_comp_wasm_np_call.
  /** @type {[string, number, string?][]} */
  const nozzleShapes = [
    ["massFlowParameter", 2], ["chokedFlowParameter", 1], ["massFlow", 6], ["chokedMassFlow", 5],
    ["throatAreaForMassFlow", 5], ["criticalPressureRatio", 1], ["dischargeMassFlow", 7, "massFlow choked"],
    ["pressureRatios", 2, "r1 r2 r3"], ["regime", 3, "regime"],
    ["shockLocation", 3, "shockMach shockAreaRatio exitMach totalPressureRatio"],
    ["thrustCoefficient", 3], ["thrust", 3], ["characteristicVelocity", 3], ["specificImpulse", 2],
    ["isothermalWorkCompression", 4], ["isentropicWorkCompression", 6], ["isentropicTRiseCompression", 5],
    ["polytropicExponent", 2], ["polytropicEfficiencyFromExponent", 2],
    ["isentropicEfficiencyFromPolytropic", 3], ["polytropicEfficiencyFromIsentropic", 3],
    ["compressionPower", 2], ["compressionPowerMass", 3],
  ];
  const regimeNames = ["subsonic", "shockInside", "overexpanded", "design", "underexpanded"];
  /** @param {number} single @param {number} from @param {number} to @returns {any} */
  function nozzleGroup(single, from, to) {
    return Object.freeze(Object.fromEntries(nozzleShapes.slice(from, to).map(([name, arity, keys], i) => [
      name, (/** @type {any[]} */ ...values) => {
        if (values.length !== arity) badCall("wrong argument count");
        if (values.some((value) => typeof value !== "number")) badCall("arguments must be numbers");
        const a = Array.from({ length: 7 }, (_, k) => values[k] ?? 0);
        if (abi.rm_comp_wasm_np_call(single, from + i, arity, a[0], a[1], a[2], a[3], a[4], a[5], a[6]) !== STATUS.OK) fail();
        if (!keys) return abi.rm_comp_wasm_x28_result(0);
        if (keys === "regime") return regimeNames[abi.rm_comp_wasm_x28_result(0)];
        return Object.fromEntries(keys.split(" ").map((key, k) => [
          key, key === "choked" ? abi.rm_comp_wasm_x28_result(k) !== 0 : abi.rm_comp_wasm_x28_result(k)]));
      },
    ])));
  }
  const pipelineNames = ["weymouth", "panhandleA", "panhandleB", "spitzglassHigh", "oliphant", "fritzsche", "muller", "igt"];
  const pipelineFields = ["sg", "tAvg", "length", "diameter", "p1", "p2"];
  const pipelineOptional = [["zAvg", 1], ["efficiency", 1], ["viscosity", 1e-5], ["tStd", 288.7], ["pStd", 101325]];
  /** @param {number} single @param {number} op @param {string} formula @param {any} input @param {number} q */
  function pipelineRun(single, op, formula, input, q) {
    const number = pipelineNames.indexOf(formula);
    if (number < 0) badCall("unknown formula");
    if (typeof input !== "object" || input === null) badCall("the input must be an object");
    const a = [...pipelineFields.map((key) => input[key]), ...pipelineOptional.map(([key, value]) => input[/** @type {string} */ (key)] ?? value), q];
    if (a.some((value) => typeof value !== "number")) badCall("arguments must be numbers");
    if (abi.rm_comp_wasm_pipeline_call(single, number, op, ...a) !== STATUS.OK) fail();
    return abi.rm_comp_wasm_x28_result(0);
  }
  /** @param {number} single @returns {any} */
  function pipeline(single) {
    /** @type {(op: number) => (formula: string, input: any, q?: number) => number} */
    const inverse = (op) => (formula, input, q) => {
      if (typeof q !== "number") badCall("the flow must be a number");
      return pipelineRun(single, op, formula, input, q);
    };
    return Object.freeze({
      formulas: Object.freeze([...pipelineNames]),
      flow: (/** @type {string} */ formula, /** @type {any} */ input) => pipelineRun(single, 0, formula, input, 0),
      flowAll: (/** @type {any} */ input) => Object.fromEntries(pipelineNames.map((name) => [name, pipelineRun(single, 0, name, input, 0)])),
      inletPressure: inverse(1), outletPressure: inverse(2), length: inverse(3), diameter: inverse(4),
    });
  }
  return numberForms({
    version: text(abi.rm_comp_wasm_version()), exports: instance.exports, functionNames,
    f64: functions(abi.rm_comp_wasm_call), f32: functions(abi.rm_comp_wasm_call_f32, true),
    highSpeed: Object.freeze({ f64: highSpeed(0), f32: highSpeed(1) }),
    pipeFlow: Object.freeze({ f64: pipeFlow(0), f32: pipeFlow(1) }),
    nozzle: Object.freeze({ f64: nozzleGroup(0, 0, 14), f32: nozzleGroup(1, 0, 14) }),
    compression: Object.freeze({ f64: nozzleGroup(0, 14, 23), f32: nozzleGroup(1, 14, 23) }),
    pipeline: Object.freeze({ f64: pipeline(0), f32: pipeline(1) }),
  });
}

/** @param {string} reason @returns {never} */
function numberError(reason) {
  throw new CompressibleError(STATUS.BAD_CALL, "bad_call", "", reason);
}
/** @param {bigint} num @param {bigint} den @returns {{num: bigint, den: bigint}} */
function reduced(num, den) {
  if (den === 0n) numberError("denominator must not be zero");
  if (den < 0n) { num = -num; den = -den; }
  let a = num < 0n ? -num : num;
  let b = den;
  while (b !== 0n) { const remainder = a % b; a = b; b = remainder; }
  return { num: num / a, den: den / a };
}
/** @param {any} value @returns {{num: bigint, den: bigint}} */
function ratioInput(value) {
  const parts = typeof value === "bigint" ? { num: value, den: 1n } : value;
  if (parts === null || typeof parts !== "object"
      || typeof parts.num !== "bigint" || typeof parts.den !== "bigint") {
    numberError("a ratio input must be a bigint or { num, den } with bigint parts");
  }
  for (const part of [parts.num, parts.den]) {
    if (part < -(1n << 63n) || part >= (1n << 63n)) numberError("ratio parts must fit a signed 64-bit integer");
  }
  return reduced(parts.num, parts.den);
}
/** @param {string} op @param {{num: bigint, den: bigint}} a @param {{num: bigint, den: bigint}} b */
function rationalOp(op, a, b) {
  if (op === "mul") return reduced(a.num * b.num, a.den * b.den);
  if (op === "div") return reduced(a.num * b.den, a.den * b.num);
  return reduced(a.num * b.den + (op === "sub" ? -b.num : b.num) * a.den, a.den * b.den);
}
/** @param {{num: bigint, den: bigint}} value @param {boolean} strict @returns {number} */
function ratioNumber(value, strict) {
  const num = Number(value.num), den = Number(value.den);
  if (strict && (BigInt(num) !== value.num || BigInt(den) !== value.den)) {
    numberError("ratio parts cannot be converted to numbers without losing an integer");
  }
  return num / den;
}
/** Round numeric leaves; branch names, flags and formula names stay as given.
 * @param {any} value @returns {any}
 */
function singleValue(value) {
  if (typeof value === "number") return Math.fround(value);
  if (value && typeof value === "object") {
    return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, singleValue(item)]));
  }
  return value;
}
/** Add table-defined forms to copies of the current precision groups.
 * @param {any} api @returns {any}
 */
function numberForms(api) {
  for (const group of ["", "highSpeed", "pipeFlow", "nozzle", "compression", "pipeline"]) {
    const base = group ? api[group] : api;
    const result = { f64: { ...base.f64 }, f32: { ...base.f32 } };
    for (const [where, name, arity, indices, ratio, exact] of NUMBER_FORMS) {
      if (where !== group) continue;
      const f32 = (.../** @type {any[]} */ args) => {
        if (args.length !== arity) numberError("wrong argument count");
        return singleValue(base.f32[name](...args.map(singleValue)));
      };
      const ratioCall = (.../** @type {any[]} */ args) => {
        if (args.length !== arity) numberError("wrong argument count");
        const pairs = indices.map((i) => ratioInput(args[i]));
        const numbers = [...args];
        indices.forEach((i, j) => { numbers[i] = ratioNumber(pairs[j], !exact); });
        // The existing binding checks the physical domain, including for exact operations.
        const rounded = base.f64[name](...numbers);
        return exact ? exact(pairs) : rounded;
      };
      for (const precision of [result.f64, result.f32]) {
        precision[name + "F32"] = f32;
        if (ratio !== "-") precision[name + "Ratio"] = ratioCall;
      }
    }
    if (group) api[group] = Object.freeze({ f64: Object.freeze(result.f64), f32: Object.freeze(result.f32) });
    else { api.f64 = result.f64; api.f32 = result.f32; }
  }
  return api;
}

// @generated number forms metadata
/** @type {[string, string, number, number[], string, ((a: any[]) => any) | null][]} */
const NUMBER_FORMS = [
  ["", "fannoTemperatureRatio", 2, [0, 1], "rounded", null],
  ["", "fannoPressureRatio", 2, [0, 1], "rounded", null],
  ["", "fannoDensityRatio", 2, [0, 1], "rounded", null],
  ["", "fannoVelocityRatio", 2, [0, 1], "rounded", null],
  ["", "fannoTotalPressureRatio", 2, [0, 1], "rounded", null],
  ["", "fannoFrictionParameter", 2, [0, 1], "rounded", null],
  ["", "fannoMachFromFrictionParameter", 3, [0, 1], "rounded", null],
  ["", "fannoMachFromTotalPressureRatio", 3, [0, 1], "rounded", null],
  ["", "fannoMachFromTemperatureRatio", 2, [0, 1], "rounded", null],
  ["", "fannoMachFromPressureRatio", 2, [0, 1], "rounded", null],
  ["", "isentropicTemperatureRatio", 2, [0, 1], "rounded", null],
  ["", "isentropicPressureRatio", 2, [0, 1], "rounded", null],
  ["", "isentropicDensityRatio", 2, [0, 1], "rounded", null],
  ["", "isentropicAreaRatio", 2, [0, 1], "rounded", null],
  ["", "isentropicMachFromTemperatureRatio", 2, [0, 1], "rounded", null],
  ["", "isentropicMachFromPressureRatio", 2, [0, 1], "rounded", null],
  ["", "isentropicMachFromDensityRatio", 2, [0, 1], "rounded", null],
  ["", "isentropicMachFromAreaRatio", 3, [0, 1], "-", null],
  ["", "normalShockMach", 2, [0, 1], "rounded", null],
  ["", "normalShockPressureRatio", 2, [0, 1], "rounded", null],
  ["", "normalShockDensityRatio", 2, [0, 1], "rounded", null],
  ["", "normalShockTemperatureRatio", 2, [0, 1], "rounded", null],
  ["", "normalShockTotalPressureRatio", 2, [0, 1], "rounded", null],
  ["", "normalShockPitotRatio", 2, [0, 1], "rounded", null],
  ["", "normalShockMachFromPressureRatio", 2, [0, 1], "rounded", null],
  ["", "normalShockMachFromDensityRatio", 2, [0, 1], "rounded", null],
  ["", "normalShockMachFromTemperatureRatio", 2, [0, 1], "rounded", null],
  ["", "normalShockMachFromDownstreamMach", 2, [0, 1], "rounded", null],
  ["", "normalShockMachFromTotalPressureRatio", 2, [0, 1], "rounded", null],
  ["", "obliqueShockDeflection", 3, [0, 1, 2], "rounded", null],
  ["", "obliqueShockDownstreamMach", 3, [0, 1, 2], "rounded", null],
  ["", "obliqueShockMaxDeflection", 2, [0, 1], "rounded", null],
  ["", "obliqueShockMaxDeflectionWaveAngle", 2, [0, 1], "rounded", null],
  ["", "obliqueShockSonicWaveAngle", 2, [0, 1], "rounded", null],
  ["", "obliqueShockSonicDeflection", 2, [0, 1], "rounded", null],
  ["", "obliqueShockWaveAngle", 4, [0, 1, 2], "-", null],
  ["", "prandtlMeyerAngle", 2, [0, 1], "rounded", null],
  ["", "prandtlMeyerMaxAngle", 1, [0], "rounded", null],
  ["", "prandtlMeyerMach", 2, [0, 1], "rounded", null],
  ["", "expansionFanMach", 3, [0, 1, 2], "rounded", null],
  ["", "machAngle", 1, [0], "rounded", null],
  ["", "rayleighPressureRatio", 2, [0, 1], "rounded", null],
  ["", "rayleighTemperatureRatio", 2, [0, 1], "rounded", null],
  ["", "rayleighDensityRatio", 2, [0, 1], "rounded", null],
  ["", "rayleighVelocityRatio", 2, [0, 1], "rounded", null],
  ["", "rayleighTotalTemperatureRatio", 2, [0, 1], "rounded", null],
  ["", "rayleighTotalPressureRatio", 2, [0, 1], "rounded", null],
  ["", "rayleighMachFromTotalTemperatureRatio", 3, [0, 1], "rounded", null],
  ["", "rayleighMachFromTotalPressureRatio", 3, [0, 1], "rounded", null],
  ["", "rayleighMachFromPressureRatio", 2, [0, 1], "rounded", null],
  ["highSpeed", "conicalShockFlowTaylorMaccoll", 3, [0, 1, 2], "rounded", null],
  ["highSpeed", "conicalShockMaxConeAngleTaylorMaccoll", 2, [0, 1], "rounded", null],
  ["highSpeed", "conicalShockWaveAngleTaylorMaccoll", 4, [0, 1, 2], "-", null],
  ["highSpeed", "obliqueShockRegularReflection", 4, [0, 1, 2], "rounded", null],
  ["highSpeed", "endWallReflectedShockPressureRatio", 2, [0, 1], "rounded", null],
  ["highSpeed", "shockPolarVelocity", 3, [0, 1, 2], "rounded", null],
  ["highSpeed", "shockPolarPressure", 3, [0, 1, 2], "rounded", null],
  ["highSpeed", "vibrationalGamma", 3, [0, 1, 2], "rounded", null],
  ["highSpeed", "vibrationalIsentropicMach", 4, [0, 1, 2, 3], "rounded", null],
  ["highSpeed", "vibrationalIsentropicPressureRatio", 4, [0, 1, 2, 3], "rounded", null],
  ["highSpeed", "vibrationalNormalShock", 4, [0, 1, 2, 3], "rounded", null],
  ["pipeFlow", "isothermalChokePressureRatio", 1, [0], "rounded", null],
  ["pipeFlow", "isothermalMassFlux", 7, [0, 1, 2, 3, 4, 5, 6], "rounded", null],
  ["pipeFlow", "isothermalOutletPressure", 7, [0, 1, 2, 3, 4, 5, 6], "rounded", null],
  ["pipeFlow", "isothermalInletPressure", 7, [0, 1, 2, 3, 4, 5, 6], "rounded", null],
  ["pipeFlow", "adiabaticMassFlux", 6, [0, 1, 2, 3, 4, 5], "rounded", null],
  ["pipeFlow", "volumetricFlowAtReference", 4, [0, 1, 2, 3], "exact", (a) => rationalOp("div", rationalOp("mul", rationalOp("mul", a[0], a[1]), a[3]), a[2])],
  ["nozzle", "massFlowParameter", 2, [0, 1], "rounded", null],
  ["nozzle", "chokedFlowParameter", 1, [0], "rounded", null],
  ["nozzle", "massFlow", 6, [0, 1, 2, 3, 4, 5], "rounded", null],
  ["nozzle", "chokedMassFlow", 5, [0, 1, 2, 3, 4], "rounded", null],
  ["nozzle", "throatAreaForMassFlow", 5, [0, 1, 2, 3, 4], "rounded", null],
  ["nozzle", "criticalPressureRatio", 1, [0], "rounded", null],
  ["nozzle", "dischargeMassFlow", 7, [0, 1, 2, 3, 4, 5, 6], "rounded", null],
  ["nozzle", "pressureRatios", 2, [0, 1], "rounded", null],
  ["nozzle", "regime", 3, [0, 1, 2], "rounded", null],
  ["nozzle", "shockLocation", 3, [0, 1, 2], "rounded", null],
  ["nozzle", "thrustCoefficient", 3, [0, 1, 2], "rounded", null],
  ["nozzle", "thrust", 3, [0, 1, 2], "rounded", null],
  ["nozzle", "characteristicVelocity", 3, [0, 1, 2], "rounded", null],
  ["nozzle", "specificImpulse", 2, [0, 1], "rounded", null],
  ["compression", "isothermalWorkCompression", 4, [0, 1, 2, 3], "rounded", null],
  ["compression", "isentropicWorkCompression", 6, [0, 1, 2, 3, 4, 5], "rounded", null],
  ["compression", "isentropicTRiseCompression", 5, [0, 1, 2, 3, 4], "rounded", null],
  ["compression", "polytropicExponent", 2, [0, 1], "rounded", null],
  ["compression", "polytropicEfficiencyFromExponent", 2, [0, 1], "rounded", null],
  ["compression", "isentropicEfficiencyFromPolytropic", 3, [0, 1, 2], "rounded", null],
  ["compression", "polytropicEfficiencyFromIsentropic", 3, [0, 1, 2], "rounded", null],
  ["compression", "compressionPower", 2, [0, 1], "exact", (a) => rationalOp("mul", a[0], a[1])],
  ["compression", "compressionPowerMass", 3, [0, 1, 2], "exact", (a) => rationalOp("div", rationalOp("mul", a[0], a[2]), a[1])],
  ["pipeline", "flow", 2, [], "-", null],
  ["pipeline", "flowAll", 1, [], "-", null],
  ["pipeline", "inletPressure", 3, [2], "-", null],
  ["pipeline", "outletPressure", 3, [2], "-", null],
  ["pipeline", "length", 3, [2], "-", null],
  ["pipeline", "diameter", 3, [2], "-", null],
];
// end number forms metadata

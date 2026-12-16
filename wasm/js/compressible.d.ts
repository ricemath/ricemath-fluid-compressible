export declare const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NO_CONVERGENCE: 3;
  NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100;
}>;
export declare class CompressibleError extends Error {
  name: "CompressibleError";
  status: number;
  code: string;
  input: string;
  reason: string;
  constructor(status: number, code: string, input?: string, reason?: string);
}
export type Regime = "subsonic" | "supersonic" | 0 | 1;
export type ShockBranch = "weak" | "strong" | 0 | 1;
export interface Functions {
  call(name: string, args: number[], branch?: Regime | ShockBranch): number;
  expansionFanMach(gamma: number, mach: number, turn: number): number;
  fannoDensityRatio(gamma: number, mach: number): number;
  fannoFrictionParameter(gamma: number, mach: number): number;
  fannoMachFromFrictionParameter(gamma: number, value: number, regime: Regime): number;
  fannoMachFromPressureRatio(gamma: number, ratio: number): number;
  fannoMachFromTemperatureRatio(gamma: number, ratio: number): number;
  fannoMachFromTotalPressureRatio(gamma: number, ratio: number, regime: Regime): number;
  fannoPressureRatio(gamma: number, mach: number): number;
  fannoTemperatureRatio(gamma: number, mach: number): number;
  fannoTotalPressureRatio(gamma: number, mach: number): number;
  fannoVelocityRatio(gamma: number, mach: number): number;
  isentropicAreaRatio(gamma: number, mach: number): number;
  isentropicDensityRatio(gamma: number, mach: number): number;
  isentropicMachFromAreaRatio(gamma: number, ratio: number, regime: Regime): number;
  isentropicMachFromDensityRatio(gamma: number, ratio: number): number;
  isentropicMachFromPressureRatio(gamma: number, ratio: number): number;
  isentropicMachFromTemperatureRatio(gamma: number, ratio: number): number;
  isentropicPressureRatio(gamma: number, mach: number): number;
  isentropicTemperatureRatio(gamma: number, mach: number): number;
  machAngle(mach: number): number;
  normalShockDensityRatio(gamma: number, mach: number): number;
  normalShockMach(gamma: number, mach: number): number;
  normalShockMachFromDensityRatio(gamma: number, ratio: number): number;
  normalShockMachFromDownstreamMach(gamma: number, mach2: number): number;
  normalShockMachFromPressureRatio(gamma: number, ratio: number): number;
  normalShockMachFromTemperatureRatio(gamma: number, ratio: number): number;
  normalShockMachFromTotalPressureRatio(gamma: number, ratio: number): number;
  normalShockPitotRatio(gamma: number, mach: number): number;
  normalShockPressureRatio(gamma: number, mach: number): number;
  normalShockTemperatureRatio(gamma: number, mach: number): number;
  normalShockTotalPressureRatio(gamma: number, mach: number): number;
  obliqueShockDeflection(gamma: number, mach: number, beta: number): number;
  obliqueShockDownstreamMach(gamma: number, mach: number, beta: number): number;
  obliqueShockMaxDeflection(gamma: number, mach: number): number;
  obliqueShockMaxDeflectionWaveAngle(gamma: number, mach: number): number;
  obliqueShockSonicDeflection(gamma: number, mach: number): number;
  obliqueShockSonicWaveAngle(gamma: number, mach: number): number;
  obliqueShockWaveAngle(gamma: number, mach: number, theta: number, branch: ShockBranch): number;
  prandtlMeyerAngle(gamma: number, mach: number): number;
  prandtlMeyerMach(gamma: number, nu: number): number;
  prandtlMeyerMaxAngle(gamma: number): number;
  rayleighDensityRatio(gamma: number, mach: number): number;
  rayleighMachFromPressureRatio(gamma: number, ratio: number): number;
  rayleighMachFromTotalPressureRatio(gamma: number, ratio: number, regime: Regime): number;
  rayleighMachFromTotalTemperatureRatio(gamma: number, ratio: number, regime: Regime): number;
  rayleighPressureRatio(gamma: number, mach: number): number;
  rayleighTemperatureRatio(gamma: number, mach: number): number;
  rayleighTotalPressureRatio(gamma: number, mach: number): number;
  rayleighTotalTemperatureRatio(gamma: number, mach: number): number;
  rayleighVelocityRatio(gamma: number, mach: number): number;
}
/**
 * Conical shocks, shock polars, reflected shocks and a gas with one vibration mode. Angles are
 * in radians. `thetaV` is the vibration temperature, in the unit of the temperatures.
 */
export interface HighSpeedFunctions {
  conicalShockFlowTaylorMaccoll: (gamma: number, mach: number, beta: number) =>
    { coneAngle: number; surfaceMach: number; surfacePressureRatio: number };
  conicalShockMaxConeAngleTaylorMaccoll: (gamma: number, mach: number) => number;
  conicalShockWaveAngleTaylorMaccoll: (gamma: number, mach: number, coneAngle: number, branch: ShockBranch) => number;
  shockPolarVelocity: (gamma: number, mach: number, beta: number) => { u: number; v: number };
  shockPolarPressure: (gamma: number, mach: number, beta: number) => { deflection: number; pressureRatio: number };
  obliqueShockRegularReflection: (gamma: number, mach: number, incidentBeta: number, branch: ShockBranch) => {
    deflection: number; intermediateMach: number; reflectedWaveAngle: number;
    wallAngle: number; downstreamMach: number; pressureRatio: number;
  };
  endWallReflectedShockPressureRatio: (gamma: number, incidentMach: number) => number;
  vibrationalGamma: (gamma: number, thetaV: number, temperature: number) => number;
  vibrationalIsentropicMach: (gamma: number, thetaV: number, totalTemperature: number, temperature: number) => number;
  vibrationalIsentropicPressureRatio: (gamma: number, thetaV: number, totalTemperature: number, temperature: number) => number;
  vibrationalNormalShock: (gamma: number, thetaV: number, mach: number, temperature: number) =>
    { pressureRatio: number; densityRatio: number; temperatureRatio: number };
}
export interface Compressible {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
  highSpeed: { readonly f64: HighSpeedFunctions; readonly f32: HighSpeedFunctions };
}
/** With no argument, load the module file that the npm package holds next to the JavaScript file. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Compressible>;

export interface Ratio { num: bigint; den: bigint }
export type RatioInput = bigint | Ratio;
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
/** A measured input: a value and its standard deviation (independent of the other inputs). */
export interface MeasuredInput { value: number; stdDev: number }
/** A note on an input: `near_limit` means that its two-deviation interval leaves the valid range. */
export interface MeasuredWarning { kind: "near_limit"; input: string }
/** Result of a call with at least one measured input; `gradient` is in argument order. */
export interface Measured {
  value: number;
  stdDev: number;
  gradient: number[];
  warnings: MeasuredWarning[];
  unavailable: Record<string, string>;
}
export type Regime = "subsonic" | "supersonic" | 0 | 1;
export type ShockBranch = "weak" | "strong" | 0 | 1;
export interface Functions {
  call(name: string, args: number[], branch?: Regime | ShockBranch): number;
  expansionFanMach(gamma: number, mach: number, turn: number): number;
  expansionFanMach(gamma: number | MeasuredInput, mach: number | MeasuredInput, turn: number | MeasuredInput): Measured;
  fannoDensityRatio(gamma: number, mach: number): number;
  fannoDensityRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  fannoFrictionParameter(gamma: number, mach: number): number;
  fannoFrictionParameter(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  fannoMachFromFrictionParameter(gamma: number, value: number, regime: Regime): number;
  fannoMachFromFrictionParameter(gamma: number | MeasuredInput, value: number | MeasuredInput, regime: Regime): Measured;
  fannoMachFromPressureRatio(gamma: number, ratio: number): number;
  fannoMachFromPressureRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput): Measured;
  fannoMachFromTemperatureRatio(gamma: number, ratio: number): number;
  fannoMachFromTemperatureRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput): Measured;
  fannoMachFromTotalPressureRatio(gamma: number, ratio: number, regime: Regime): number;
  fannoMachFromTotalPressureRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput, regime: Regime): Measured;
  fannoPressureRatio(gamma: number, mach: number): number;
  fannoPressureRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  fannoTemperatureRatio(gamma: number, mach: number): number;
  fannoTemperatureRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  fannoTotalPressureRatio(gamma: number, mach: number): number;
  fannoTotalPressureRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  fannoVelocityRatio(gamma: number, mach: number): number;
  fannoVelocityRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  isentropicAreaRatio(gamma: number, mach: number): number;
  isentropicAreaRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  isentropicDensityRatio(gamma: number, mach: number): number;
  isentropicDensityRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  isentropicMachFromAreaRatio(gamma: number, ratio: number, regime: Regime): number;
  isentropicMachFromAreaRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput, regime: Regime): Measured;
  isentropicMachFromDensityRatio(gamma: number, ratio: number): number;
  isentropicMachFromDensityRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput): Measured;
  isentropicMachFromPressureRatio(gamma: number, ratio: number): number;
  isentropicMachFromPressureRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput): Measured;
  isentropicMachFromTemperatureRatio(gamma: number, ratio: number): number;
  isentropicMachFromTemperatureRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput): Measured;
  isentropicPressureRatio(gamma: number, mach: number): number;
  isentropicPressureRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  isentropicTemperatureRatio(gamma: number, mach: number): number;
  isentropicTemperatureRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  machAngle(mach: number): number;
  machAngle(mach: number | MeasuredInput): Measured;
  normalShockDensityRatio(gamma: number, mach: number): number;
  normalShockDensityRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  normalShockMach(gamma: number, mach: number): number;
  normalShockMach(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  normalShockMachFromDensityRatio(gamma: number, ratio: number): number;
  normalShockMachFromDensityRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput): Measured;
  normalShockMachFromDownstreamMach(gamma: number, mach2: number): number;
  normalShockMachFromDownstreamMach(gamma: number | MeasuredInput, mach2: number | MeasuredInput): Measured;
  normalShockMachFromPressureRatio(gamma: number, ratio: number): number;
  normalShockMachFromPressureRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput): Measured;
  normalShockMachFromTemperatureRatio(gamma: number, ratio: number): number;
  normalShockMachFromTemperatureRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput): Measured;
  normalShockMachFromTotalPressureRatio(gamma: number, ratio: number): number;
  normalShockMachFromTotalPressureRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput): Measured;
  normalShockPitotRatio(gamma: number, mach: number): number;
  normalShockPitotRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  normalShockPressureRatio(gamma: number, mach: number): number;
  normalShockPressureRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  normalShockTemperatureRatio(gamma: number, mach: number): number;
  normalShockTemperatureRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  normalShockTotalPressureRatio(gamma: number, mach: number): number;
  normalShockTotalPressureRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  obliqueShockDeflection(gamma: number, mach: number, beta: number): number;
  obliqueShockDeflection(gamma: number | MeasuredInput, mach: number | MeasuredInput, beta: number | MeasuredInput): Measured;
  obliqueShockDownstreamMach(gamma: number, mach: number, beta: number): number;
  obliqueShockDownstreamMach(gamma: number | MeasuredInput, mach: number | MeasuredInput, beta: number | MeasuredInput): Measured;
  obliqueShockMaxDeflection(gamma: number, mach: number): number;
  obliqueShockMaxDeflection(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  obliqueShockMaxDeflectionWaveAngle(gamma: number, mach: number): number;
  obliqueShockMaxDeflectionWaveAngle(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  obliqueShockSonicDeflection(gamma: number, mach: number): number;
  obliqueShockSonicDeflection(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  obliqueShockSonicWaveAngle(gamma: number, mach: number): number;
  obliqueShockSonicWaveAngle(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  obliqueShockWaveAngle(gamma: number, mach: number, theta: number, branch: ShockBranch): number;
  obliqueShockWaveAngle(gamma: number | MeasuredInput, mach: number | MeasuredInput, theta: number | MeasuredInput, branch: ShockBranch): Measured;
  prandtlMeyerAngle(gamma: number, mach: number): number;
  prandtlMeyerAngle(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  prandtlMeyerMach(gamma: number, nu: number): number;
  prandtlMeyerMach(gamma: number | MeasuredInput, nu: number | MeasuredInput): Measured;
  prandtlMeyerMaxAngle(gamma: number): number;
  prandtlMeyerMaxAngle(gamma: number | MeasuredInput): Measured;
  rayleighDensityRatio(gamma: number, mach: number): number;
  rayleighDensityRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  rayleighMachFromPressureRatio(gamma: number, ratio: number): number;
  rayleighMachFromPressureRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput): Measured;
  rayleighMachFromTotalPressureRatio(gamma: number, ratio: number, regime: Regime): number;
  rayleighMachFromTotalPressureRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput, regime: Regime): Measured;
  rayleighMachFromTotalTemperatureRatio(gamma: number, ratio: number, regime: Regime): number;
  rayleighMachFromTotalTemperatureRatio(gamma: number | MeasuredInput, ratio: number | MeasuredInput, regime: Regime): Measured;
  rayleighPressureRatio(gamma: number, mach: number): number;
  rayleighPressureRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  rayleighTemperatureRatio(gamma: number, mach: number): number;
  rayleighTemperatureRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  rayleighTotalPressureRatio(gamma: number, mach: number): number;
  rayleighTotalPressureRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  rayleighTotalTemperatureRatio(gamma: number, mach: number): number;
  rayleighTotalTemperatureRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
  rayleighVelocityRatio(gamma: number, mach: number): number;
  rayleighVelocityRatio(gamma: number | MeasuredInput, mach: number | MeasuredInput): Measured;
}
/** X28: angles in radians; `thetaV` is the vibration temperature, in the unit of the temperatures. */
export interface HighSpeedFunctions {
  conicalShockFlowTaylorMaccoll: (gamma: number, mach: number, beta: number) => Record<'coneAngle' | 'surfaceMach' | 'surfacePressureRatio', number>;
  conicalShockMaxConeAngleTaylorMaccoll: (gamma: number, mach: number) => number;
  conicalShockWaveAngleTaylorMaccoll: (gamma: number, mach: number, coneAngle: number, branch: ShockBranch) => number;
  shockPolarVelocity: (gamma: number, mach: number, beta: number) => Record<'u' | 'v', number>;
  shockPolarPressure: (gamma: number, mach: number, beta: number) => Record<'deflection' | 'pressureRatio', number>;
  obliqueShockRegularReflection: (gamma: number, mach: number, incidentBeta: number, branch: ShockBranch) =>
    Record<'deflection' | 'intermediateMach' | 'reflectedWaveAngle' | 'wallAngle' | 'downstreamMach' | 'pressureRatio', number>;
  endWallReflectedShockPressureRatio: (gamma: number, incidentMach: number) => number;
  vibrationalGamma: (gamma: number, thetaV: number, temperature: number) => number;
  vibrationalIsentropicMach: (gamma: number, thetaV: number, totalTemperature: number, temperature: number) => number;
  vibrationalIsentropicPressureRatio: (gamma: number, thetaV: number, totalTemperature: number, temperature: number) => number;
  vibrationalNormalShock: (gamma: number, thetaV: number, mach: number, temperature: number) => Record<'pressureRatio' | 'densityRatio' | 'temperatureRatio', number>;
}
/** Pipe flow with friction. SI units: Pa, K, J/(kg K), m, kg/(m^2 s). `friction` is the Darcy factor; `loss` is f L / D. */
export interface PipeFlowFunctions {
  isothermalChokePressureRatio: (loss: number) => number;
  isothermalMassFlux: (p1: number, p2: number, temperature: number, gasConstant: number, friction: number, length: number, diameter: number) =>
    { massFlux: number; outletPressure: number; choked: boolean };
  isothermalOutletPressure: (p1: number, massFlux: number, temperature: number, gasConstant: number, friction: number, length: number, diameter: number) => number;
  isothermalInletPressure: (p2: number, massFlux: number, temperature: number, gasConstant: number, friction: number, length: number, diameter: number) => number;
  adiabaticMassFlux: (gamma: number, p1: number, t1: number, p2: number, gasConstant: number, loss: number) =>
    { massFlux: number; mach1: number; mach2: number; temperature2: number; outletPressure: number; choked: boolean };
  volumetricFlowAtReference: (massFlow: number, gasConstant: number, referencePressure: number, referenceTemperature: number) => number;
}
export interface NozzleFunctions {
  massFlowParameter: (mach: number, k: number) => number;
  chokedFlowParameter: (k: number) => number;
  massFlow: (area: number, mach: number, p0: number, t0: number, k: number, r: number) => number;
  chokedMassFlow: (throatArea: number, p0: number, t0: number, k: number, r: number) => number;
  throatAreaForMassFlow: (mdot: number, p0: number, t0: number, k: number, r: number) => number;
  criticalPressureRatio: (k: number) => number;
  dischargeMassFlow: (area: number, p0: number, t0: number, backPressure: number, k: number, r: number, dischargeCoefficient: number) => { massFlow: number; choked: boolean };
  pressureRatios: (areaRatio: number, k: number) => { r1: number; r2: number; r3: number };
  regime: (areaRatio: number, backPressureRatio: number, k: number) => "subsonic" | "shockInside" | "overexpanded" | "design" | "underexpanded";
  shockLocation: (areaRatio: number, backPressureRatio: number, k: number) => { shockMach: number; shockAreaRatio: number; exitMach: number; totalPressureRatio: number };
  thrustCoefficient: (areaRatio: number, ambientPressureRatio: number, k: number) => number;
  thrust: (throatArea: number, p0: number, coefficient: number) => number;
  characteristicVelocity: (t0: number, k: number, r: number) => number;
  specificImpulse: (thrustCoefficient: number, characteristicVelocity: number) => number;
}
export interface CompressionFunctions {
  isothermalWorkCompression: (p1: number, p2: number, t: number, z: number) => number;
  isentropicWorkCompression: (t1: number, k: number, p1: number, p2: number, z: number, eta: number) => number;
  isentropicTRiseCompression: (t1: number, p1: number, p2: number, k: number, eta: number) => number;
  polytropicExponent: (k: number, etaP: number) => number;
  polytropicEfficiencyFromExponent: (k: number, n: number) => number;
  isentropicEfficiencyFromPolytropic: (pressureRatio: number, k: number, etaP: number) => number;
  polytropicEfficiencyFromIsentropic: (pressureRatio: number, k: number, etaS: number) => number;
  compressionPower: (workPerMol: number, molarFlow: number) => number;
  compressionPowerMass: (workPerMol: number, molarMass: number, massFlow: number) => number;
}
export type PipelineFormulaName = "weymouth" | "panhandleA" | "panhandleB" | "spitzglassHigh" | "oliphant" | "fritzsche" | "muller" | "igt";
export interface PipelineInput {
  sg: number; tAvg: number; length: number; diameter: number; p1: number; p2: number;
  zAvg?: number; efficiency?: number; viscosity?: number; tStd?: number; pStd?: number;
}
export interface PipelineFunctions {
  formulas: readonly PipelineFormulaName[];
  flow: (formula: PipelineFormulaName, input: PipelineInput) => number;
  flowAll: (input: PipelineInput) => Record<PipelineFormulaName, number>;
  inletPressure: (formula: PipelineFormulaName, input: PipelineInput, q: number) => number;
  outletPressure: (formula: PipelineFormulaName, input: PipelineInput, q: number) => number;
  length: (formula: PipelineFormulaName, input: PipelineInput, q: number) => number;
  diameter: (formula: PipelineFormulaName, input: PipelineInput, q: number) => number;
}
export interface Compressible {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
  highSpeed: { readonly f64: HighSpeedFunctions; readonly f32: HighSpeedFunctions };
  pipeFlow: { readonly f64: PipeFlowFunctions; readonly f32: PipeFlowFunctions };
  nozzle: { readonly f64: NozzleFunctions; readonly f32: NozzleFunctions };
  compression: { readonly f64: CompressionFunctions; readonly f32: CompressionFunctions };
  pipeline: { readonly f64: PipelineFunctions; readonly f32: PipelineFunctions };
}
/** With no argument, load the module file that the npm package holds next to the JavaScript file. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Compressible>;

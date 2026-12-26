import type { PipelineFormulaName } from "../../wasm/js/compressible.js";
import { call, engine } from "./engine.ts";

// The nozzle, compressor-work and pipeline-formula group, over the JavaScript package. A function with
// several results gives one row, which Excel spills. The pipeline formula is chosen by its name as text.

const formulas: Record<string, string> = {
  weymouth: "weymouth",
  panhandle_a: "panhandleA",
  panhandle_b: "panhandleB",
  spitzglass_high: "spitzglassHigh",
  oliphant: "oliphant",
  fritzsche: "fritzsche",
  muller: "muller",
  igt: "igt",
};

function formulaName(text: string): PipelineFormulaName {
  return (formulas[text] ?? text) as PipelineFormulaName;
}

/** Tells you the mass flow of a perfect gas through a nozzle section as a number without unit, for one Mach number.
 * @customfunction NOZZLE_MASS_FLOW_PARAMETER
 * @param mach The Mach number of the flow (no unit), finite and at least 0.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @returns Result (see the description).
 */
export function nozzle_mass_flow_parameter(mach: number, k: number): number {
  return call((): number => engine().nozzle.f64.massFlowParameter(mach, k));
}

/** Tells you the mass flow parameter at Mach 1, the largest one.
 * @customfunction NOZZLE_CHOKED_FLOW_PARAMETER
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @returns Result (see the description).
 */
export function nozzle_choked_flow_parameter(k: number): number {
  return call((): number => engine().nozzle.f64.chokedFlowParameter(k));
}

/** Tells you the mass flow of a perfect gas through a section of a nozzle where the Mach number is known.
 * @customfunction NOZZLE_MASS_FLOW
 * @param area The flow area (m^2), finite and greater than 0.
 * @param mach The Mach number of the flow (no unit), finite and at least 0.
 * @param p0 The total (stagnation) pressure (pascal), finite and greater than 0.
 * @param t0 The total (stagnation) temperature (kelvin), finite and greater than 0.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @param r The specific gas constant of the gas (287.05 for air) (J kg^-1 K^-1), finite and greater than 0.
 * @returns Result (see the description).
 */
export function nozzle_mass_flow(
  area: number,
  mach: number,
  p0: number,
  t0: number,
  k: number,
  r: number,
): number {
  return call((): number => engine().nozzle.f64.massFlow(area, mach, p0, t0, k, r));
}

/** Tells you the mass flow of a choked nozzle (Mach 1 in the throat).
 * @customfunction NOZZLE_CHOKED_MASS_FLOW
 * @param throat_area The area of the nozzle throat (m^2), finite and greater than 0.
 * @param p0 The total (stagnation) pressure (pascal), finite and greater than 0.
 * @param t0 The total (stagnation) temperature (kelvin), finite and greater than 0.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @param r The specific gas constant of the gas (287.05 for air) (J kg^-1 K^-1), finite and greater than 0.
 * @returns Result (see the description).
 */
export function nozzle_choked_mass_flow(
  throat_area: number,
  p0: number,
  t0: number,
  k: number,
  r: number,
): number {
  return call((): number => engine().nozzle.f64.chokedMassFlow(throat_area, p0, t0, k, r));
}

/** Tells you the throat area that gives a wanted mass flow in a choked nozzle.
 * @customfunction NOZZLE_THROAT_AREA_FOR_MASS_FLOW
 * @param mdot The mass flow (kg s^-1), finite and greater than 0.
 * @param p0 The total (stagnation) pressure (pascal), finite and greater than 0.
 * @param t0 The total (stagnation) temperature (kelvin), finite and greater than 0.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @param r The specific gas constant of the gas (287.05 for air) (J kg^-1 K^-1), finite and greater than 0.
 * @returns Result (see the description).
 */
export function nozzle_throat_area_for_mass_flow(
  mdot: number,
  p0: number,
  t0: number,
  k: number,
  r: number,
): number {
  return call((): number => engine().nozzle.f64.throatAreaForMassFlow(mdot, p0, t0, k, r));
}

/** Tells you the ratio of the back pressure to the total pressure at which the throat chokes.
 * @customfunction NOZZLE_CRITICAL_PRESSURE_RATIO
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @returns Result (see the description).
 */
export function nozzle_critical_pressure_ratio(k: number): number {
  return call((): number => engine().nozzle.f64.criticalPressureRatio(k));
}

/** Tells you the mass flow out of a vessel through an opening, for a given back pressure.
 * @customfunction NOZZLE_DISCHARGE_MASS_FLOW
 * @param area The flow area (m^2), finite and greater than 0.
 * @param p0 The total (stagnation) pressure (pascal), finite and greater than 0.
 * @param t0 The total (stagnation) temperature (kelvin), finite and greater than 0.
 * @param back_pressure The pressure outside the nozzle (pascal), finite, greater than 0 and at most p0.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @param r The specific gas constant of the gas (287.05 for air) (J kg^-1 K^-1), finite and greater than 0.
 * @param discharge_coefficient The discharge coefficient of the nozzle (no unit), finite and greater than 0.
 * @returns Row of results.
 */
export function nozzle_discharge_mass_flow(
  area: number,
  p0: number,
  t0: number,
  back_pressure: number,
  k: number,
  r: number,
  discharge_coefficient: number,
): number[][] {
  return call((): number[][] => {
    const flow = engine().nozzle.f64.dischargeMassFlow(
      area,
      p0,
      t0,
      back_pressure,
      k,
      r,
      discharge_coefficient,
    );
    return [[flow.massFlow, flow.choked ? 1 : 0]];
  });
}

/** Tells you the three back pressure ratios that limit the regimes of a converging-diverging nozzle.
 * @customfunction NOZZLE_PRESSURE_RATIOS
 * @param area_ratio The exit area divided by the throat area (no unit), finite and at least 1.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @returns Row of results.
 */
export function nozzle_pressure_ratios(area_ratio: number, k: number): number[][] {
  return call((): number[][] => [Object.values(engine().nozzle.f64.pressureRatios(area_ratio, k))]);
}

/** Tells you in which regime a converging-diverging nozzle works for a back pressure.
 * @customfunction NOZZLE_REGIME
 * @param area_ratio The exit area divided by the throat area (no unit), finite and at least 1.
 * @param back_pressure_ratio The back pressure divided by the total pressure (no unit), finite, greater than 0 and at most 1.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @returns Result (see the description).
 */
export function nozzle_regime(area_ratio: number, back_pressure_ratio: number, k: number): number {
  return call((): number => {
    const regimes = ["subsonic", "shockInside", "overexpanded", "design", "underexpanded"];
    return regimes.indexOf(engine().nozzle.f64.regime(area_ratio, back_pressure_ratio, k));
  });
}

/** Tells you where the normal shock stands in the diverging part of a nozzle.
 * @customfunction NOZZLE_SHOCK_LOCATION
 * @param area_ratio The exit area divided by the throat area (no unit), finite and at least 1.
 * @param back_pressure_ratio The back pressure divided by the total pressure (no unit), finite, greater than 0 and at most 1.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @returns Row of results.
 */
export function nozzle_shock_location(
  area_ratio: number,
  back_pressure_ratio: number,
  k: number,
): number[][] {
  return call((): number[][] => [
    Object.values(engine().nozzle.f64.shockLocation(area_ratio, back_pressure_ratio, k)),
  ]);
}

/** Tells you the thrust coefficient of a nozzle for an ambient pressure.
 * @customfunction NOZZLE_THRUST_COEFFICIENT
 * @param area_ratio The exit area divided by the throat area (no unit), finite and at least 1.
 * @param ambient_pressure_ratio The ambient pressure divided by the total pressure (no unit), finite and at least 0.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @returns Result (see the description).
 */
export function nozzle_thrust_coefficient(
  area_ratio: number,
  ambient_pressure_ratio: number,
  k: number,
): number {
  return call((): number =>
    engine().nozzle.f64.thrustCoefficient(area_ratio, ambient_pressure_ratio, k),
  );
}

/** Tells you the thrust from the throat area, the chamber pressure and the thrust coefficient.
 * @customfunction NOZZLE_THRUST
 * @param throat_area The area of the nozzle throat (m^2), finite and greater than 0.
 * @param p0 The total (stagnation) pressure (pascal), finite and greater than 0.
 * @param coefficient The thrust coefficient (no unit), finite.
 * @returns Result (see the description).
 */
export function nozzle_thrust(throat_area: number, p0: number, coefficient: number): number {
  return call((): number => engine().nozzle.f64.thrust(throat_area, p0, coefficient));
}

/** Tells you the characteristic velocity c* of a perfect gas in a choked nozzle.
 * @customfunction NOZZLE_CHARACTERISTIC_VELOCITY
 * @param t0 The total (stagnation) temperature (kelvin), finite and greater than 0.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @param r The specific gas constant of the gas (287.05 for air) (J kg^-1 K^-1), finite and greater than 0.
 * @returns Result (see the description).
 */
export function nozzle_characteristic_velocity(t0: number, k: number, r: number): number {
  return call((): number => engine().nozzle.f64.characteristicVelocity(t0, k, r));
}

/** Tells you the specific impulse from the thrust coefficient and the characteristic velocity.
 * @customfunction NOZZLE_SPECIFIC_IMPULSE
 * @param thrust_coefficient The thrust coefficient (no unit), finite.
 * @param characteristic_velocity The characteristic velocity c* (m s^-1), finite and greater than 0.
 * @returns Result (see the description).
 */
export function nozzle_specific_impulse(
  thrust_coefficient: number,
  characteristic_velocity: number,
): number {
  return call((): number =>
    engine().nozzle.f64.specificImpulse(thrust_coefficient, characteristic_velocity),
  );
}

/** Tells you the work to compress one mole of gas at constant temperature.
 * @customfunction ISOTHERMAL_WORK_COMPRESSION
 * @param p1 The pressure at the inlet (pascal), finite and greater than 0.
 * @param p2 The pressure at the outlet (pascal), finite and greater than 0.
 * @param t The gas temperature (kelvin), finite and greater than 0.
 * @param z The compressibility factor of the gas (no unit), finite and greater than 0.
 * @returns Result (see the description).
 */
export function isothermal_work_compression(p1: number, p2: number, t: number, z: number): number {
  return call((): number => engine().compression.f64.isothermalWorkCompression(p1, p2, t, z));
}

/** Tells you the work to compress one mole of gas in a compressor with an isentropic efficiency.
 * @customfunction ISENTROPIC_WORK_COMPRESSION
 * @param t1 The gas temperature at the inlet (kelvin), finite and greater than 0.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @param p1 The pressure at the inlet (pascal), finite and greater than 0.
 * @param p2 The pressure at the outlet (pascal), finite and greater than 0.
 * @param z The compressibility factor of the gas (no unit), finite and greater than 0.
 * @param eta The isentropic efficiency of the compressor (no unit), finite, greater than 0 and at most 1.
 * @returns Result (see the description).
 */
export function isentropic_work_compression(
  t1: number,
  k: number,
  p1: number,
  p2: number,
  z: number,
  eta: number,
): number {
  return call((): number =>
    engine().compression.f64.isentropicWorkCompression(t1, k, p1, p2, z, eta),
  );
}

/** Tells you how much the gas temperature rises in a compressor.
 * @customfunction ISENTROPIC_T_RISE_COMPRESSION
 * @param t1 The gas temperature at the inlet (kelvin), finite and greater than 0.
 * @param p1 The pressure at the inlet (pascal), finite and greater than 0.
 * @param p2 The pressure at the outlet (pascal), finite and greater than 0.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @param eta The isentropic efficiency of the compressor (no unit), finite, greater than 0 and at most 1.
 * @returns Result (see the description).
 */
export function isentropic_t_rise_compression(
  t1: number,
  p1: number,
  p2: number,
  k: number,
  eta: number,
): number {
  return call((): number =>
    engine().compression.f64.isentropicTRiseCompression(t1, p1, p2, k, eta),
  );
}

/** Tells you the polytropic exponent for a polytropic efficiency.
 * @customfunction POLYTROPIC_EXPONENT
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @param eta_p The polytropic efficiency (no unit), finite, greater than 0 and at most 1.
 * @returns Result (see the description).
 */
export function polytropic_exponent(k: number, eta_p: number): number {
  return call((): number => engine().compression.f64.polytropicExponent(k, eta_p));
}

/** Tells you the polytropic efficiency for a polytropic exponent.
 * @customfunction POLYTROPIC_EFFICIENCY_FROM_EXPONENT
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @param n The polytropic exponent (no unit), finite and greater than 1.
 * @returns Result (see the description).
 */
export function polytropic_efficiency_from_exponent(k: number, n: number): number {
  return call((): number => engine().compression.f64.polytropicEfficiencyFromExponent(k, n));
}

/** Tells you the isentropic efficiency of a compressor from its polytropic efficiency and its pressure ratio.
 * @customfunction ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC
 * @param pressure_ratio The outlet pressure divided by the inlet pressure (no unit), finite and greater than 1.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @param eta_p The polytropic efficiency (no unit), finite, greater than 0 and at most 1.
 * @returns Result (see the description).
 */
export function isentropic_efficiency_from_polytropic(
  pressure_ratio: number,
  k: number,
  eta_p: number,
): number {
  return call((): number =>
    engine().compression.f64.isentropicEfficiencyFromPolytropic(pressure_ratio, k, eta_p),
  );
}

/** Tells you the polytropic efficiency of a compressor from its isentropic efficiency and its pressure ratio.
 * @customfunction POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC
 * @param pressure_ratio The outlet pressure divided by the inlet pressure (no unit), finite and greater than 1.
 * @param k The ratio of specific heats of the gas (no unit), finite and greater than 1.
 * @param eta_s The isentropic efficiency (no unit), finite, greater than 0 and at most 1.
 * @returns Result (see the description).
 */
export function polytropic_efficiency_from_isentropic(
  pressure_ratio: number,
  k: number,
  eta_s: number,
): number {
  return call((): number =>
    engine().compression.f64.polytropicEfficiencyFromIsentropic(pressure_ratio, k, eta_s),
  );
}

/** Tells you the power of a compressor from the work per mole and the molar flow.
 * @customfunction COMPRESSION_POWER
 * @param work_per_mol The compression work per mole (J mol^-1), finite and greater than 0.
 * @param molar_flow The molar flow (mol s^-1), finite and greater than 0.
 * @returns Result (see the description).
 */
export function compression_power(work_per_mol: number, molar_flow: number): number {
  return call((): number => engine().compression.f64.compressionPower(work_per_mol, molar_flow));
}

/** Tells you the power of a compressor from the work per mole, the molar mass and the mass flow.
 * @customfunction COMPRESSION_POWER_MASS
 * @param work_per_mol The compression work per mole (J mol^-1), finite and greater than 0.
 * @param molar_mass The molar mass of the gas (kg mol^-1), finite and greater than 0.
 * @param mass_flow The mass flow (kg s^-1), finite and greater than 0.
 * @returns Result (see the description).
 */
export function compression_power_mass(
  work_per_mol: number,
  molar_mass: number,
  mass_flow: number,
): number {
  return call((): number =>
    engine().compression.f64.compressionPowerMass(work_per_mol, molar_mass, mass_flow),
  );
}

/** Tells you the volume flow of natural gas in a long pipe from the pressures at both ends, with the formula that you name.
 * @customfunction PIPELINE_FLOW
 * @param formula The name of the pipeline formula, as text (no unit), one of weymouth, panhandle_a, panhandle_b, spitzglass_high, oliphant, fritzsche, muller, igt.
 * @param sg The gas density relative to air (no unit), finite and greater than 0.
 * @param t_avg The mean gas temperature (kelvin), finite and greater than 0.
 * @param length The length of the pipe (metre), finite and greater than 0.
 * @param diameter The inner diameter of the pipe (metre), finite and greater than 0.
 * @param p1 The pressure at the inlet (pascal), finite and greater than 0.
 * @param p2 The absolute pressure at the outlet (pascal), finite, greater than 0 and below p1.
 * @param z_avg The mean compressibility factor (no unit), finite and greater than 0.
 * @param efficiency The efficiency factor of the pipeline (no unit), finite and greater than 0.
 * @param viscosity The gas viscosity (Pa s), finite and greater than 0.
 * @param t_std The standard temperature (288.7 for the usual state) (kelvin), finite and greater than 0.
 * @param p_std The standard pressure (101325 for the usual state) (pascal), finite and greater than 0.
 * @returns Result (see the description).
 */
export function pipeline_flow(
  formula: string,
  sg: number,
  t_avg: number,
  length: number,
  diameter: number,
  p1: number,
  p2: number,
  z_avg: number,
  efficiency: number,
  viscosity: number,
  t_std: number,
  p_std: number,
): number {
  return call((): number =>
    engine().pipeline.f64.flow(formulaName(formula), {
      sg: sg,
      tAvg: t_avg,
      length: length,
      diameter: diameter,
      p1: p1,
      p2: p2,
      zAvg: z_avg,
      efficiency: efficiency,
      viscosity: viscosity,
      tStd: t_std,
      pStd: p_std,
    }),
  );
}

/** Tells you the volume flow of the eight pipeline formulas for the same input.
 * @customfunction PIPELINE_FLOW_ALL
 * @param sg The gas density relative to air (no unit), finite and greater than 0.
 * @param t_avg The mean gas temperature (kelvin), finite and greater than 0.
 * @param length The length of the pipe (metre), finite and greater than 0.
 * @param diameter The inner diameter of the pipe (metre), finite and greater than 0.
 * @param p1 The pressure at the inlet (pascal), finite and greater than 0.
 * @param p2 The absolute pressure at the outlet (pascal), finite, greater than 0 and below p1.
 * @param z_avg The mean compressibility factor (no unit), finite and greater than 0.
 * @param efficiency The efficiency factor of the pipeline (no unit), finite and greater than 0.
 * @param viscosity The gas viscosity (Pa s), finite and greater than 0.
 * @param t_std The standard temperature (288.7 for the usual state) (kelvin), finite and greater than 0.
 * @param p_std The standard pressure (101325 for the usual state) (pascal), finite and greater than 0.
 * @returns Row of results.
 */
export function pipeline_flow_all(
  sg: number,
  t_avg: number,
  length: number,
  diameter: number,
  p1: number,
  p2: number,
  z_avg: number,
  efficiency: number,
  viscosity: number,
  t_std: number,
  p_std: number,
): number[][] {
  return call((): number[][] => [
    Object.values(
      engine().pipeline.f64.flowAll({
        sg: sg,
        tAvg: t_avg,
        length: length,
        diameter: diameter,
        p1: p1,
        p2: p2,
        zAvg: z_avg,
        efficiency: efficiency,
        viscosity: viscosity,
        tStd: t_std,
        pStd: p_std,
      }),
    ),
  ]);
}

/** Tells you the inlet pressure that gives the flow `q`, with the formula that you name.
 * @customfunction PIPELINE_INLET_PRESSURE
 * @param formula The name of the pipeline formula, as text (no unit), one of weymouth, panhandle_a, panhandle_b, spitzglass_high, oliphant, fritzsche, muller, igt.
 * @param sg The gas density relative to air (no unit), finite and greater than 0.
 * @param t_avg The mean gas temperature (kelvin), finite and greater than 0.
 * @param length The length of the pipe (metre), finite and greater than 0.
 * @param diameter The inner diameter of the pipe (metre), finite and greater than 0.
 * @param p1 The pressure at the inlet (pascal), finite and greater than 0.
 * @param p2 The absolute pressure at the outlet (pascal), finite, greater than 0 and below p1.
 * @param z_avg The mean compressibility factor (no unit), finite and greater than 0.
 * @param efficiency The efficiency factor of the pipeline (no unit), finite and greater than 0.
 * @param viscosity The gas viscosity (Pa s), finite and greater than 0.
 * @param t_std The standard temperature (288.7 for the usual state) (kelvin), finite and greater than 0.
 * @param p_std The standard pressure (101325 for the usual state) (pascal), finite and greater than 0.
 * @param q The volume flow at the standard state (m^3 s^-1), finite and greater than 0.
 * @returns Result (see the description).
 */
export function pipeline_inlet_pressure(
  formula: string,
  sg: number,
  t_avg: number,
  length: number,
  diameter: number,
  p1: number,
  p2: number,
  z_avg: number,
  efficiency: number,
  viscosity: number,
  t_std: number,
  p_std: number,
  q: number,
): number {
  return call((): number =>
    engine().pipeline.f64.inletPressure(
      formulaName(formula),
      {
        sg: sg,
        tAvg: t_avg,
        length: length,
        diameter: diameter,
        p1: p1,
        p2: p2,
        zAvg: z_avg,
        efficiency: efficiency,
        viscosity: viscosity,
        tStd: t_std,
        pStd: p_std,
      },
      q,
    ),
  );
}

/** Tells you the outlet pressure that gives the flow `q`, with the formula that you name.
 * @customfunction PIPELINE_OUTLET_PRESSURE
 * @param formula The name of the pipeline formula, as text (no unit), one of weymouth, panhandle_a, panhandle_b, spitzglass_high, oliphant, fritzsche, muller, igt.
 * @param sg The gas density relative to air (no unit), finite and greater than 0.
 * @param t_avg The mean gas temperature (kelvin), finite and greater than 0.
 * @param length The length of the pipe (metre), finite and greater than 0.
 * @param diameter The inner diameter of the pipe (metre), finite and greater than 0.
 * @param p1 The pressure at the inlet (pascal), finite and greater than 0.
 * @param p2 The absolute pressure at the outlet (pascal), finite, greater than 0 and below p1.
 * @param z_avg The mean compressibility factor (no unit), finite and greater than 0.
 * @param efficiency The efficiency factor of the pipeline (no unit), finite and greater than 0.
 * @param viscosity The gas viscosity (Pa s), finite and greater than 0.
 * @param t_std The standard temperature (288.7 for the usual state) (kelvin), finite and greater than 0.
 * @param p_std The standard pressure (101325 for the usual state) (pascal), finite and greater than 0.
 * @param q The volume flow at the standard state (m^3 s^-1), finite and greater than 0.
 * @returns Result (see the description).
 */
export function pipeline_outlet_pressure(
  formula: string,
  sg: number,
  t_avg: number,
  length: number,
  diameter: number,
  p1: number,
  p2: number,
  z_avg: number,
  efficiency: number,
  viscosity: number,
  t_std: number,
  p_std: number,
  q: number,
): number {
  return call((): number =>
    engine().pipeline.f64.outletPressure(
      formulaName(formula),
      {
        sg: sg,
        tAvg: t_avg,
        length: length,
        diameter: diameter,
        p1: p1,
        p2: p2,
        zAvg: z_avg,
        efficiency: efficiency,
        viscosity: viscosity,
        tStd: t_std,
        pStd: p_std,
      },
      q,
    ),
  );
}

/** Tells you the length of the pipe that gives the flow `q`, with the formula that you name.
 * @customfunction PIPELINE_LENGTH
 * @param formula The name of the pipeline formula, as text (no unit), one of weymouth, panhandle_a, panhandle_b, spitzglass_high, oliphant, fritzsche, muller, igt.
 * @param sg The gas density relative to air (no unit), finite and greater than 0.
 * @param t_avg The mean gas temperature (kelvin), finite and greater than 0.
 * @param length The length of the pipe (metre), finite and greater than 0.
 * @param diameter The inner diameter of the pipe (metre), finite and greater than 0.
 * @param p1 The pressure at the inlet (pascal), finite and greater than 0.
 * @param p2 The absolute pressure at the outlet (pascal), finite, greater than 0 and below p1.
 * @param z_avg The mean compressibility factor (no unit), finite and greater than 0.
 * @param efficiency The efficiency factor of the pipeline (no unit), finite and greater than 0.
 * @param viscosity The gas viscosity (Pa s), finite and greater than 0.
 * @param t_std The standard temperature (288.7 for the usual state) (kelvin), finite and greater than 0.
 * @param p_std The standard pressure (101325 for the usual state) (pascal), finite and greater than 0.
 * @param q The volume flow at the standard state (m^3 s^-1), finite and greater than 0.
 * @returns Result (see the description).
 */
export function pipeline_length(
  formula: string,
  sg: number,
  t_avg: number,
  length: number,
  diameter: number,
  p1: number,
  p2: number,
  z_avg: number,
  efficiency: number,
  viscosity: number,
  t_std: number,
  p_std: number,
  q: number,
): number {
  return call((): number =>
    engine().pipeline.f64.length(
      formulaName(formula),
      {
        sg: sg,
        tAvg: t_avg,
        length: length,
        diameter: diameter,
        p1: p1,
        p2: p2,
        zAvg: z_avg,
        efficiency: efficiency,
        viscosity: viscosity,
        tStd: t_std,
        pStd: p_std,
      },
      q,
    ),
  );
}

/** Tells you the inner diameter that gives the flow `q`, with the formula that you name.
 * @customfunction PIPELINE_DIAMETER
 * @param formula The name of the pipeline formula, as text (no unit), one of weymouth, panhandle_a, panhandle_b, spitzglass_high, oliphant, fritzsche, muller, igt.
 * @param sg The gas density relative to air (no unit), finite and greater than 0.
 * @param t_avg The mean gas temperature (kelvin), finite and greater than 0.
 * @param length The length of the pipe (metre), finite and greater than 0.
 * @param diameter The inner diameter of the pipe (metre), finite and greater than 0.
 * @param p1 The pressure at the inlet (pascal), finite and greater than 0.
 * @param p2 The absolute pressure at the outlet (pascal), finite, greater than 0 and below p1.
 * @param z_avg The mean compressibility factor (no unit), finite and greater than 0.
 * @param efficiency The efficiency factor of the pipeline (no unit), finite and greater than 0.
 * @param viscosity The gas viscosity (Pa s), finite and greater than 0.
 * @param t_std The standard temperature (288.7 for the usual state) (kelvin), finite and greater than 0.
 * @param p_std The standard pressure (101325 for the usual state) (pascal), finite and greater than 0.
 * @param q The volume flow at the standard state (m^3 s^-1), finite and greater than 0.
 * @returns Result (see the description).
 */
export function pipeline_diameter(
  formula: string,
  sg: number,
  t_avg: number,
  length: number,
  diameter: number,
  p1: number,
  p2: number,
  z_avg: number,
  efficiency: number,
  viscosity: number,
  t_std: number,
  p_std: number,
  q: number,
): number {
  return call((): number =>
    engine().pipeline.f64.diameter(
      formulaName(formula),
      {
        sg: sg,
        tAvg: t_avg,
        length: length,
        diameter: diameter,
        p1: p1,
        p2: p2,
        zAvg: z_avg,
        efficiency: efficiency,
        viscosity: viscosity,
        tStd: t_std,
        pStd: p_std,
      },
      q,
    ),
  );
}

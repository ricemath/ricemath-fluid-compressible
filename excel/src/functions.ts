import { call, engine } from "./engine.ts";

/**
 * Stagnation temperature ratio T0/T in isentropic flow.
 * @customfunction ISENTROPIC_TEMPERATURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 0.
 * @returns Temperature ratio T0/T (no unit).
 */
export function isentropic_temperature_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.isentropicTemperatureRatio(gamma, mach));
}

/**
 * Stagnation pressure ratio p0/p in isentropic flow.
 * @customfunction ISENTROPIC_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 0.
 * @returns Pressure ratio p0/p (no unit).
 */
export function isentropic_pressure_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.isentropicPressureRatio(gamma, mach));
}

/**
 * Stagnation density ratio rho0/rho in isentropic flow.
 * @customfunction ISENTROPIC_DENSITY_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 0.
 * @returns Density ratio rho0/rho (no unit).
 */
export function isentropic_density_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.isentropicDensityRatio(gamma, mach));
}

/**
 * Flow area divided by sonic area A/A* in isentropic flow.
 * @customfunction ISENTROPIC_AREA_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and greater than 0.
 * @returns Area ratio A/A* (no unit).
 */
export function isentropic_area_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.isentropicAreaRatio(gamma, mach));
}

/** Static temperature T/T* in Fanno flow.
 * @customfunction FANNO_TEMPERATURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 0.
 * @returns T/T* (no unit).
 */
export function fanno_temperature_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.fannoTemperatureRatio(gamma, mach));
}

/** Static pressure p/p* in Fanno flow.
 * @customfunction FANNO_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and greater than 0.
 * @returns p/p* (no unit).
 */
export function fanno_pressure_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.fannoPressureRatio(gamma, mach));
}

/** Density rho/rho* in Fanno flow.
 * @customfunction FANNO_DENSITY_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and greater than 0.
 * @returns rho/rho* (no unit).
 */
export function fanno_density_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.fannoDensityRatio(gamma, mach));
}

/** Velocity V/V* in Fanno flow.
 * @customfunction FANNO_VELOCITY_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 0.
 * @returns V/V* (no unit).
 */
export function fanno_velocity_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.fannoVelocityRatio(gamma, mach));
}

/** Total pressure p0/p0* in Fanno flow.
 * @customfunction FANNO_TOTAL_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and greater than 0.
 * @returns p0/p0* (no unit).
 */
export function fanno_total_pressure_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.fannoTotalPressureRatio(gamma, mach));
}

/** Friction parameter 4 f L* / D in Fanno flow.
 * @customfunction FANNO_FRICTION_PARAMETER
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and greater than 0.
 * @returns 4 f L* / D (no unit).
 */
export function fanno_friction_parameter(gamma: number, mach: number): number {
  return call((): number => engine().f64.fannoFrictionParameter(gamma, mach));
}

/** Mach number from Fanno friction parameter on chosen branch.
 * @customfunction FANNO_MACH_FROM_FRICTION_PARAMETER
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param value Friction parameter 4 f L* / D (no unit), finite and at least 0;
 * on the supersonic branch below (gamma + 1)/(2 gamma) ln((gamma + 1)/(gamma - 1)) - 1/gamma.
 * @param regime Branch (no unit): 0 subsonic, 1 supersonic; finite whole number.
 * @returns Mach number (no unit).
 */
export function fanno_mach_from_friction_parameter(
  gamma: number,
  value: number,
  regime: number,
): number {
  return call((): number =>
    engine().f64.fannoMachFromFrictionParameter(gamma, value, regime as 0 | 1),
  );
}

/** Mach number from Fanno total pressure ratio on chosen branch.
 * @customfunction FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio Total pressure ratio p0/p0* (no unit), finite and at least 1.
 * @param regime Branch (no unit): 0 subsonic, 1 supersonic; finite whole number.
 * @returns Mach number (no unit).
 */
export function fanno_mach_from_total_pressure_ratio(
  gamma: number,
  ratio: number,
  regime: number,
): number {
  return call((): number =>
    engine().f64.fannoMachFromTotalPressureRatio(gamma, ratio, regime as 0 | 1),
  );
}

/** Mach number from Fanno static temperature ratio.
 * @customfunction FANNO_MACH_FROM_TEMPERATURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio Temperature ratio T/T* (no unit), finite, greater than 0, at most (gamma + 1)/2.
 * @returns Mach number (no unit).
 */
export function fanno_mach_from_temperature_ratio(gamma: number, ratio: number): number {
  return call((): number => engine().f64.fannoMachFromTemperatureRatio(gamma, ratio));
}

/** Mach number from Fanno static pressure ratio.
 * @customfunction FANNO_MACH_FROM_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio Pressure ratio p/p* (no unit), finite and greater than 0.
 * @returns Mach number (no unit).
 */
export function fanno_mach_from_pressure_ratio(gamma: number, ratio: number): number {
  return call((): number => engine().f64.fannoMachFromPressureRatio(gamma, ratio));
}

/** Mach number from isentropic temperature ratio.
 * @customfunction ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio Temperature ratio T0/T (no unit), finite and at least 1.
 * @returns Mach number (no unit).
 */
export function isentropic_mach_from_temperature_ratio(gamma: number, ratio: number): number {
  return call((): number => engine().f64.isentropicMachFromTemperatureRatio(gamma, ratio));
}

/** Mach number from isentropic pressure ratio.
 * @customfunction ISENTROPIC_MACH_FROM_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio Pressure ratio p0/p (no unit), finite and at least 1.
 * @returns Mach number (no unit).
 */
export function isentropic_mach_from_pressure_ratio(gamma: number, ratio: number): number {
  return call((): number => engine().f64.isentropicMachFromPressureRatio(gamma, ratio));
}

/** Mach number from isentropic density ratio.
 * @customfunction ISENTROPIC_MACH_FROM_DENSITY_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio Density ratio rho0/rho (no unit), finite and at least 1.
 * @returns Mach number (no unit).
 */
export function isentropic_mach_from_density_ratio(gamma: number, ratio: number): number {
  return call((): number => engine().f64.isentropicMachFromDensityRatio(gamma, ratio));
}

/** Mach number from isentropic area ratio.
 * @customfunction ISENTROPIC_MACH_FROM_AREA_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio Area ratio A/A* (no unit), finite and at least 1.
 * @param regime Branch (no unit): 0 subsonic, 1 supersonic; finite whole number.
 * @returns Mach number (no unit).
 */
export function isentropic_mach_from_area_ratio(
  gamma: number,
  ratio: number,
  regime: number,
): number {
  return call((): number =>
    engine().f64.isentropicMachFromAreaRatio(gamma, ratio, regime as 0 | 1),
  );
}

/** Downstream Mach number across a normal shock.
 * @customfunction NORMAL_SHOCK_MACH
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Upstream Mach number (no unit), finite and at least 1.
 * @returns Downstream Mach number (no unit).
 */
export function normal_shock_mach(gamma: number, mach: number): number {
  return call((): number => engine().f64.normalShockMach(gamma, mach));
}

/** Static pressure ratio p2/p1 across a normal shock.
 * @customfunction NORMAL_SHOCK_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Upstream Mach number (no unit), finite and at least 1.
 * @returns Pressure ratio p2/p1 (no unit).
 */
export function normal_shock_pressure_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.normalShockPressureRatio(gamma, mach));
}

/** Density ratio rho2/rho1 across a normal shock.
 * @customfunction NORMAL_SHOCK_DENSITY_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Upstream Mach number (no unit), finite and at least 1.
 * @returns Density ratio rho2/rho1 (no unit).
 */
export function normal_shock_density_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.normalShockDensityRatio(gamma, mach));
}

/** Static temperature ratio T2/T1 across a normal shock.
 * @customfunction NORMAL_SHOCK_TEMPERATURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Upstream Mach number (no unit), finite and at least 1.
 * @returns Temperature ratio T2/T1 (no unit).
 */
export function normal_shock_temperature_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.normalShockTemperatureRatio(gamma, mach));
}

/** Total pressure ratio p02/p01 across a normal shock.
 * @customfunction NORMAL_SHOCK_TOTAL_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Upstream Mach number (no unit), finite and at least 1.
 * @returns Total pressure ratio p02/p01 (no unit).
 */
export function normal_shock_total_pressure_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.normalShockTotalPressureRatio(gamma, mach));
}

/** Pitot pressure ratio p02/p1 across a normal shock.
 * @customfunction NORMAL_SHOCK_PITOT_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Upstream Mach number (no unit), finite and at least 1.
 * @returns Pitot pressure ratio p02/p1 (no unit).
 */
export function normal_shock_pitot_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.normalShockPitotRatio(gamma, mach));
}

/** Upstream Mach number from normal shock pressure ratio.
 * @customfunction NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio Pressure ratio p2/p1 (no unit), finite and at least 1.
 * @returns Upstream Mach number (no unit).
 */
export function normal_shock_mach_from_pressure_ratio(gamma: number, ratio: number): number {
  return call((): number => engine().f64.normalShockMachFromPressureRatio(gamma, ratio));
}

/** Upstream Mach number from normal shock density ratio.
 * @customfunction NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio Density ratio rho2/rho1 (no unit), finite and at least 1; below (gamma + 1)/(gamma - 1).
 * @returns Upstream Mach number (no unit).
 */
export function normal_shock_mach_from_density_ratio(gamma: number, ratio: number): number {
  return call((): number => engine().f64.normalShockMachFromDensityRatio(gamma, ratio));
}

/** Upstream Mach number from normal shock temperature ratio.
 * @customfunction NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio Temperature ratio T2/T1 (no unit), finite and at least 1.
 * @returns Upstream Mach number (no unit).
 */
export function normal_shock_mach_from_temperature_ratio(gamma: number, ratio: number): number {
  return call((): number => engine().f64.normalShockMachFromTemperatureRatio(gamma, ratio));
}

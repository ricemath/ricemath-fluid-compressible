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

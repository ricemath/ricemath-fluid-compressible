import { call, engine } from "./engine.ts";

// The X28 group (conical shocks, shock polars, reflections and a vibrating gas), over the
// JavaScript package. A function with several results gives one row, which Excel spills.

/** Flow on a cone behind a conical shock (Taylor-Maccoll). The result is one row: cone angle (radians), surface Mach number and pressure ratio p_cone/p1.
 * @customfunction CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @param beta Shock wave angle (radians), finite and greater than 0.
 * @returns Row of results.
 */
export function conical_shock_flow_taylor_maccoll(
  gamma: number,
  mach: number,
  beta: number,
): number[][] {
  return call((): number[][] => [
    Object.values(engine().highSpeed.f64.conicalShockFlowTaylorMaccoll(gamma, mach, beta)),
  ]);
}

/** Largest cone angle with an attached conical shock.
 * @customfunction CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @returns Result (see the description).
 */
export function conical_shock_max_cone_angle_taylor_maccoll(gamma: number, mach: number): number {
  return call((): number =>
    engine().highSpeed.f64.conicalShockMaxConeAngleTaylorMaccoll(gamma, mach),
  );
}

/** Wave angle of a conical shock for a cone angle on the chosen branch.
 * @customfunction CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @param theta Cone angle (radians), finite and at least 0.
 * @param branch Shock branch (no unit): 0 weak, 1 strong; finite whole number.
 * @returns Result (see the description).
 */
export function conical_shock_wave_angle_taylor_maccoll(
  gamma: number,
  mach: number,
  theta: number,
  branch: number,
): number {
  return call((): number =>
    engine().highSpeed.f64.conicalShockWaveAngleTaylorMaccoll(gamma, mach, theta, branch as 0 | 1),
  );
}

/** Velocity components behind an oblique shock on the shock polar. The result is one row: u/V1 and v/V1.
 * @customfunction SHOCK_POLAR_VELOCITY
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @param beta Shock wave angle (radians), finite and greater than 0.
 * @returns Row of results.
 */
export function shock_polar_velocity(gamma: number, mach: number, beta: number): number[][] {
  return call((): number[][] => [
    Object.values(engine().highSpeed.f64.shockPolarVelocity(gamma, mach, beta)),
  ]);
}

/** Deflection and pressure ratio on the shock polar. The result is one row: deflection (radians) and p2/p1.
 * @customfunction SHOCK_POLAR_PRESSURE
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @param beta Shock wave angle (radians), finite and greater than 0.
 * @returns Row of results.
 */
export function shock_polar_pressure(gamma: number, mach: number, beta: number): number[][] {
  return call((): number[][] => [
    Object.values(engine().highSpeed.f64.shockPolarPressure(gamma, mach, beta)),
  ]);
}

/** State after the regular reflection of an oblique shock. The result is one row: deflection, intermediate Mach, reflected wave angle, wall angle, downstream Mach and p3/p1.
 * @customfunction OBLIQUE_SHOCK_REGULAR_REFLECTION
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @param beta Incident wave angle (radians), finite and greater than 0.
 * @param branch Shock branch (no unit): 0 weak, 1 strong; finite whole number.
 * @returns Row of results.
 */
export function oblique_shock_regular_reflection(
  gamma: number,
  mach: number,
  beta: number,
  branch: number,
): number[][] {
  return call((): number[][] => [
    Object.values(
      engine().highSpeed.f64.obliqueShockRegularReflection(gamma, mach, beta, branch as 0 | 1),
    ),
  ]);
}

/** Pressure ratio after a moving shock reflects from a closed end.
 * @customfunction END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @returns Result (see the description).
 */
export function end_wall_reflected_shock_pressure_ratio(gamma: number, mach: number): number {
  return call((): number => engine().highSpeed.f64.endWallReflectedShockPressureRatio(gamma, mach));
}

/** Ratio of specific heats of a vibrating gas.
 * @customfunction VIBRATIONAL_GAMMA
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param theta_v Vibrational temperature (kelvin), finite and greater than 0.
 * @param temperature Static temperature (kelvin), finite and greater than 0.
 * @returns Result (see the description).
 */
export function vibrational_gamma(gamma: number, theta_v: number, temperature: number): number {
  return call((): number => engine().highSpeed.f64.vibrationalGamma(gamma, theta_v, temperature));
}

/** Mach number of a vibrating gas in isentropic flow.
 * @customfunction VIBRATIONAL_ISENTROPIC_MACH
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param theta_v Vibrational temperature (kelvin), finite and greater than 0.
 * @param total_temperature Total temperature (kelvin), finite and greater than 0.
 * @param temperature Static temperature (kelvin), finite and greater than 0.
 * @returns Result (see the description).
 */
export function vibrational_isentropic_mach(
  gamma: number,
  theta_v: number,
  total_temperature: number,
  temperature: number,
): number {
  return call((): number =>
    engine().highSpeed.f64.vibrationalIsentropicMach(
      gamma,
      theta_v,
      total_temperature,
      temperature,
    ),
  );
}

/** Pressure ratio of a vibrating gas in isentropic flow.
 * @customfunction VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param theta_v Vibrational temperature (kelvin), finite and greater than 0.
 * @param total_temperature Total temperature (kelvin), finite and greater than 0.
 * @param temperature Static temperature (kelvin), finite and greater than 0.
 * @returns Result (see the description).
 */
export function vibrational_isentropic_pressure_ratio(
  gamma: number,
  theta_v: number,
  total_temperature: number,
  temperature: number,
): number {
  return call((): number =>
    engine().highSpeed.f64.vibrationalIsentropicPressureRatio(
      gamma,
      theta_v,
      total_temperature,
      temperature,
    ),
  );
}

/** Normal shock in a vibrating gas. The result is one row: pressure, density and temperature ratios.
 * @customfunction VIBRATIONAL_NORMAL_SHOCK
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param theta_v Vibrational temperature (kelvin), finite and greater than 0.
 * @param mach Mach number (no unit), finite and at least 1.
 * @param temperature Static temperature (kelvin), finite and greater than 0.
 * @returns Row of results.
 */
export function vibrational_normal_shock(
  gamma: number,
  theta_v: number,
  mach: number,
  temperature: number,
): number[][] {
  return call((): number[][] => [
    Object.values(engine().highSpeed.f64.vibrationalNormalShock(gamma, theta_v, mach, temperature)),
  ]);
}

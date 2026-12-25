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

/** Upstream Mach number from downstream Mach.
 * @customfunction NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach2 Downstream Mach (no unit), finite, sqrt((gamma - 1)/(2 gamma)) < mach2 <= 1.
 * @returns Upstream Mach number (no unit).
 */
export function normal_shock_mach_from_downstream_mach(gamma: number, mach2: number): number {
  return call((): number => engine().f64.normalShockMachFromDownstreamMach(gamma, mach2));
}
/** Upstream Mach number from normal shock total pressure loss.
 * @customfunction NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio Total pressure ratio p02/p01 (no unit), finite, 0 < ratio <= 1.
 * @returns Upstream Mach number (no unit).
 */
export function normal_shock_mach_from_total_pressure_ratio(gamma: number, ratio: number): number {
  return call((): number => engine().f64.normalShockMachFromTotalPressureRatio(gamma, ratio));
}
/** Flow deflection from an oblique shock wave angle.
 * @customfunction OBLIQUE_SHOCK_DEFLECTION
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @param beta Wave angle (radians), finite, 0 < beta <= pi/2 and mach sin(beta) >= 1.
 * @returns Deflection (radians).
 */
export function oblique_shock_deflection(gamma: number, mach: number, beta: number): number {
  return call((): number => engine().f64.obliqueShockDeflection(gamma, mach, beta));
}
/** Downstream Mach number from an oblique shock wave angle.
 * @customfunction OBLIQUE_SHOCK_DOWNSTREAM_MACH
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @param beta Wave angle (radians), finite, 0 < beta <= pi/2 and mach sin(beta) >= 1.
 * @returns Downstream Mach number (no unit).
 */
export function oblique_shock_downstream_mach(gamma: number, mach: number, beta: number): number {
  return call((): number => engine().f64.obliqueShockDownstreamMach(gamma, mach, beta));
}
/** Maximum attached oblique shock deflection.
 * @customfunction OBLIQUE_SHOCK_MAX_DEFLECTION
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @returns Deflection (radians).
 */
export function oblique_shock_max_deflection(gamma: number, mach: number): number {
  return call((): number => engine().f64.obliqueShockMaxDeflection(gamma, mach));
}
/** Wave angle at maximum attached oblique shock deflection.
 * @customfunction OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @returns Wave angle (radians).
 */
export function oblique_shock_max_deflection_wave_angle(gamma: number, mach: number): number {
  return call((): number => engine().f64.obliqueShockMaxDeflectionWaveAngle(gamma, mach));
}
/** Oblique shock wave angle where downstream Mach is 1.
 * @customfunction OBLIQUE_SHOCK_SONIC_WAVE_ANGLE
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @returns Wave angle (radians).
 */
export function oblique_shock_sonic_wave_angle(gamma: number, mach: number): number {
  return call((): number => engine().f64.obliqueShockSonicWaveAngle(gamma, mach));
}
/** Oblique shock deflection where downstream Mach is 1.
 * @customfunction OBLIQUE_SHOCK_SONIC_DEFLECTION
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @returns Deflection (radians).
 */
export function oblique_shock_sonic_deflection(gamma: number, mach: number): number {
  return call((): number => engine().f64.obliqueShockSonicDeflection(gamma, mach));
}
/** Wave angle for an attached oblique shock on the chosen branch.
 * @customfunction OBLIQUE_SHOCK_WAVE_ANGLE
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @param theta Deflection (radians), finite, at least 0, at most oblique_shock_max_deflection.
 * @param branch Shock branch (no unit): 0 weak, 1 strong; finite whole number.
 * @returns Wave angle (radians).
 */
export function oblique_shock_wave_angle(
  gamma: number,
  mach: number,
  theta: number,
  branch: number,
): number {
  return call((): number =>
    engine().f64.obliqueShockWaveAngle(gamma, mach, theta, branch as 0 | 1),
  );
}
/** Prandtl-Meyer angle from Mach number.
 * @customfunction PRANDTL_MEYER_ANGLE
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @returns Prandtl-Meyer angle (radians).
 */
export function prandtl_meyer_angle(gamma: number, mach: number): number {
  return call((): number => engine().f64.prandtlMeyerAngle(gamma, mach));
}
/** Limiting Prandtl-Meyer angle at infinite Mach number.
 * @customfunction PRANDTL_MEYER_MAX_ANGLE
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @returns Limiting angle (radians).
 */
export function prandtl_meyer_max_angle(gamma: number): number {
  return call((): number => engine().f64.prandtlMeyerMaxAngle(gamma));
}
/** Mach number from the Prandtl-Meyer angle.
 * @customfunction PRANDTL_MEYER_MACH
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param nu Angle (radians), finite, at least 0 and below prandtl_meyer_max_angle.
 * @returns Mach number (no unit).
 */
export function prandtl_meyer_mach(gamma: number, nu: number): number {
  return call((): number => engine().f64.prandtlMeyerMach(gamma, nu));
}
/** Mach number after an expansion turn.
 * @customfunction EXPANSION_FAN_MACH
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 1.
 * @param turn Turn (radians), finite, at least 0; prandtl_meyer_angle + turn below its limit.
 * @returns Mach number after expansion (no unit).
 */
export function expansion_fan_mach(gamma: number, mach: number, turn: number): number {
  return call((): number => engine().f64.expansionFanMach(gamma, mach, turn));
}
/** Mach wave angle to the local flow.
 * @customfunction MACH_ANGLE
 * @param mach Mach number (no unit), finite and at least 1.
 * @returns Mach angle (radians).
 */
export function mach_angle(mach: number): number {
  return call((): number => engine().f64.machAngle(mach));
}
/** Static pressure p/p* in Rayleigh flow.
 * @customfunction RAYLEIGH_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 0.
 * @returns Static pressure p/p* (no unit).
 */
export function rayleigh_pressure_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.rayleighPressureRatio(gamma, mach));
}
/** Static temperature T/T* in Rayleigh flow.
 * @customfunction RAYLEIGH_TEMPERATURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 0.
 * @returns Static temperature T/T* (no unit).
 */
export function rayleigh_temperature_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.rayleighTemperatureRatio(gamma, mach));
}
/** Density rho/rho* in Rayleigh flow.
 * @customfunction RAYLEIGH_DENSITY_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and greater than 0.
 * @returns Density rho/rho* (no unit).
 */
export function rayleigh_density_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.rayleighDensityRatio(gamma, mach));
}
/** Velocity V/V* in Rayleigh flow.
 * @customfunction RAYLEIGH_VELOCITY_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 0.
 * @returns Velocity V/V* (no unit).
 */
export function rayleigh_velocity_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.rayleighVelocityRatio(gamma, mach));
}
/** Stagnation temperature T0/T0* in Rayleigh flow.
 * @customfunction RAYLEIGH_TOTAL_TEMPERATURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 0.
 * @returns Stagnation temperature T0/T0* (no unit).
 */
export function rayleigh_total_temperature_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.rayleighTotalTemperatureRatio(gamma, mach));
}
/** Stagnation pressure p0/p0* in Rayleigh flow.
 * @customfunction RAYLEIGH_TOTAL_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param mach Mach number (no unit), finite and at least 0.
 * @returns Stagnation pressure p0/p0* (no unit).
 */
export function rayleigh_total_pressure_ratio(gamma: number, mach: number): number {
  return call((): number => engine().f64.rayleighTotalPressureRatio(gamma, mach));
}
/** Mach number from Rayleigh stagnation temperature on the chosen branch.
 * @customfunction RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio T0/T0* (no unit), finite, in [0, 1]; supersonic: ((gamma^2 - 1)/gamma^2, 1].
 * @param regime Branch (no unit): 0 subsonic, 1 supersonic; finite whole number.
 * @returns Mach number (no unit).
 */
export function rayleigh_mach_from_total_temperature_ratio(
  gamma: number,
  ratio: number,
  regime: number,
): number {
  return call((): number =>
    engine().f64.rayleighMachFromTotalTemperatureRatio(gamma, ratio, regime as 0 | 1),
  );
}
/** Mach number from Rayleigh stagnation pressure on the chosen branch.
 * @customfunction RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio p0/p0* (no unit), finite, at least 1; subsonic: at most the ratio at Mach 0.
 * @param regime Branch (no unit): 0 subsonic, 1 supersonic; finite whole number.
 * @returns Mach number (no unit).
 */
export function rayleigh_mach_from_total_pressure_ratio(
  gamma: number,
  ratio: number,
  regime: number,
): number {
  return call((): number =>
    engine().f64.rayleighMachFromTotalPressureRatio(gamma, ratio, regime as 0 | 1),
  );
}
/** Mach number from Rayleigh static pressure.
 * @customfunction RAYLEIGH_MACH_FROM_PRESSURE_RATIO
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param ratio p/p* (no unit), finite, 0 < ratio <= gamma + 1.
 * @returns Mach number (no unit).
 */
export function rayleigh_mach_from_pressure_ratio(gamma: number, ratio: number): number {
  return call((): number => engine().f64.rayleighMachFromPressureRatio(gamma, ratio));
}
/** Pressure ratio p1/p2* at which isothermal pipe flow chokes.
 * @customfunction ISOTHERMAL_CHOKE_PRESSURE_RATIO
 * @param loss Loss number f L / D with the Darcy friction factor (no unit), finite and at least 0.
 * @returns Pressure ratio p1/p2* (no unit), at least 1.
 */
export function isothermal_choke_pressure_ratio(loss: number): number {
  return call((): number => engine().pipeFlow.f64.isothermalChokePressureRatio(loss));
}
/** Isothermal gas flow in a pipe with friction: mass flux, outlet pressure and choked flag in one row.
 * @customfunction ISOTHERMAL_MASS_FLUX
 * @param p1 Inlet pressure (Pa), finite and greater than 0.
 * @param p2 Outlet pressure (Pa), finite, greater than 0 and at most p1.
 * @param temperature Gas temperature (K), finite and greater than 0.
 * @param gas_constant Specific gas constant (J kg^-1 K^-1), finite and greater than 0.
 * @param friction_factor Darcy friction factor (no unit), finite and greater than 0.
 * @param length Pipe length (m), finite and greater than 0.
 * @param diameter Inner diameter (m), finite and greater than 0.
 * @returns One row: mass flux G (kg/(m^2 s)), outlet pressure (Pa), choked (1 if choked, else 0).
 */
export function isothermal_mass_flux(
  p1: number,
  p2: number,
  temperature: number,
  gas_constant: number,
  friction_factor: number,
  length: number,
  diameter: number,
): number[][] {
  return call((): number[][] => {
    const flow = engine().pipeFlow.f64.isothermalMassFlux(
      p1,
      p2,
      temperature,
      gas_constant,
      friction_factor,
      length,
      diameter,
    );
    return [[flow.massFlux, flow.outletPressure, flow.choked ? 1 : 0]];
  });
}
/** Outlet pressure of isothermal pipe flow for a given inlet pressure and mass flux.
 * @customfunction ISOTHERMAL_OUTLET_PRESSURE
 * @param p1 Inlet pressure (Pa), finite and greater than 0.
 * @param mass_flux Mass flux G (kg m^-2 s^-1), finite, at least 0 and at most the choked maximum.
 * @param temperature Gas temperature (K), finite and greater than 0.
 * @param gas_constant Specific gas constant (J kg^-1 K^-1), finite and greater than 0.
 * @param friction_factor Darcy friction factor (no unit), finite and greater than 0.
 * @param length Pipe length (m), finite and greater than 0.
 * @param diameter Inner diameter (m), finite and greater than 0.
 * @returns Outlet pressure (Pa).
 */
export function isothermal_outlet_pressure(
  p1: number,
  mass_flux: number,
  temperature: number,
  gas_constant: number,
  friction_factor: number,
  length: number,
  diameter: number,
): number {
  return call((): number =>
    engine().pipeFlow.f64.isothermalOutletPressure(
      p1,
      mass_flux,
      temperature,
      gas_constant,
      friction_factor,
      length,
      diameter,
    ),
  );
}
/** Inlet pressure of isothermal pipe flow for a given outlet pressure and mass flux.
 * @customfunction ISOTHERMAL_INLET_PRESSURE
 * @param p2 Outlet pressure (Pa), finite and greater than 0.
 * @param mass_flux Mass flux G (kg m^-2 s^-1), finite and at least 0; the outlet speed stays below sqrt(R T).
 * @param temperature Gas temperature (K), finite and greater than 0.
 * @param gas_constant Specific gas constant (J kg^-1 K^-1), finite and greater than 0.
 * @param friction_factor Darcy friction factor (no unit), finite and greater than 0.
 * @param length Pipe length (m), finite and greater than 0.
 * @param diameter Inner diameter (m), finite and greater than 0.
 * @returns Inlet pressure (Pa).
 */
export function isothermal_inlet_pressure(
  p2: number,
  mass_flux: number,
  temperature: number,
  gas_constant: number,
  friction_factor: number,
  length: number,
  diameter: number,
): number {
  return call((): number =>
    engine().pipeFlow.f64.isothermalInletPressure(
      p2,
      mass_flux,
      temperature,
      gas_constant,
      friction_factor,
      length,
      diameter,
    ),
  );
}
/** Adiabatic (Fanno) subsonic gas flow in a pipe: mass flux, Mach numbers, outlet state and choked flag in one row.
 * @customfunction ADIABATIC_MASS_FLUX
 * @param gamma Ratio of specific heats (no unit), finite and greater than 1.
 * @param p1 Inlet pressure (Pa), finite and greater than 0.
 * @param t1 Inlet temperature (K), finite and greater than 0.
 * @param p2 Outlet pressure (Pa), finite, greater than 0 and at most p1.
 * @param gas_constant Specific gas constant (J kg^-1 K^-1), finite and greater than 0.
 * @param loss Loss number f L / D with the Darcy friction factor (no unit), finite and greater than 0.
 * @returns One row: mass flux G (kg/(m^2 s)), Mach 1, Mach 2, outlet temperature (K), outlet pressure (Pa), choked (1 or 0).
 */
export function adiabatic_mass_flux(
  gamma: number,
  p1: number,
  t1: number,
  p2: number,
  gas_constant: number,
  loss: number,
): number[][] {
  return call((): number[][] => {
    const flow = engine().pipeFlow.f64.adiabaticMassFlux(gamma, p1, t1, p2, gas_constant, loss);
    return [
      [
        flow.massFlux,
        flow.mach1,
        flow.mach2,
        flow.temperature2,
        flow.outletPressure,
        flow.choked ? 1 : 0,
      ],
    ];
  });
}
/** Volume flow of an ideal gas at a reference state from a mass flow.
 * @customfunction VOLUMETRIC_FLOW_AT_REFERENCE
 * @param mass_flow Mass flow (kg/s), finite and at least 0.
 * @param gas_constant Specific gas constant (J kg^-1 K^-1), finite and greater than 0.
 * @param reference_pressure Reference pressure (Pa), finite and greater than 0.
 * @param reference_temperature Reference temperature (K), finite and greater than 0.
 * @returns Volume flow (m^3/s).
 */
export function volumetric_flow_at_reference(
  mass_flow: number,
  gas_constant: number,
  reference_pressure: number,
  reference_temperature: number,
): number {
  return call((): number =>
    engine().pipeFlow.f64.volumetricFlowAtReference(
      mass_flow,
      gas_constant,
      reference_pressure,
      reference_temperature,
    ),
  );
}

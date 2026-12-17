# Made by r/tools/generate.py. Do not edit.

isentropic_temperature_ratio <- function(gamma, mach) {
  rm_result(.Call(r_isentropic_temperature_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_temperature_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_isentropic_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_pressure_ratio <- function(gamma, mach) {
  rm_result(.Call(r_isentropic_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_pressure_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_isentropic_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_density_ratio <- function(gamma, mach) {
  rm_result(.Call(r_isentropic_density_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_density_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_isentropic_density_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_area_ratio <- function(gamma, mach) {
  rm_result(.Call(r_isentropic_area_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_area_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_isentropic_area_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_mach_from_temperature_ratio <- function(gamma, ratio) {
  rm_result(.Call(r_isentropic_mach_from_temperature_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

isentropic_mach_from_temperature_ratio_f32 <- function(gamma, ratio) {
  rm_result(.Call(r_isentropic_mach_from_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

isentropic_mach_from_pressure_ratio <- function(gamma, ratio) {
  rm_result(.Call(r_isentropic_mach_from_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

isentropic_mach_from_pressure_ratio_f32 <- function(gamma, ratio) {
  rm_result(.Call(r_isentropic_mach_from_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

isentropic_mach_from_density_ratio <- function(gamma, ratio) {
  rm_result(.Call(r_isentropic_mach_from_density_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

isentropic_mach_from_density_ratio_f32 <- function(gamma, ratio) {
  rm_result(.Call(r_isentropic_mach_from_density_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

isentropic_mach_from_area_ratio <- function(gamma, ratio, regime) {
  rm_result(.Call(r_isentropic_mach_from_area_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

isentropic_mach_from_area_ratio_f32 <- function(gamma, ratio, regime) {
  rm_result(.Call(r_isentropic_mach_from_area_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

normal_shock_mach <- function(gamma, mach) {
  rm_result(.Call(r_normal_shock_mach, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_mach_f32 <- function(gamma, mach) {
  rm_result(.Call(r_normal_shock_mach_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_pressure_ratio <- function(gamma, mach) {
  rm_result(.Call(r_normal_shock_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_pressure_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_normal_shock_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_density_ratio <- function(gamma, mach) {
  rm_result(.Call(r_normal_shock_density_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_density_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_normal_shock_density_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_temperature_ratio <- function(gamma, mach) {
  rm_result(.Call(r_normal_shock_temperature_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_temperature_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_normal_shock_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_total_pressure_ratio <- function(gamma, mach) {
  rm_result(.Call(r_normal_shock_total_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_total_pressure_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_normal_shock_total_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_pitot_ratio <- function(gamma, mach) {
  rm_result(.Call(r_normal_shock_pitot_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_pitot_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_normal_shock_pitot_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_deflection <- function(gamma, mach, beta) {
  rm_result(.Call(r_oblique_shock_deflection, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta"))
}

oblique_shock_deflection_f32 <- function(gamma, mach, beta) {
  rm_result(.Call(r_oblique_shock_deflection_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta"))
}

oblique_shock_downstream_mach <- function(gamma, mach, beta) {
  rm_result(.Call(r_oblique_shock_downstream_mach, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta"))
}

oblique_shock_downstream_mach_f32 <- function(gamma, mach, beta) {
  rm_result(.Call(r_oblique_shock_downstream_mach_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta"))
}

oblique_shock_max_deflection <- function(gamma, mach) {
  rm_result(.Call(r_oblique_shock_max_deflection, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_max_deflection_f32 <- function(gamma, mach) {
  rm_result(.Call(r_oblique_shock_max_deflection_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_max_deflection_wave_angle <- function(gamma, mach) {
  rm_result(.Call(r_oblique_shock_max_deflection_wave_angle, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_max_deflection_wave_angle_f32 <- function(gamma, mach) {
  rm_result(.Call(r_oblique_shock_max_deflection_wave_angle_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_sonic_wave_angle <- function(gamma, mach) {
  rm_result(.Call(r_oblique_shock_sonic_wave_angle, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_sonic_wave_angle_f32 <- function(gamma, mach) {
  rm_result(.Call(r_oblique_shock_sonic_wave_angle_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_sonic_deflection <- function(gamma, mach) {
  rm_result(.Call(r_oblique_shock_sonic_deflection, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_sonic_deflection_f32 <- function(gamma, mach) {
  rm_result(.Call(r_oblique_shock_sonic_deflection_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

prandtl_meyer_angle <- function(gamma, mach) {
  rm_result(.Call(r_prandtl_meyer_angle, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

prandtl_meyer_angle_f32 <- function(gamma, mach) {
  rm_result(.Call(r_prandtl_meyer_angle_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

prandtl_meyer_max_angle <- function(gamma) {
  rm_result(.Call(r_prandtl_meyer_max_angle, rm_number(gamma, "gamma")), c("gamma"))
}

prandtl_meyer_max_angle_f32 <- function(gamma) {
  rm_result(.Call(r_prandtl_meyer_max_angle_f32, rm_number(gamma, "gamma")), c("gamma"))
}

prandtl_meyer_mach <- function(gamma, nu) {
  rm_result(.Call(r_prandtl_meyer_mach, rm_number(gamma, "gamma"), rm_number(nu, "nu")), c("gamma", "nu"))
}

prandtl_meyer_mach_f32 <- function(gamma, nu) {
  rm_result(.Call(r_prandtl_meyer_mach_f32, rm_number(gamma, "gamma"), rm_number(nu, "nu")), c("gamma", "nu"))
}

expansion_fan_mach <- function(gamma, mach, turn) {
  rm_result(.Call(r_expansion_fan_mach, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(turn, "turn")), c("gamma", "mach", "turn"))
}

expansion_fan_mach_f32 <- function(gamma, mach, turn) {
  rm_result(.Call(r_expansion_fan_mach_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(turn, "turn")), c("gamma", "mach", "turn"))
}

mach_angle <- function(mach) {
  rm_result(.Call(r_mach_angle, rm_number(mach, "mach")), c("mach"))
}

mach_angle_f32 <- function(mach) {
  rm_result(.Call(r_mach_angle_f32, rm_number(mach, "mach")), c("mach"))
}

fanno_temperature_ratio <- function(gamma, mach) {
  rm_result(.Call(r_fanno_temperature_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_temperature_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_fanno_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_pressure_ratio <- function(gamma, mach) {
  rm_result(.Call(r_fanno_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_pressure_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_fanno_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_density_ratio <- function(gamma, mach) {
  rm_result(.Call(r_fanno_density_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_density_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_fanno_density_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_velocity_ratio <- function(gamma, mach) {
  rm_result(.Call(r_fanno_velocity_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_velocity_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_fanno_velocity_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_total_pressure_ratio <- function(gamma, mach) {
  rm_result(.Call(r_fanno_total_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_total_pressure_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_fanno_total_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_friction_parameter <- function(gamma, mach) {
  rm_result(.Call(r_fanno_friction_parameter, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_friction_parameter_f32 <- function(gamma, mach) {
  rm_result(.Call(r_fanno_friction_parameter_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_pressure_ratio <- function(gamma, mach) {
  rm_result(.Call(r_rayleigh_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_pressure_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_rayleigh_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_temperature_ratio <- function(gamma, mach) {
  rm_result(.Call(r_rayleigh_temperature_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_temperature_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_rayleigh_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_density_ratio <- function(gamma, mach) {
  rm_result(.Call(r_rayleigh_density_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_density_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_rayleigh_density_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_velocity_ratio <- function(gamma, mach) {
  rm_result(.Call(r_rayleigh_velocity_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_velocity_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_rayleigh_velocity_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_total_temperature_ratio <- function(gamma, mach) {
  rm_result(.Call(r_rayleigh_total_temperature_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_total_temperature_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_rayleigh_total_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_total_pressure_ratio <- function(gamma, mach) {
  rm_result(.Call(r_rayleigh_total_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_total_pressure_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_rayleigh_total_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_mach_from_pressure_ratio <- function(gamma, ratio) {
  rm_result(.Call(r_normal_shock_mach_from_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_pressure_ratio_f32 <- function(gamma, ratio) {
  rm_result(.Call(r_normal_shock_mach_from_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_density_ratio <- function(gamma, ratio) {
  rm_result(.Call(r_normal_shock_mach_from_density_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_density_ratio_f32 <- function(gamma, ratio) {
  rm_result(.Call(r_normal_shock_mach_from_density_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_temperature_ratio <- function(gamma, ratio) {
  rm_result(.Call(r_normal_shock_mach_from_temperature_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_temperature_ratio_f32 <- function(gamma, ratio) {
  rm_result(.Call(r_normal_shock_mach_from_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_total_pressure_ratio <- function(gamma, ratio) {
  rm_result(.Call(r_normal_shock_mach_from_total_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_total_pressure_ratio_f32 <- function(gamma, ratio) {
  rm_result(.Call(r_normal_shock_mach_from_total_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_downstream_mach <- function(gamma, mach2) {
  rm_result(.Call(r_normal_shock_mach_from_downstream_mach, rm_number(gamma, "gamma"), rm_number(mach2, "mach2")), c("gamma", "mach2"))
}

normal_shock_mach_from_downstream_mach_f32 <- function(gamma, mach2) {
  rm_result(.Call(r_normal_shock_mach_from_downstream_mach_f32, rm_number(gamma, "gamma"), rm_number(mach2, "mach2")), c("gamma", "mach2"))
}

fanno_mach_from_temperature_ratio <- function(gamma, ratio) {
  rm_result(.Call(r_fanno_mach_from_temperature_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

fanno_mach_from_temperature_ratio_f32 <- function(gamma, ratio) {
  rm_result(.Call(r_fanno_mach_from_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

fanno_mach_from_pressure_ratio <- function(gamma, ratio) {
  rm_result(.Call(r_fanno_mach_from_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

fanno_mach_from_pressure_ratio_f32 <- function(gamma, ratio) {
  rm_result(.Call(r_fanno_mach_from_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

rayleigh_mach_from_pressure_ratio <- function(gamma, ratio) {
  rm_result(.Call(r_rayleigh_mach_from_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

rayleigh_mach_from_pressure_ratio_f32 <- function(gamma, ratio) {
  rm_result(.Call(r_rayleigh_mach_from_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

fanno_mach_from_friction_parameter <- function(gamma, value, regime) {
  rm_result(.Call(r_fanno_mach_from_friction_parameter, rm_number(gamma, "gamma"), rm_number(value, "value"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "value", "regime"))
}

fanno_mach_from_friction_parameter_f32 <- function(gamma, value, regime) {
  rm_result(.Call(r_fanno_mach_from_friction_parameter_f32, rm_number(gamma, "gamma"), rm_number(value, "value"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "value", "regime"))
}

fanno_mach_from_total_pressure_ratio <- function(gamma, ratio, regime) {
  rm_result(.Call(r_fanno_mach_from_total_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

fanno_mach_from_total_pressure_ratio_f32 <- function(gamma, ratio, regime) {
  rm_result(.Call(r_fanno_mach_from_total_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

rayleigh_mach_from_total_temperature_ratio <- function(gamma, ratio, regime) {
  rm_result(.Call(r_rayleigh_mach_from_total_temperature_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

rayleigh_mach_from_total_temperature_ratio_f32 <- function(gamma, ratio, regime) {
  rm_result(.Call(r_rayleigh_mach_from_total_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

rayleigh_mach_from_total_pressure_ratio <- function(gamma, ratio, regime) {
  rm_result(.Call(r_rayleigh_mach_from_total_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

rayleigh_mach_from_total_pressure_ratio_f32 <- function(gamma, ratio, regime) {
  rm_result(.Call(r_rayleigh_mach_from_total_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

oblique_shock_wave_angle <- function(gamma, mach, theta, branch) {
  rm_result(.Call(r_oblique_shock_wave_angle, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(theta, "theta"), rm_choice(branch, "branch", c("weak", "strong"))), c("gamma", "mach", "theta", "branch"))
}

oblique_shock_wave_angle_f32 <- function(gamma, mach, theta, branch) {
  rm_result(.Call(r_oblique_shock_wave_angle_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(theta, "theta"), rm_choice(branch, "branch", c("weak", "strong"))), c("gamma", "mach", "theta", "branch"))
}

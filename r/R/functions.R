# Made by r/tools/generate.py. Do not edit.

isentropic_temperature_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_isentropic_temperature_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_isentropic_temperature_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_temperature_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_isentropic_temperature_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_isentropic_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_pressure_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_isentropic_pressure_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_isentropic_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_pressure_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_isentropic_pressure_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_isentropic_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_density_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_isentropic_density_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_isentropic_density_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_density_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_isentropic_density_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_isentropic_density_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_area_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_isentropic_area_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_isentropic_area_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_area_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_isentropic_area_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_isentropic_area_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

isentropic_mach_from_temperature_ratio <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_isentropic_mach_from_temperature_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_isentropic_mach_from_temperature_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

isentropic_mach_from_temperature_ratio_f32 <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_isentropic_mach_from_temperature_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_isentropic_mach_from_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

isentropic_mach_from_pressure_ratio <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_isentropic_mach_from_pressure_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_isentropic_mach_from_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

isentropic_mach_from_pressure_ratio_f32 <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_isentropic_mach_from_pressure_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_isentropic_mach_from_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

isentropic_mach_from_density_ratio <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_isentropic_mach_from_density_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_isentropic_mach_from_density_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

isentropic_mach_from_density_ratio_f32 <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_isentropic_mach_from_density_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_isentropic_mach_from_density_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

isentropic_mach_from_area_ratio <- function(gamma, ratio, regime) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_isentropic_mach_from_area_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list(rm_choice(regime, "regime", c("subsonic", "supersonic")))))
  }
  rm_result(.Call(r_isentropic_mach_from_area_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

isentropic_mach_from_area_ratio_f32 <- function(gamma, ratio, regime) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_isentropic_mach_from_area_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list(rm_choice(regime, "regime", c("subsonic", "supersonic")))))
  }
  rm_result(.Call(r_isentropic_mach_from_area_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

normal_shock_mach <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_normal_shock_mach_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_normal_shock_mach, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_mach_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_normal_shock_mach_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_normal_shock_mach_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_pressure_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_normal_shock_pressure_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_normal_shock_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_pressure_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_normal_shock_pressure_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_normal_shock_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_density_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_normal_shock_density_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_normal_shock_density_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_density_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_normal_shock_density_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_normal_shock_density_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_temperature_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_normal_shock_temperature_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_normal_shock_temperature_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_temperature_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_normal_shock_temperature_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_normal_shock_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_total_pressure_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_normal_shock_total_pressure_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_normal_shock_total_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_total_pressure_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_normal_shock_total_pressure_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_normal_shock_total_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_pitot_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_normal_shock_pitot_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_normal_shock_pitot_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_pitot_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_normal_shock_pitot_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_normal_shock_pitot_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_deflection <- function(gamma, mach, beta) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach) || is.object(beta) || is.list(beta)) {
    return(rm_propagate(r_oblique_shock_deflection_propagate, c("gamma", "mach", "beta"'), list('gamma, mach, beta), list()))
  }
  rm_result(.Call(r_oblique_shock_deflection, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta"))
}

oblique_shock_deflection_f32 <- function(gamma, mach, beta) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach) || is.object(beta) || is.list(beta)) {
    return(rm_propagate(r_oblique_shock_deflection_f32_propagate, c("gamma", "mach", "beta"'), list('gamma, mach, beta), list()))
  }
  rm_result(.Call(r_oblique_shock_deflection_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta"))
}

oblique_shock_downstream_mach <- function(gamma, mach, beta) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach) || is.object(beta) || is.list(beta)) {
    return(rm_propagate(r_oblique_shock_downstream_mach_propagate, c("gamma", "mach", "beta"'), list('gamma, mach, beta), list()))
  }
  rm_result(.Call(r_oblique_shock_downstream_mach, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta"))
}

oblique_shock_downstream_mach_f32 <- function(gamma, mach, beta) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach) || is.object(beta) || is.list(beta)) {
    return(rm_propagate(r_oblique_shock_downstream_mach_f32_propagate, c("gamma", "mach", "beta"'), list('gamma, mach, beta), list()))
  }
  rm_result(.Call(r_oblique_shock_downstream_mach_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta"))
}

oblique_shock_max_deflection <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_oblique_shock_max_deflection_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_oblique_shock_max_deflection, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_max_deflection_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_oblique_shock_max_deflection_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_oblique_shock_max_deflection_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_max_deflection_wave_angle <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_oblique_shock_max_deflection_wave_angle_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_oblique_shock_max_deflection_wave_angle, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_max_deflection_wave_angle_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_oblique_shock_max_deflection_wave_angle_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_oblique_shock_max_deflection_wave_angle_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_sonic_wave_angle <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_oblique_shock_sonic_wave_angle_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_oblique_shock_sonic_wave_angle, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_sonic_wave_angle_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_oblique_shock_sonic_wave_angle_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_oblique_shock_sonic_wave_angle_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_sonic_deflection <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_oblique_shock_sonic_deflection_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_oblique_shock_sonic_deflection, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

oblique_shock_sonic_deflection_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_oblique_shock_sonic_deflection_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_oblique_shock_sonic_deflection_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

prandtl_meyer_angle <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_prandtl_meyer_angle_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_prandtl_meyer_angle, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

prandtl_meyer_angle_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_prandtl_meyer_angle_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_prandtl_meyer_angle_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

prandtl_meyer_max_angle <- function(gamma) {
  if (is.object(gamma) || is.list(gamma)) {
    return(rm_propagate(r_prandtl_meyer_max_angle_propagate, c("gamma"'), list('gamma), list()))
  }
  rm_result(.Call(r_prandtl_meyer_max_angle, rm_number(gamma, "gamma")), c("gamma"))
}

prandtl_meyer_max_angle_f32 <- function(gamma) {
  if (is.object(gamma) || is.list(gamma)) {
    return(rm_propagate(r_prandtl_meyer_max_angle_f32_propagate, c("gamma"'), list('gamma), list()))
  }
  rm_result(.Call(r_prandtl_meyer_max_angle_f32, rm_number(gamma, "gamma")), c("gamma"))
}

prandtl_meyer_mach <- function(gamma, nu) {
  if (is.object(gamma) || is.list(gamma) || is.object(nu) || is.list(nu)) {
    return(rm_propagate(r_prandtl_meyer_mach_propagate, c("gamma", "nu"'), list('gamma, nu), list()))
  }
  rm_result(.Call(r_prandtl_meyer_mach, rm_number(gamma, "gamma"), rm_number(nu, "nu")), c("gamma", "nu"))
}

prandtl_meyer_mach_f32 <- function(gamma, nu) {
  if (is.object(gamma) || is.list(gamma) || is.object(nu) || is.list(nu)) {
    return(rm_propagate(r_prandtl_meyer_mach_f32_propagate, c("gamma", "nu"'), list('gamma, nu), list()))
  }
  rm_result(.Call(r_prandtl_meyer_mach_f32, rm_number(gamma, "gamma"), rm_number(nu, "nu")), c("gamma", "nu"))
}

expansion_fan_mach <- function(gamma, mach, turn) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach) || is.object(turn) || is.list(turn)) {
    return(rm_propagate(r_expansion_fan_mach_propagate, c("gamma", "mach", "turn"'), list('gamma, mach, turn), list()))
  }
  rm_result(.Call(r_expansion_fan_mach, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(turn, "turn")), c("gamma", "mach", "turn"))
}

expansion_fan_mach_f32 <- function(gamma, mach, turn) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach) || is.object(turn) || is.list(turn)) {
    return(rm_propagate(r_expansion_fan_mach_f32_propagate, c("gamma", "mach", "turn"'), list('gamma, mach, turn), list()))
  }
  rm_result(.Call(r_expansion_fan_mach_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(turn, "turn")), c("gamma", "mach", "turn"))
}

mach_angle <- function(mach) {
  if (is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_mach_angle_propagate, c("mach"'), list('mach), list()))
  }
  rm_result(.Call(r_mach_angle, rm_number(mach, "mach")), c("mach"))
}

mach_angle_f32 <- function(mach) {
  if (is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_mach_angle_f32_propagate, c("mach"'), list('mach), list()))
  }
  rm_result(.Call(r_mach_angle_f32, rm_number(mach, "mach")), c("mach"))
}

fanno_temperature_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_fanno_temperature_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_fanno_temperature_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_temperature_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_fanno_temperature_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_fanno_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_pressure_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_fanno_pressure_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_fanno_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_pressure_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_fanno_pressure_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_fanno_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_density_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_fanno_density_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_fanno_density_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_density_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_fanno_density_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_fanno_density_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_velocity_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_fanno_velocity_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_fanno_velocity_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_velocity_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_fanno_velocity_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_fanno_velocity_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_total_pressure_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_fanno_total_pressure_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_fanno_total_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_total_pressure_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_fanno_total_pressure_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_fanno_total_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_friction_parameter <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_fanno_friction_parameter_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_fanno_friction_parameter, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

fanno_friction_parameter_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_fanno_friction_parameter_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_fanno_friction_parameter_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_pressure_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_rayleigh_pressure_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_rayleigh_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_pressure_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_rayleigh_pressure_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_rayleigh_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_temperature_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_rayleigh_temperature_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_rayleigh_temperature_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_temperature_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_rayleigh_temperature_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_rayleigh_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_density_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_rayleigh_density_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_rayleigh_density_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_density_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_rayleigh_density_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_rayleigh_density_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_velocity_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_rayleigh_velocity_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_rayleigh_velocity_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_velocity_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_rayleigh_velocity_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_rayleigh_velocity_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_total_temperature_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_rayleigh_total_temperature_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_rayleigh_total_temperature_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_total_temperature_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_rayleigh_total_temperature_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_rayleigh_total_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_total_pressure_ratio <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_rayleigh_total_pressure_ratio_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_rayleigh_total_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

rayleigh_total_pressure_ratio_f32 <- function(gamma, mach) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach)) {
    return(rm_propagate(r_rayleigh_total_pressure_ratio_f32_propagate, c("gamma", "mach"'), list('gamma, mach), list()))
  }
  rm_result(.Call(r_rayleigh_total_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

normal_shock_mach_from_pressure_ratio <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_normal_shock_mach_from_pressure_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_normal_shock_mach_from_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_pressure_ratio_f32 <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_normal_shock_mach_from_pressure_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_normal_shock_mach_from_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_density_ratio <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_normal_shock_mach_from_density_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_normal_shock_mach_from_density_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_density_ratio_f32 <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_normal_shock_mach_from_density_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_normal_shock_mach_from_density_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_temperature_ratio <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_normal_shock_mach_from_temperature_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_normal_shock_mach_from_temperature_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_temperature_ratio_f32 <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_normal_shock_mach_from_temperature_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_normal_shock_mach_from_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_total_pressure_ratio <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_normal_shock_mach_from_total_pressure_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_normal_shock_mach_from_total_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_total_pressure_ratio_f32 <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_normal_shock_mach_from_total_pressure_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_normal_shock_mach_from_total_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

normal_shock_mach_from_downstream_mach <- function(gamma, mach2) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach2) || is.list(mach2)) {
    return(rm_propagate(r_normal_shock_mach_from_downstream_mach_propagate, c("gamma", "mach2"'), list('gamma, mach2), list()))
  }
  rm_result(.Call(r_normal_shock_mach_from_downstream_mach, rm_number(gamma, "gamma"), rm_number(mach2, "mach2")), c("gamma", "mach2"))
}

normal_shock_mach_from_downstream_mach_f32 <- function(gamma, mach2) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach2) || is.list(mach2)) {
    return(rm_propagate(r_normal_shock_mach_from_downstream_mach_f32_propagate, c("gamma", "mach2"'), list('gamma, mach2), list()))
  }
  rm_result(.Call(r_normal_shock_mach_from_downstream_mach_f32, rm_number(gamma, "gamma"), rm_number(mach2, "mach2")), c("gamma", "mach2"))
}

fanno_mach_from_temperature_ratio <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_fanno_mach_from_temperature_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_fanno_mach_from_temperature_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

fanno_mach_from_temperature_ratio_f32 <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_fanno_mach_from_temperature_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_fanno_mach_from_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

fanno_mach_from_pressure_ratio <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_fanno_mach_from_pressure_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_fanno_mach_from_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

fanno_mach_from_pressure_ratio_f32 <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_fanno_mach_from_pressure_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_fanno_mach_from_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

rayleigh_mach_from_pressure_ratio <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_rayleigh_mach_from_pressure_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_rayleigh_mach_from_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

rayleigh_mach_from_pressure_ratio_f32 <- function(gamma, ratio) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_rayleigh_mach_from_pressure_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list()))
  }
  rm_result(.Call(r_rayleigh_mach_from_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio")), c("gamma", "ratio"))
}

fanno_mach_from_friction_parameter <- function(gamma, value, regime) {
  if (is.object(gamma) || is.list(gamma) || is.object(value) || is.list(value)) {
    return(rm_propagate(r_fanno_mach_from_friction_parameter_propagate, c("gamma", "value"'), list('gamma, value), list(rm_choice(regime, "regime", c("subsonic", "supersonic")))))
  }
  rm_result(.Call(r_fanno_mach_from_friction_parameter, rm_number(gamma, "gamma"), rm_number(value, "value"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "value", "regime"))
}

fanno_mach_from_friction_parameter_f32 <- function(gamma, value, regime) {
  if (is.object(gamma) || is.list(gamma) || is.object(value) || is.list(value)) {
    return(rm_propagate(r_fanno_mach_from_friction_parameter_f32_propagate, c("gamma", "value"'), list('gamma, value), list(rm_choice(regime, "regime", c("subsonic", "supersonic")))))
  }
  rm_result(.Call(r_fanno_mach_from_friction_parameter_f32, rm_number(gamma, "gamma"), rm_number(value, "value"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "value", "regime"))
}

fanno_mach_from_total_pressure_ratio <- function(gamma, ratio, regime) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_fanno_mach_from_total_pressure_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list(rm_choice(regime, "regime", c("subsonic", "supersonic")))))
  }
  rm_result(.Call(r_fanno_mach_from_total_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

fanno_mach_from_total_pressure_ratio_f32 <- function(gamma, ratio, regime) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_fanno_mach_from_total_pressure_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list(rm_choice(regime, "regime", c("subsonic", "supersonic")))))
  }
  rm_result(.Call(r_fanno_mach_from_total_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

rayleigh_mach_from_total_temperature_ratio <- function(gamma, ratio, regime) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_rayleigh_mach_from_total_temperature_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list(rm_choice(regime, "regime", c("subsonic", "supersonic")))))
  }
  rm_result(.Call(r_rayleigh_mach_from_total_temperature_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

rayleigh_mach_from_total_temperature_ratio_f32 <- function(gamma, ratio, regime) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_rayleigh_mach_from_total_temperature_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list(rm_choice(regime, "regime", c("subsonic", "supersonic")))))
  }
  rm_result(.Call(r_rayleigh_mach_from_total_temperature_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

rayleigh_mach_from_total_pressure_ratio <- function(gamma, ratio, regime) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_rayleigh_mach_from_total_pressure_ratio_propagate, c("gamma", "ratio"'), list('gamma, ratio), list(rm_choice(regime, "regime", c("subsonic", "supersonic")))))
  }
  rm_result(.Call(r_rayleigh_mach_from_total_pressure_ratio, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

rayleigh_mach_from_total_pressure_ratio_f32 <- function(gamma, ratio, regime) {
  if (is.object(gamma) || is.list(gamma) || is.object(ratio) || is.list(ratio)) {
    return(rm_propagate(r_rayleigh_mach_from_total_pressure_ratio_f32_propagate, c("gamma", "ratio"'), list('gamma, ratio), list(rm_choice(regime, "regime", c("subsonic", "supersonic")))))
  }
  rm_result(.Call(r_rayleigh_mach_from_total_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(ratio, "ratio"), rm_choice(regime, "regime", c("subsonic", "supersonic"))), c("gamma", "ratio", "regime"))
}

oblique_shock_wave_angle <- function(gamma, mach, theta, branch) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach) || is.object(theta) || is.list(theta)) {
    return(rm_propagate(r_oblique_shock_wave_angle_propagate, c("gamma", "mach", "theta"'), list('gamma, mach, theta), list(rm_choice(branch, "branch", c("weak", "strong")))))
  }
  rm_result(.Call(r_oblique_shock_wave_angle, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(theta, "theta"), rm_choice(branch, "branch", c("weak", "strong"))), c("gamma", "mach", "theta", "branch"))
}

oblique_shock_wave_angle_f32 <- function(gamma, mach, theta, branch) {
  if (is.object(gamma) || is.list(gamma) || is.object(mach) || is.list(mach) || is.object(theta) || is.list(theta)) {
    return(rm_propagate(r_oblique_shock_wave_angle_f32_propagate, c("gamma", "mach", "theta"'), list('gamma, mach, theta), list(rm_choice(branch, "branch", c("weak", "strong")))))
  }
  rm_result(.Call(r_oblique_shock_wave_angle_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(theta, "theta"), rm_choice(branch, "branch", c("weak", "strong"))), c("gamma", "mach", "theta", "branch"))
}

conical_shock_flow_taylor_maccoll <- function(gamma, mach, beta) {
  stats::setNames(rm_result(.Call(r_conical_shock_flow_taylor_maccoll, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta")), c("cone_angle", "surface_mach", "surface_pressure_ratio"))
}

conical_shock_flow_taylor_maccoll_f32 <- function(gamma, mach, beta) {
  stats::setNames(rm_result(.Call(r_conical_shock_flow_taylor_maccoll_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta")), c("cone_angle", "surface_mach", "surface_pressure_ratio"))
}

conical_shock_max_cone_angle_taylor_maccoll <- function(gamma, mach) {
  rm_result(.Call(r_conical_shock_max_cone_angle_taylor_maccoll, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

conical_shock_max_cone_angle_taylor_maccoll_f32 <- function(gamma, mach) {
  rm_result(.Call(r_conical_shock_max_cone_angle_taylor_maccoll_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

conical_shock_wave_angle_taylor_maccoll <- function(gamma, mach, theta, branch) {
  rm_result(.Call(r_conical_shock_wave_angle_taylor_maccoll, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(theta, "theta"), rm_choice(branch, "branch", c("weak", "strong"))), c("gamma", "mach", "theta", "branch"))
}

conical_shock_wave_angle_taylor_maccoll_f32 <- function(gamma, mach, theta, branch) {
  rm_result(.Call(r_conical_shock_wave_angle_taylor_maccoll_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(theta, "theta"), rm_choice(branch, "branch", c("weak", "strong"))), c("gamma", "mach", "theta", "branch"))
}

shock_polar_velocity <- function(gamma, mach, beta) {
  stats::setNames(rm_result(.Call(r_shock_polar_velocity, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta")), c("u", "v"))
}

shock_polar_velocity_f32 <- function(gamma, mach, beta) {
  stats::setNames(rm_result(.Call(r_shock_polar_velocity_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta")), c("u", "v"))
}

shock_polar_pressure <- function(gamma, mach, beta) {
  stats::setNames(rm_result(.Call(r_shock_polar_pressure, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta")), c("deflection", "pressure_ratio"))
}

shock_polar_pressure_f32 <- function(gamma, mach, beta) {
  stats::setNames(rm_result(.Call(r_shock_polar_pressure_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta")), c("gamma", "mach", "beta")), c("deflection", "pressure_ratio"))
}

oblique_shock_regular_reflection <- function(gamma, mach, beta, branch) {
  stats::setNames(rm_result(.Call(r_oblique_shock_regular_reflection, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta"), rm_choice(branch, "branch", c("weak", "strong"))), c("gamma", "mach", "beta", "branch")), c("deflection", "intermediate_mach", "reflected_wave_angle", "wall_angle", "downstream_mach", "pressure_ratio"))
}

oblique_shock_regular_reflection_f32 <- function(gamma, mach, beta, branch) {
  stats::setNames(rm_result(.Call(r_oblique_shock_regular_reflection_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach"), rm_number(beta, "beta"), rm_choice(branch, "branch", c("weak", "strong"))), c("gamma", "mach", "beta", "branch")), c("deflection", "intermediate_mach", "reflected_wave_angle", "wall_angle", "downstream_mach", "pressure_ratio"))
}

end_wall_reflected_shock_pressure_ratio <- function(gamma, mach) {
  rm_result(.Call(r_end_wall_reflected_shock_pressure_ratio, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

end_wall_reflected_shock_pressure_ratio_f32 <- function(gamma, mach) {
  rm_result(.Call(r_end_wall_reflected_shock_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(mach, "mach")), c("gamma", "mach"))
}

vibrational_gamma <- function(gamma, theta_v, temperature) {
  rm_result(.Call(r_vibrational_gamma, rm_number(gamma, "gamma"), rm_number(theta_v, "theta_v"), rm_number(temperature, "temperature")), c("gamma", "theta_v", "temperature"))
}

vibrational_gamma_f32 <- function(gamma, theta_v, temperature) {
  rm_result(.Call(r_vibrational_gamma_f32, rm_number(gamma, "gamma"), rm_number(theta_v, "theta_v"), rm_number(temperature, "temperature")), c("gamma", "theta_v", "temperature"))
}

vibrational_isentropic_mach <- function(gamma, theta_v, total_temperature, temperature) {
  rm_result(.Call(r_vibrational_isentropic_mach, rm_number(gamma, "gamma"), rm_number(theta_v, "theta_v"), rm_number(total_temperature, "total_temperature"), rm_number(temperature, "temperature")), c("gamma", "theta_v", "total_temperature", "temperature"))
}

vibrational_isentropic_mach_f32 <- function(gamma, theta_v, total_temperature, temperature) {
  rm_result(.Call(r_vibrational_isentropic_mach_f32, rm_number(gamma, "gamma"), rm_number(theta_v, "theta_v"), rm_number(total_temperature, "total_temperature"), rm_number(temperature, "temperature")), c("gamma", "theta_v", "total_temperature", "temperature"))
}

vibrational_isentropic_pressure_ratio <- function(gamma, theta_v, total_temperature, temperature) {
  rm_result(.Call(r_vibrational_isentropic_pressure_ratio, rm_number(gamma, "gamma"), rm_number(theta_v, "theta_v"), rm_number(total_temperature, "total_temperature"), rm_number(temperature, "temperature")), c("gamma", "theta_v", "total_temperature", "temperature"))
}

vibrational_isentropic_pressure_ratio_f32 <- function(gamma, theta_v, total_temperature, temperature) {
  rm_result(.Call(r_vibrational_isentropic_pressure_ratio_f32, rm_number(gamma, "gamma"), rm_number(theta_v, "theta_v"), rm_number(total_temperature, "total_temperature"), rm_number(temperature, "temperature")), c("gamma", "theta_v", "total_temperature", "temperature"))
}

vibrational_normal_shock <- function(gamma, theta_v, mach, temperature) {
  stats::setNames(rm_result(.Call(r_vibrational_normal_shock, rm_number(gamma, "gamma"), rm_number(theta_v, "theta_v"), rm_number(mach, "mach"), rm_number(temperature, "temperature")), c("gamma", "theta_v", "mach", "temperature")), c("pressure_ratio", "density_ratio", "temperature_ratio"))
}

vibrational_normal_shock_f32 <- function(gamma, theta_v, mach, temperature) {
  stats::setNames(rm_result(.Call(r_vibrational_normal_shock_f32, rm_number(gamma, "gamma"), rm_number(theta_v, "theta_v"), rm_number(mach, "mach"), rm_number(temperature, "temperature")), c("gamma", "theta_v", "mach", "temperature")), c("pressure_ratio", "density_ratio", "temperature_ratio"))
}

isothermal_choke_pressure_ratio <- function(loss) {
  rm_result(.Call(r_isothermal_choke_pressure_ratio, rm_number(loss, "loss")), c("loss"))
}

isothermal_mass_flux <- function(p1, p2, temperature, gas_constant, friction_factor, length, diameter) {
  stats::setNames(rm_result(.Call(r_isothermal_mass_flux, rm_number(p1, "p1"), rm_number(p2, "p2"), rm_number(temperature, "temperature"), rm_number(gas_constant, "gas_constant"), rm_number(friction_factor, "friction_factor"), rm_number(length, "length"), rm_number(diameter, "diameter")), c("p1", "p2", "temperature", "gas_constant", "friction_factor", "length", "diameter")), c("mass_flux", "outlet_pressure", "choked"))
}

isothermal_outlet_pressure <- function(p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter) {
  rm_result(.Call(r_isothermal_outlet_pressure, rm_number(p1, "p1"), rm_number(mass_flux, "mass_flux"), rm_number(temperature, "temperature"), rm_number(gas_constant, "gas_constant"), rm_number(friction_factor, "friction_factor"), rm_number(length, "length"), rm_number(diameter, "diameter")), c("p1", "mass_flux", "temperature", "gas_constant", "friction_factor", "length", "diameter"))
}

isothermal_inlet_pressure <- function(p2, mass_flux, temperature, gas_constant, friction_factor, length, diameter) {
  rm_result(.Call(r_isothermal_inlet_pressure, rm_number(p2, "p2"), rm_number(mass_flux, "mass_flux"), rm_number(temperature, "temperature"), rm_number(gas_constant, "gas_constant"), rm_number(friction_factor, "friction_factor"), rm_number(length, "length"), rm_number(diameter, "diameter")), c("p2", "mass_flux", "temperature", "gas_constant", "friction_factor", "length", "diameter"))
}

adiabatic_mass_flux <- function(gamma, p1, t1, p2, gas_constant, loss) {
  stats::setNames(rm_result(.Call(r_adiabatic_mass_flux, rm_number(gamma, "gamma"), rm_number(p1, "p1"), rm_number(t1, "t1"), rm_number(p2, "p2"), rm_number(gas_constant, "gas_constant"), rm_number(loss, "loss")), c("gamma", "p1", "t1", "p2", "gas_constant", "loss")), c("mass_flux", "mach_1", "mach_2", "temperature_2", "outlet_pressure", "choked"))
}

volumetric_flow_at_reference <- function(mass_flow, gas_constant, reference_pressure, reference_temperature) {
  rm_result(.Call(r_volumetric_flow_at_reference, rm_number(mass_flow, "mass_flow"), rm_number(gas_constant, "gas_constant"), rm_number(reference_pressure, "reference_pressure"), rm_number(reference_temperature, "reference_temperature")), c("mass_flow", "gas_constant", "reference_pressure", "reference_temperature"))
}

isothermal_choke_pressure_ratio_f32 <- function(loss) {
  rm_result(.Call(r_isothermal_choke_pressure_ratio_f32, rm_number(loss, "loss")), c("loss"))
}

isothermal_mass_flux_f32 <- function(p1, p2, temperature, gas_constant, friction_factor, length, diameter) {
  stats::setNames(rm_result(.Call(r_isothermal_mass_flux_f32, rm_number(p1, "p1"), rm_number(p2, "p2"), rm_number(temperature, "temperature"), rm_number(gas_constant, "gas_constant"), rm_number(friction_factor, "friction_factor"), rm_number(length, "length"), rm_number(diameter, "diameter")), c("p1", "p2", "temperature", "gas_constant", "friction_factor", "length", "diameter")), c("mass_flux", "outlet_pressure", "choked"))
}

isothermal_outlet_pressure_f32 <- function(p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter) {
  rm_result(.Call(r_isothermal_outlet_pressure_f32, rm_number(p1, "p1"), rm_number(mass_flux, "mass_flux"), rm_number(temperature, "temperature"), rm_number(gas_constant, "gas_constant"), rm_number(friction_factor, "friction_factor"), rm_number(length, "length"), rm_number(diameter, "diameter")), c("p1", "mass_flux", "temperature", "gas_constant", "friction_factor", "length", "diameter"))
}

isothermal_inlet_pressure_f32 <- function(p2, mass_flux, temperature, gas_constant, friction_factor, length, diameter) {
  rm_result(.Call(r_isothermal_inlet_pressure_f32, rm_number(p2, "p2"), rm_number(mass_flux, "mass_flux"), rm_number(temperature, "temperature"), rm_number(gas_constant, "gas_constant"), rm_number(friction_factor, "friction_factor"), rm_number(length, "length"), rm_number(diameter, "diameter")), c("p2", "mass_flux", "temperature", "gas_constant", "friction_factor", "length", "diameter"))
}

adiabatic_mass_flux_f32 <- function(gamma, p1, t1, p2, gas_constant, loss) {
  stats::setNames(rm_result(.Call(r_adiabatic_mass_flux_f32, rm_number(gamma, "gamma"), rm_number(p1, "p1"), rm_number(t1, "t1"), rm_number(p2, "p2"), rm_number(gas_constant, "gas_constant"), rm_number(loss, "loss")), c("gamma", "p1", "t1", "p2", "gas_constant", "loss")), c("mass_flux", "mach_1", "mach_2", "temperature_2", "outlet_pressure", "choked"))
}

volumetric_flow_at_reference_f32 <- function(mass_flow, gas_constant, reference_pressure, reference_temperature) {
  rm_result(.Call(r_volumetric_flow_at_reference_f32, rm_number(mass_flow, "mass_flow"), rm_number(gas_constant, "gas_constant"), rm_number(reference_pressure, "reference_pressure"), rm_number(reference_temperature, "reference_temperature")), c("mass_flow", "gas_constant", "reference_pressure", "reference_temperature"))
}

nozzle_mass_flow_parameter <- function(mach, k) {
  rm_result(.Call(r_nozzle_mass_flow_parameter, rm_number(mach, "mach"), rm_number(k, "k")), c("mach", "k"))
}

nozzle_mass_flow_parameter_f32 <- function(mach, k) {
  rm_result(.Call(r_nozzle_mass_flow_parameter_f32, rm_number(mach, "mach"), rm_number(k, "k")), c("mach", "k"))
}

nozzle_choked_flow_parameter <- function(k) {
  rm_result(.Call(r_nozzle_choked_flow_parameter, rm_number(k, "k")), c("k"))
}

nozzle_choked_flow_parameter_f32 <- function(k) {
  rm_result(.Call(r_nozzle_choked_flow_parameter_f32, rm_number(k, "k")), c("k"))
}

nozzle_mass_flow <- function(area, mach, p0, t0, k, r) {
  rm_result(.Call(r_nozzle_mass_flow, rm_number(area, "area"), rm_number(mach, "mach"), rm_number(p0, "p0"), rm_number(t0, "t0"), rm_number(k, "k"), rm_number(r, "r")), c("area", "mach", "p0", "t0", "k", "r"))
}

nozzle_mass_flow_f32 <- function(area, mach, p0, t0, k, r) {
  rm_result(.Call(r_nozzle_mass_flow_f32, rm_number(area, "area"), rm_number(mach, "mach"), rm_number(p0, "p0"), rm_number(t0, "t0"), rm_number(k, "k"), rm_number(r, "r")), c("area", "mach", "p0", "t0", "k", "r"))
}

nozzle_choked_mass_flow <- function(throat_area, p0, t0, k, r) {
  rm_result(.Call(r_nozzle_choked_mass_flow, rm_number(throat_area, "throat_area"), rm_number(p0, "p0"), rm_number(t0, "t0"), rm_number(k, "k"), rm_number(r, "r")), c("throat_area", "p0", "t0", "k", "r"))
}

nozzle_choked_mass_flow_f32 <- function(throat_area, p0, t0, k, r) {
  rm_result(.Call(r_nozzle_choked_mass_flow_f32, rm_number(throat_area, "throat_area"), rm_number(p0, "p0"), rm_number(t0, "t0"), rm_number(k, "k"), rm_number(r, "r")), c("throat_area", "p0", "t0", "k", "r"))
}

nozzle_throat_area_for_mass_flow <- function(mdot, p0, t0, k, r) {
  rm_result(.Call(r_nozzle_throat_area_for_mass_flow, rm_number(mdot, "mdot"), rm_number(p0, "p0"), rm_number(t0, "t0"), rm_number(k, "k"), rm_number(r, "r")), c("mdot", "p0", "t0", "k", "r"))
}

nozzle_throat_area_for_mass_flow_f32 <- function(mdot, p0, t0, k, r) {
  rm_result(.Call(r_nozzle_throat_area_for_mass_flow_f32, rm_number(mdot, "mdot"), rm_number(p0, "p0"), rm_number(t0, "t0"), rm_number(k, "k"), rm_number(r, "r")), c("mdot", "p0", "t0", "k", "r"))
}

nozzle_critical_pressure_ratio <- function(k) {
  rm_result(.Call(r_nozzle_critical_pressure_ratio, rm_number(k, "k")), c("k"))
}

nozzle_critical_pressure_ratio_f32 <- function(k) {
  rm_result(.Call(r_nozzle_critical_pressure_ratio_f32, rm_number(k, "k")), c("k"))
}

nozzle_thrust_coefficient <- function(area_ratio, ambient_pressure_ratio, k) {
  rm_result(.Call(r_nozzle_thrust_coefficient, rm_number(area_ratio, "area_ratio"), rm_number(ambient_pressure_ratio, "ambient_pressure_ratio"), rm_number(k, "k")), c("area_ratio", "ambient_pressure_ratio", "k"))
}

nozzle_thrust_coefficient_f32 <- function(area_ratio, ambient_pressure_ratio, k) {
  rm_result(.Call(r_nozzle_thrust_coefficient_f32, rm_number(area_ratio, "area_ratio"), rm_number(ambient_pressure_ratio, "ambient_pressure_ratio"), rm_number(k, "k")), c("area_ratio", "ambient_pressure_ratio", "k"))
}

nozzle_thrust <- function(throat_area, p0, coefficient) {
  rm_result(.Call(r_nozzle_thrust, rm_number(throat_area, "throat_area"), rm_number(p0, "p0"), rm_number(coefficient, "coefficient")), c("throat_area", "p0", "coefficient"))
}

nozzle_thrust_f32 <- function(throat_area, p0, coefficient) {
  rm_result(.Call(r_nozzle_thrust_f32, rm_number(throat_area, "throat_area"), rm_number(p0, "p0"), rm_number(coefficient, "coefficient")), c("throat_area", "p0", "coefficient"))
}

nozzle_characteristic_velocity <- function(t0, k, r) {
  rm_result(.Call(r_nozzle_characteristic_velocity, rm_number(t0, "t0"), rm_number(k, "k"), rm_number(r, "r")), c("t0", "k", "r"))
}

nozzle_characteristic_velocity_f32 <- function(t0, k, r) {
  rm_result(.Call(r_nozzle_characteristic_velocity_f32, rm_number(t0, "t0"), rm_number(k, "k"), rm_number(r, "r")), c("t0", "k", "r"))
}

nozzle_specific_impulse <- function(thrust_coefficient, characteristic_velocity) {
  rm_result(.Call(r_nozzle_specific_impulse, rm_number(thrust_coefficient, "thrust_coefficient"), rm_number(characteristic_velocity, "characteristic_velocity")), c("thrust_coefficient", "characteristic_velocity"))
}

nozzle_specific_impulse_f32 <- function(thrust_coefficient, characteristic_velocity) {
  rm_result(.Call(r_nozzle_specific_impulse_f32, rm_number(thrust_coefficient, "thrust_coefficient"), rm_number(characteristic_velocity, "characteristic_velocity")), c("thrust_coefficient", "characteristic_velocity"))
}

nozzle_discharge_mass_flow <- function(area, p0, t0, back_pressure, k, r, discharge_coefficient) {
  stats::setNames(rm_result(.Call(r_nozzle_discharge_mass_flow, rm_number(area, "area"), rm_number(p0, "p0"), rm_number(t0, "t0"), rm_number(back_pressure, "back_pressure"), rm_number(k, "k"), rm_number(r, "r"), rm_number(discharge_coefficient, "discharge_coefficient")), c("area", "p0", "t0", "back_pressure", "k", "r", "discharge_coefficient")), c("mass_flow", "choked"))
}

nozzle_discharge_mass_flow_f32 <- function(area, p0, t0, back_pressure, k, r, discharge_coefficient) {
  stats::setNames(rm_result(.Call(r_nozzle_discharge_mass_flow_f32, rm_number(area, "area"), rm_number(p0, "p0"), rm_number(t0, "t0"), rm_number(back_pressure, "back_pressure"), rm_number(k, "k"), rm_number(r, "r"), rm_number(discharge_coefficient, "discharge_coefficient")), c("area", "p0", "t0", "back_pressure", "k", "r", "discharge_coefficient")), c("mass_flow", "choked"))
}

nozzle_pressure_ratios <- function(area_ratio, k) {
  stats::setNames(rm_result(.Call(r_nozzle_pressure_ratios, rm_number(area_ratio, "area_ratio"), rm_number(k, "k")), c("area_ratio", "k")), c("r1", "r2", "r3"))
}

nozzle_pressure_ratios_f32 <- function(area_ratio, k) {
  stats::setNames(rm_result(.Call(r_nozzle_pressure_ratios_f32, rm_number(area_ratio, "area_ratio"), rm_number(k, "k")), c("area_ratio", "k")), c("r1", "r2", "r3"))
}

nozzle_shock_location <- function(area_ratio, back_pressure_ratio, k) {
  stats::setNames(rm_result(.Call(r_nozzle_shock_location, rm_number(area_ratio, "area_ratio"), rm_number(back_pressure_ratio, "back_pressure_ratio"), rm_number(k, "k")), c("area_ratio", "back_pressure_ratio", "k")), c("shock_mach", "shock_area_ratio", "exit_mach", "total_pressure_ratio"))
}

nozzle_shock_location_f32 <- function(area_ratio, back_pressure_ratio, k) {
  stats::setNames(rm_result(.Call(r_nozzle_shock_location_f32, rm_number(area_ratio, "area_ratio"), rm_number(back_pressure_ratio, "back_pressure_ratio"), rm_number(k, "k")), c("area_ratio", "back_pressure_ratio", "k")), c("shock_mach", "shock_area_ratio", "exit_mach", "total_pressure_ratio"))
}

isothermal_work_compression <- function(p1, p2, t, z) {
  rm_result(.Call(r_isothermal_work_compression, rm_number(p1, "p1"), rm_number(p2, "p2"), rm_number(t, "t"), rm_number(z, "z")), c("p1", "p2", "t", "z"))
}

isothermal_work_compression_f32 <- function(p1, p2, t, z) {
  rm_result(.Call(r_isothermal_work_compression_f32, rm_number(p1, "p1"), rm_number(p2, "p2"), rm_number(t, "t"), rm_number(z, "z")), c("p1", "p2", "t", "z"))
}

isentropic_work_compression <- function(t1, k, p1, p2, z, eta) {
  rm_result(.Call(r_isentropic_work_compression, rm_number(t1, "t1"), rm_number(k, "k"), rm_number(p1, "p1"), rm_number(p2, "p2"), rm_number(z, "z"), rm_number(eta, "eta")), c("t1", "k", "p1", "p2", "z", "eta"))
}

isentropic_work_compression_f32 <- function(t1, k, p1, p2, z, eta) {
  rm_result(.Call(r_isentropic_work_compression_f32, rm_number(t1, "t1"), rm_number(k, "k"), rm_number(p1, "p1"), rm_number(p2, "p2"), rm_number(z, "z"), rm_number(eta, "eta")), c("t1", "k", "p1", "p2", "z", "eta"))
}

isentropic_t_rise_compression <- function(t1, p1, p2, k, eta) {
  rm_result(.Call(r_isentropic_t_rise_compression, rm_number(t1, "t1"), rm_number(p1, "p1"), rm_number(p2, "p2"), rm_number(k, "k"), rm_number(eta, "eta")), c("t1", "p1", "p2", "k", "eta"))
}

isentropic_t_rise_compression_f32 <- function(t1, p1, p2, k, eta) {
  rm_result(.Call(r_isentropic_t_rise_compression_f32, rm_number(t1, "t1"), rm_number(p1, "p1"), rm_number(p2, "p2"), rm_number(k, "k"), rm_number(eta, "eta")), c("t1", "p1", "p2", "k", "eta"))
}

polytropic_exponent <- function(k, eta_p) {
  rm_result(.Call(r_polytropic_exponent, rm_number(k, "k"), rm_number(eta_p, "eta_p")), c("k", "eta_p"))
}

polytropic_exponent_f32 <- function(k, eta_p) {
  rm_result(.Call(r_polytropic_exponent_f32, rm_number(k, "k"), rm_number(eta_p, "eta_p")), c("k", "eta_p"))
}

polytropic_efficiency_from_exponent <- function(k, n) {
  rm_result(.Call(r_polytropic_efficiency_from_exponent, rm_number(k, "k"), rm_number(n, "n")), c("k", "n"))
}

polytropic_efficiency_from_exponent_f32 <- function(k, n) {
  rm_result(.Call(r_polytropic_efficiency_from_exponent_f32, rm_number(k, "k"), rm_number(n, "n")), c("k", "n"))
}

isentropic_efficiency_from_polytropic <- function(pressure_ratio, k, eta_p) {
  rm_result(.Call(r_isentropic_efficiency_from_polytropic, rm_number(pressure_ratio, "pressure_ratio"), rm_number(k, "k"), rm_number(eta_p, "eta_p")), c("pressure_ratio", "k", "eta_p"))
}

isentropic_efficiency_from_polytropic_f32 <- function(pressure_ratio, k, eta_p) {
  rm_result(.Call(r_isentropic_efficiency_from_polytropic_f32, rm_number(pressure_ratio, "pressure_ratio"), rm_number(k, "k"), rm_number(eta_p, "eta_p")), c("pressure_ratio", "k", "eta_p"))
}

polytropic_efficiency_from_isentropic <- function(pressure_ratio, k, eta_s) {
  rm_result(.Call(r_polytropic_efficiency_from_isentropic, rm_number(pressure_ratio, "pressure_ratio"), rm_number(k, "k"), rm_number(eta_s, "eta_s")), c("pressure_ratio", "k", "eta_s"))
}

polytropic_efficiency_from_isentropic_f32 <- function(pressure_ratio, k, eta_s) {
  rm_result(.Call(r_polytropic_efficiency_from_isentropic_f32, rm_number(pressure_ratio, "pressure_ratio"), rm_number(k, "k"), rm_number(eta_s, "eta_s")), c("pressure_ratio", "k", "eta_s"))
}

compression_power <- function(work_per_mol, molar_flow) {
  rm_result(.Call(r_compression_power, rm_number(work_per_mol, "work_per_mol"), rm_number(molar_flow, "molar_flow")), c("work_per_mol", "molar_flow"))
}

compression_power_f32 <- function(work_per_mol, molar_flow) {
  rm_result(.Call(r_compression_power_f32, rm_number(work_per_mol, "work_per_mol"), rm_number(molar_flow, "molar_flow")), c("work_per_mol", "molar_flow"))
}

compression_power_mass <- function(work_per_mol, molar_mass, mass_flow) {
  rm_result(.Call(r_compression_power_mass, rm_number(work_per_mol, "work_per_mol"), rm_number(molar_mass, "molar_mass"), rm_number(mass_flow, "mass_flow")), c("work_per_mol", "molar_mass", "mass_flow"))
}

compression_power_mass_f32 <- function(work_per_mol, molar_mass, mass_flow) {
  rm_result(.Call(r_compression_power_mass_f32, rm_number(work_per_mol, "work_per_mol"), rm_number(molar_mass, "molar_mass"), rm_number(mass_flow, "mass_flow")), c("work_per_mol", "molar_mass", "mass_flow"))
}

nozzle_regime <- function(area_ratio, back_pressure_ratio, k) {
  rm_result(.Call(r_nozzle_regime, rm_number(area_ratio, "area_ratio"), rm_number(back_pressure_ratio, "back_pressure_ratio"), rm_number(k, "k")), c("area_ratio", "back_pressure_ratio", "k"))
}

pipeline_flow <- function(formula, input) {
  rm_result(.Call(r_pipeline_flow, rm_number(formula, "formula"), rm_pipeline_input(input)), c("formula", "input"))
}

pipeline_flow_all <- function(input) {
  stats::setNames(rm_result(.Call(r_pipeline_flow_all, rm_pipeline_input(input)), c("input")), c("weymouth", "panhandle_a", "panhandle_b", "spitzglass_high", "oliphant", "fritzsche", "muller", "igt"))
}

pipeline_inlet_pressure <- function(formula, input, q) {
  rm_result(.Call(r_pipeline_inlet_pressure, rm_number(formula, "formula"), rm_pipeline_input(input), rm_number(q, "q")), c("formula", "input", "q"))
}

pipeline_outlet_pressure <- function(formula, input, q) {
  rm_result(.Call(r_pipeline_outlet_pressure, rm_number(formula, "formula"), rm_pipeline_input(input), rm_number(q, "q")), c("formula", "input", "q"))
}

pipeline_length <- function(formula, input, q) {
  rm_result(.Call(r_pipeline_length, rm_number(formula, "formula"), rm_pipeline_input(input), rm_number(q, "q")), c("formula", "input", "q"))
}

pipeline_diameter <- function(formula, input, q) {
  rm_result(.Call(r_pipeline_diameter, rm_number(formula, "formula"), rm_pipeline_input(input), rm_number(q, "q")), c("formula", "input", "q"))
}

nozzle_regime_f32 <- function(area_ratio, back_pressure_ratio, k) {
  rm_result(.Call(r_nozzle_regime_f32, rm_number(area_ratio, "area_ratio"), rm_number(back_pressure_ratio, "back_pressure_ratio"), rm_number(k, "k")), c("area_ratio", "back_pressure_ratio", "k"))
}

pipeline_flow_f32 <- function(formula, input) {
  rm_result(.Call(r_pipeline_flow_f32, rm_number(formula, "formula"), rm_pipeline_input(input)), c("formula", "input"))
}

pipeline_flow_all_f32 <- function(input) {
  stats::setNames(rm_result(.Call(r_pipeline_flow_all_f32, rm_pipeline_input(input)), c("input")), c("weymouth", "panhandle_a", "panhandle_b", "spitzglass_high", "oliphant", "fritzsche", "muller", "igt"))
}

pipeline_inlet_pressure_f32 <- function(formula, input, q) {
  rm_result(.Call(r_pipeline_inlet_pressure_f32, rm_number(formula, "formula"), rm_pipeline_input(input), rm_number(q, "q")), c("formula", "input", "q"))
}

pipeline_outlet_pressure_f32 <- function(formula, input, q) {
  rm_result(.Call(r_pipeline_outlet_pressure_f32, rm_number(formula, "formula"), rm_pipeline_input(input), rm_number(q, "q")), c("formula", "input", "q"))
}

pipeline_length_f32 <- function(formula, input, q) {
  rm_result(.Call(r_pipeline_length_f32, rm_number(formula, "formula"), rm_pipeline_input(input), rm_number(q, "q")), c("formula", "input", "q"))
}

pipeline_diameter_f32 <- function(formula, input, q) {
  rm_result(.Call(r_pipeline_diameter_f32, rm_number(formula, "formula"), rm_pipeline_input(input), rm_number(q, "q")), c("formula", "input", "q"))
}

! One call for each function of the header, by name.
module calls
  use ricemath_fluid_compressible
  implicit none
  integer, parameter :: function_count = 50

contains

  subroutine function_names(names)
    character(len=43), intent(out) :: names(function_count)
    names(1) = "isentropic_temperature_ratio"
    names(2) = "isentropic_pressure_ratio"
    names(3) = "isentropic_density_ratio"
    names(4) = "isentropic_area_ratio"
    names(5) = "isentropic_mach_from_temperature_ratio"
    names(6) = "isentropic_mach_from_pressure_ratio"
    names(7) = "isentropic_mach_from_density_ratio"
    names(8) = "isentropic_mach_from_area_ratio"
    names(9) = "normal_shock_mach"
    names(10) = "normal_shock_pressure_ratio"
    names(11) = "normal_shock_density_ratio"
    names(12) = "normal_shock_temperature_ratio"
    names(13) = "normal_shock_total_pressure_ratio"
    names(14) = "normal_shock_pitot_ratio"
    names(15) = "oblique_shock_deflection"
    names(16) = "oblique_shock_downstream_mach"
    names(17) = "oblique_shock_max_deflection"
    names(18) = "oblique_shock_max_deflection_wave_angle"
    names(19) = "oblique_shock_sonic_wave_angle"
    names(20) = "oblique_shock_sonic_deflection"
    names(21) = "prandtl_meyer_angle"
    names(22) = "prandtl_meyer_max_angle"
    names(23) = "prandtl_meyer_mach"
    names(24) = "expansion_fan_mach"
    names(25) = "mach_angle"
    names(26) = "fanno_temperature_ratio"
    names(27) = "fanno_pressure_ratio"
    names(28) = "fanno_density_ratio"
    names(29) = "fanno_velocity_ratio"
    names(30) = "fanno_total_pressure_ratio"
    names(31) = "fanno_friction_parameter"
    names(32) = "rayleigh_pressure_ratio"
    names(33) = "rayleigh_temperature_ratio"
    names(34) = "rayleigh_density_ratio"
    names(35) = "rayleigh_velocity_ratio"
    names(36) = "rayleigh_total_temperature_ratio"
    names(37) = "rayleigh_total_pressure_ratio"
    names(38) = "normal_shock_mach_from_pressure_ratio"
    names(39) = "normal_shock_mach_from_density_ratio"
    names(40) = "normal_shock_mach_from_temperature_ratio"
    names(41) = "normal_shock_mach_from_total_pressure_ratio"
    names(42) = "normal_shock_mach_from_downstream_mach"
    names(43) = "fanno_mach_from_temperature_ratio"
    names(44) = "fanno_mach_from_pressure_ratio"
    names(45) = "rayleigh_mach_from_pressure_ratio"
    names(46) = "fanno_mach_from_friction_parameter"
    names(47) = "fanno_mach_from_total_pressure_ratio"
    names(48) = "rayleigh_mach_from_total_temperature_ratio"
    names(49) = "rayleigh_mach_from_total_pressure_ratio"
    names(50) = "oblique_shock_wave_angle"
  end subroutine

  subroutine call_r64(name, x, branch, out, status, detail)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: x(3)
    integer(c_int32_t), intent(in) :: branch
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out) :: detail

    select case (name)
    case ("isentropic_temperature_ratio")
      call isentropic_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_pressure_ratio")
      call isentropic_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_density_ratio")
      call isentropic_density_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_area_ratio")
      call isentropic_area_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_mach_from_temperature_ratio")
      call isentropic_mach_from_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_mach_from_pressure_ratio")
      call isentropic_mach_from_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_mach_from_density_ratio")
      call isentropic_mach_from_density_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_mach_from_area_ratio")
      call isentropic_mach_from_area_ratio( &
        x(1), x(2), branch, out, status, detail)
    case ("normal_shock_mach")
      call normal_shock_mach( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_pressure_ratio")
      call normal_shock_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_density_ratio")
      call normal_shock_density_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_temperature_ratio")
      call normal_shock_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_total_pressure_ratio")
      call normal_shock_total_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_pitot_ratio")
      call normal_shock_pitot_ratio( &
        x(1), x(2), out, status, detail)
    case ("oblique_shock_deflection")
      call oblique_shock_deflection( &
        x(1), x(2), x(3), out, status, detail)
    case ("oblique_shock_downstream_mach")
      call oblique_shock_downstream_mach( &
        x(1), x(2), x(3), out, status, detail)
    case ("oblique_shock_max_deflection")
      call oblique_shock_max_deflection( &
        x(1), x(2), out, status, detail)
    case ("oblique_shock_max_deflection_wave_angle")
      call oblique_shock_max_deflection_wave_angle( &
        x(1), x(2), out, status, detail)
    case ("oblique_shock_sonic_wave_angle")
      call oblique_shock_sonic_wave_angle( &
        x(1), x(2), out, status, detail)
    case ("oblique_shock_sonic_deflection")
      call oblique_shock_sonic_deflection( &
        x(1), x(2), out, status, detail)
    case ("prandtl_meyer_angle")
      call prandtl_meyer_angle( &
        x(1), x(2), out, status, detail)
    case ("prandtl_meyer_max_angle")
      call prandtl_meyer_max_angle( &
        x(1), out, status, detail)
    case ("prandtl_meyer_mach")
      call prandtl_meyer_mach( &
        x(1), x(2), out, status, detail)
    case ("expansion_fan_mach")
      call expansion_fan_mach( &
        x(1), x(2), x(3), out, status, detail)
    case ("mach_angle")
      call mach_angle( &
        x(1), out, status, detail)
    case ("fanno_temperature_ratio")
      call fanno_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_pressure_ratio")
      call fanno_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_density_ratio")
      call fanno_density_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_velocity_ratio")
      call fanno_velocity_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_total_pressure_ratio")
      call fanno_total_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_friction_parameter")
      call fanno_friction_parameter( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_pressure_ratio")
      call rayleigh_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_temperature_ratio")
      call rayleigh_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_density_ratio")
      call rayleigh_density_ratio( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_velocity_ratio")
      call rayleigh_velocity_ratio( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_total_temperature_ratio")
      call rayleigh_total_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_total_pressure_ratio")
      call rayleigh_total_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_mach_from_pressure_ratio")
      call normal_shock_mach_from_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_mach_from_density_ratio")
      call normal_shock_mach_from_density_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_mach_from_temperature_ratio")
      call normal_shock_mach_from_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_mach_from_total_pressure_ratio")
      call normal_shock_mach_from_total_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_mach_from_downstream_mach")
      call normal_shock_mach_from_downstream_mach( &
        x(1), x(2), out, status, detail)
    case ("fanno_mach_from_temperature_ratio")
      call fanno_mach_from_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_mach_from_pressure_ratio")
      call fanno_mach_from_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_mach_from_pressure_ratio")
      call rayleigh_mach_from_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_mach_from_friction_parameter")
      call fanno_mach_from_friction_parameter( &
        x(1), x(2), branch, out, status, detail)
    case ("fanno_mach_from_total_pressure_ratio")
      call fanno_mach_from_total_pressure_ratio( &
        x(1), x(2), branch, out, status, detail)
    case ("rayleigh_mach_from_total_temperature_ratio")
      call rayleigh_mach_from_total_temperature_ratio( &
        x(1), x(2), branch, out, status, detail)
    case ("rayleigh_mach_from_total_pressure_ratio")
      call rayleigh_mach_from_total_pressure_ratio( &
        x(1), x(2), branch, out, status, detail)
    case ("oblique_shock_wave_angle")
      call oblique_shock_wave_angle( &
        x(1), x(2), x(3), branch, out, status, detail)
    case default
      error stop "unknown function in the fixtures"
    end select
  end subroutine
  subroutine call_r32(name, x, branch, out, status, detail)
    character(len=*), intent(in) :: name
    real(c_float), intent(in) :: x(3)
    integer(c_int32_t), intent(in) :: branch
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out) :: detail

    select case (name)
    case ("isentropic_temperature_ratio")
      call isentropic_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_pressure_ratio")
      call isentropic_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_density_ratio")
      call isentropic_density_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_area_ratio")
      call isentropic_area_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_mach_from_temperature_ratio")
      call isentropic_mach_from_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_mach_from_pressure_ratio")
      call isentropic_mach_from_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_mach_from_density_ratio")
      call isentropic_mach_from_density_ratio( &
        x(1), x(2), out, status, detail)
    case ("isentropic_mach_from_area_ratio")
      call isentropic_mach_from_area_ratio( &
        x(1), x(2), branch, out, status, detail)
    case ("normal_shock_mach")
      call normal_shock_mach( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_pressure_ratio")
      call normal_shock_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_density_ratio")
      call normal_shock_density_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_temperature_ratio")
      call normal_shock_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_total_pressure_ratio")
      call normal_shock_total_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_pitot_ratio")
      call normal_shock_pitot_ratio( &
        x(1), x(2), out, status, detail)
    case ("oblique_shock_deflection")
      call oblique_shock_deflection( &
        x(1), x(2), x(3), out, status, detail)
    case ("oblique_shock_downstream_mach")
      call oblique_shock_downstream_mach( &
        x(1), x(2), x(3), out, status, detail)
    case ("oblique_shock_max_deflection")
      call oblique_shock_max_deflection( &
        x(1), x(2), out, status, detail)
    case ("oblique_shock_max_deflection_wave_angle")
      call oblique_shock_max_deflection_wave_angle( &
        x(1), x(2), out, status, detail)
    case ("oblique_shock_sonic_wave_angle")
      call oblique_shock_sonic_wave_angle( &
        x(1), x(2), out, status, detail)
    case ("oblique_shock_sonic_deflection")
      call oblique_shock_sonic_deflection( &
        x(1), x(2), out, status, detail)
    case ("prandtl_meyer_angle")
      call prandtl_meyer_angle( &
        x(1), x(2), out, status, detail)
    case ("prandtl_meyer_max_angle")
      call prandtl_meyer_max_angle( &
        x(1), out, status, detail)
    case ("prandtl_meyer_mach")
      call prandtl_meyer_mach( &
        x(1), x(2), out, status, detail)
    case ("expansion_fan_mach")
      call expansion_fan_mach( &
        x(1), x(2), x(3), out, status, detail)
    case ("mach_angle")
      call mach_angle( &
        x(1), out, status, detail)
    case ("fanno_temperature_ratio")
      call fanno_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_pressure_ratio")
      call fanno_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_density_ratio")
      call fanno_density_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_velocity_ratio")
      call fanno_velocity_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_total_pressure_ratio")
      call fanno_total_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_friction_parameter")
      call fanno_friction_parameter( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_pressure_ratio")
      call rayleigh_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_temperature_ratio")
      call rayleigh_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_density_ratio")
      call rayleigh_density_ratio( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_velocity_ratio")
      call rayleigh_velocity_ratio( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_total_temperature_ratio")
      call rayleigh_total_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_total_pressure_ratio")
      call rayleigh_total_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_mach_from_pressure_ratio")
      call normal_shock_mach_from_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_mach_from_density_ratio")
      call normal_shock_mach_from_density_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_mach_from_temperature_ratio")
      call normal_shock_mach_from_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_mach_from_total_pressure_ratio")
      call normal_shock_mach_from_total_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("normal_shock_mach_from_downstream_mach")
      call normal_shock_mach_from_downstream_mach( &
        x(1), x(2), out, status, detail)
    case ("fanno_mach_from_temperature_ratio")
      call fanno_mach_from_temperature_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_mach_from_pressure_ratio")
      call fanno_mach_from_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("rayleigh_mach_from_pressure_ratio")
      call rayleigh_mach_from_pressure_ratio( &
        x(1), x(2), out, status, detail)
    case ("fanno_mach_from_friction_parameter")
      call fanno_mach_from_friction_parameter( &
        x(1), x(2), branch, out, status, detail)
    case ("fanno_mach_from_total_pressure_ratio")
      call fanno_mach_from_total_pressure_ratio( &
        x(1), x(2), branch, out, status, detail)
    case ("rayleigh_mach_from_total_temperature_ratio")
      call rayleigh_mach_from_total_temperature_ratio( &
        x(1), x(2), branch, out, status, detail)
    case ("rayleigh_mach_from_total_pressure_ratio")
      call rayleigh_mach_from_total_pressure_ratio( &
        x(1), x(2), branch, out, status, detail)
    case ("oblique_shock_wave_angle")
      call oblique_shock_wave_angle( &
        x(1), x(2), x(3), branch, out, status, detail)
    case default
      error stop "unknown function in the fixtures"
    end select
  end subroutine
end module calls

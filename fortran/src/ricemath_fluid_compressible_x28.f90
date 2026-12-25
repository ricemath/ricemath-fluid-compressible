! Made by tools/gen_fortran_x28.py from capi/include/ricemath_fluid_compressible_x28.h. Do not edit.
! The X28 group: conical shocks, shock polars, regular reflection, end-wall reflection and
! the vibrating gas. A function with several results gives them in the array out; the order is
! the order that the C header names.
module ricemath_fluid_compressible_x28
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_fluid_compressible, only: error_detail
  implicit none
  private

  public :: conical_shock_flow_taylor_maccoll
  public :: conical_shock_max_cone_angle_taylor_maccoll
  public :: conical_shock_wave_angle_taylor_maccoll
  public :: shock_polar_velocity
  public :: shock_polar_pressure
  public :: oblique_shock_regular_reflection
  public :: end_wall_reflected_shock_pressure_ratio
  public :: vibrational_gamma
  public :: vibrational_isentropic_mach
  public :: vibrational_isentropic_pressure_ratio
  public :: vibrational_normal_shock

  interface conical_shock_flow_taylor_maccoll
    module procedure conical_shock_flow_taylor_maccoll_r64, conical_shock_flow_taylor_maccoll_r32
  end interface conical_shock_flow_taylor_maccoll

  interface conical_shock_max_cone_angle_taylor_maccoll
    module procedure conical_shock_max_cone_angle_taylor_maccoll_r64, conical_shock_max_cone_angle_taylor_maccoll_r32
  end interface conical_shock_max_cone_angle_taylor_maccoll

  interface conical_shock_wave_angle_taylor_maccoll
    module procedure conical_shock_wave_angle_taylor_maccoll_r64, conical_shock_wave_angle_taylor_maccoll_r32
  end interface conical_shock_wave_angle_taylor_maccoll

  interface shock_polar_velocity
    module procedure shock_polar_velocity_r64, shock_polar_velocity_r32
  end interface shock_polar_velocity

  interface shock_polar_pressure
    module procedure shock_polar_pressure_r64, shock_polar_pressure_r32
  end interface shock_polar_pressure

  interface oblique_shock_regular_reflection
    module procedure oblique_shock_regular_reflection_r64, oblique_shock_regular_reflection_r32
  end interface oblique_shock_regular_reflection

  interface end_wall_reflected_shock_pressure_ratio
    module procedure end_wall_reflected_shock_pressure_ratio_r64, end_wall_reflected_shock_pressure_ratio_r32
  end interface end_wall_reflected_shock_pressure_ratio

  interface vibrational_gamma
    module procedure vibrational_gamma_r64, vibrational_gamma_r32
  end interface vibrational_gamma

  interface vibrational_isentropic_mach
    module procedure vibrational_isentropic_mach_r64, vibrational_isentropic_mach_r32
  end interface vibrational_isentropic_mach

  interface vibrational_isentropic_pressure_ratio
    module procedure vibrational_isentropic_pressure_ratio_r64, vibrational_isentropic_pressure_ratio_r32
  end interface vibrational_isentropic_pressure_ratio

  interface vibrational_normal_shock
    module procedure vibrational_normal_shock_r64, vibrational_normal_shock_r32
  end interface vibrational_normal_shock

  interface
    function c_conical_shock_flow_taylor_maccoll_r64(gamma, &
      mach, &
      beta, &
      out, &
      detail) &
        bind(c, name="rm_comp_conical_shock_flow_taylor_maccoll") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), value :: beta
      real(c_double), intent(inout) :: out(3)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_conical_shock_flow_taylor_maccoll_r32(gamma, &
      mach, &
      beta, &
      out, &
      detail) &
        bind(c, name="rm_comp_conical_shock_flow_taylor_maccoll_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), value :: beta
      real(c_float), intent(inout) :: out(3)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_conical_shock_max_cone_angle_taylor_maccoll_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_conical_shock_max_cone_angle_taylor_maccoll") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_conical_shock_max_cone_angle_taylor_maccoll_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_conical_shock_wave_angle_taylor_maccoll_r64(gamma, &
      mach, &
      theta, &
      branch, &
      out, &
      detail) &
        bind(c, name="rm_comp_conical_shock_wave_angle_taylor_maccoll") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), value :: theta
      integer(c_int32_t), value :: branch
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_conical_shock_wave_angle_taylor_maccoll_r32(gamma, &
      mach, &
      theta, &
      branch, &
      out, &
      detail) &
        bind(c, name="rm_comp_conical_shock_wave_angle_taylor_maccoll_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), value :: theta
      integer(c_int32_t), value :: branch
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_shock_polar_velocity_r64(gamma, &
      mach, &
      beta, &
      out, &
      detail) &
        bind(c, name="rm_comp_shock_polar_velocity") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), value :: beta
      real(c_double), intent(inout) :: out(2)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_shock_polar_velocity_r32(gamma, &
      mach, &
      beta, &
      out, &
      detail) &
        bind(c, name="rm_comp_shock_polar_velocity_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), value :: beta
      real(c_float), intent(inout) :: out(2)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_shock_polar_pressure_r64(gamma, &
      mach, &
      beta, &
      out, &
      detail) &
        bind(c, name="rm_comp_shock_polar_pressure") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), value :: beta
      real(c_double), intent(inout) :: out(2)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_shock_polar_pressure_r32(gamma, &
      mach, &
      beta, &
      out, &
      detail) &
        bind(c, name="rm_comp_shock_polar_pressure_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), value :: beta
      real(c_float), intent(inout) :: out(2)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_oblique_shock_regular_reflection_r64(gamma, &
      mach, &
      beta, &
      branch, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_regular_reflection") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), value :: beta
      integer(c_int32_t), value :: branch
      real(c_double), intent(inout) :: out(6)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_oblique_shock_regular_reflection_r32(gamma, &
      mach, &
      beta, &
      branch, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_regular_reflection_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), value :: beta
      integer(c_int32_t), value :: branch
      real(c_float), intent(inout) :: out(6)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_end_wall_reflected_shock_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_end_wall_reflected_shock_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_end_wall_reflected_shock_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_end_wall_reflected_shock_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_vibrational_gamma_r64(gamma, &
      theta_v, &
      temperature, &
      out, &
      detail) &
        bind(c, name="rm_comp_vibrational_gamma") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: theta_v
      real(c_double), value :: temperature
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_vibrational_gamma_r32(gamma, &
      theta_v, &
      temperature, &
      out, &
      detail) &
        bind(c, name="rm_comp_vibrational_gamma_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: theta_v
      real(c_float), value :: temperature
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_vibrational_isentropic_mach_r64(gamma, &
      theta_v, &
      total_temperature, &
      temperature, &
      out, &
      detail) &
        bind(c, name="rm_comp_vibrational_isentropic_mach") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: theta_v
      real(c_double), value :: total_temperature
      real(c_double), value :: temperature
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_vibrational_isentropic_mach_r32(gamma, &
      theta_v, &
      total_temperature, &
      temperature, &
      out, &
      detail) &
        bind(c, name="rm_comp_vibrational_isentropic_mach_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: theta_v
      real(c_float), value :: total_temperature
      real(c_float), value :: temperature
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_vibrational_isentropic_pressure_ratio_r64(gamma, &
      theta_v, &
      total_temperature, &
      temperature, &
      out, &
      detail) &
        bind(c, name="rm_comp_vibrational_isentropic_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: theta_v
      real(c_double), value :: total_temperature
      real(c_double), value :: temperature
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_vibrational_isentropic_pressure_ratio_r32(gamma, &
      theta_v, &
      total_temperature, &
      temperature, &
      out, &
      detail) &
        bind(c, name="rm_comp_vibrational_isentropic_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: theta_v
      real(c_float), value :: total_temperature
      real(c_float), value :: temperature
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_vibrational_normal_shock_r64(gamma, &
      theta_v, &
      mach, &
      temperature, &
      out, &
      detail) &
        bind(c, name="rm_comp_vibrational_normal_shock") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: theta_v
      real(c_double), value :: mach
      real(c_double), value :: temperature
      real(c_double), intent(inout) :: out(3)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_vibrational_normal_shock_r32(gamma, &
      theta_v, &
      mach, &
      temperature, &
      out, &
      detail) &
        bind(c, name="rm_comp_vibrational_normal_shock_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: theta_v
      real(c_float), value :: mach
      real(c_float), value :: temperature
      real(c_float), intent(inout) :: out(3)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
  end interface

contains

  subroutine conical_shock_flow_taylor_maccoll_r64(gamma, mach, beta, out, status, detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(in) :: beta
    real(c_double), intent(out) :: out(3)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_conical_shock_flow_taylor_maccoll_r64(gamma, mach, beta, out, detail)
  end subroutine

  subroutine conical_shock_flow_taylor_maccoll_r32(gamma, mach, beta, out, status, detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(in) :: beta
    real(c_float), intent(out) :: out(3)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_conical_shock_flow_taylor_maccoll_r32(gamma, mach, beta, out, detail)
  end subroutine

  subroutine conical_shock_max_cone_angle_taylor_maccoll_r64(gamma, mach, out, status, detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_conical_shock_max_cone_angle_taylor_maccoll_r64(gamma, mach, out, detail)
  end subroutine

  subroutine conical_shock_max_cone_angle_taylor_maccoll_r32(gamma, mach, out, status, detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_conical_shock_max_cone_angle_taylor_maccoll_r32(gamma, mach, out, detail)
  end subroutine

  subroutine conical_shock_wave_angle_taylor_maccoll_r64(gamma, mach, theta, branch, out, status, detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(in) :: theta
    integer(c_int32_t), intent(in) :: branch
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_conical_shock_wave_angle_taylor_maccoll_r64(gamma, mach, theta, branch, out, detail)
  end subroutine

  subroutine conical_shock_wave_angle_taylor_maccoll_r32(gamma, mach, theta, branch, out, status, detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(in) :: theta
    integer(c_int32_t), intent(in) :: branch
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_conical_shock_wave_angle_taylor_maccoll_r32(gamma, mach, theta, branch, out, detail)
  end subroutine

  subroutine shock_polar_velocity_r64(gamma, mach, beta, out, status, detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(in) :: beta
    real(c_double), intent(out) :: out(2)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_shock_polar_velocity_r64(gamma, mach, beta, out, detail)
  end subroutine

  subroutine shock_polar_velocity_r32(gamma, mach, beta, out, status, detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(in) :: beta
    real(c_float), intent(out) :: out(2)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_shock_polar_velocity_r32(gamma, mach, beta, out, detail)
  end subroutine

  subroutine shock_polar_pressure_r64(gamma, mach, beta, out, status, detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(in) :: beta
    real(c_double), intent(out) :: out(2)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_shock_polar_pressure_r64(gamma, mach, beta, out, detail)
  end subroutine

  subroutine shock_polar_pressure_r32(gamma, mach, beta, out, status, detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(in) :: beta
    real(c_float), intent(out) :: out(2)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_shock_polar_pressure_r32(gamma, mach, beta, out, detail)
  end subroutine

  subroutine oblique_shock_regular_reflection_r64(gamma, mach, beta, branch, out, status, detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(in) :: beta
    integer(c_int32_t), intent(in) :: branch
    real(c_double), intent(out) :: out(6)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_regular_reflection_r64(gamma, mach, beta, branch, out, detail)
  end subroutine

  subroutine oblique_shock_regular_reflection_r32(gamma, mach, beta, branch, out, status, detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(in) :: beta
    integer(c_int32_t), intent(in) :: branch
    real(c_float), intent(out) :: out(6)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_regular_reflection_r32(gamma, mach, beta, branch, out, detail)
  end subroutine

  subroutine end_wall_reflected_shock_pressure_ratio_r64(gamma, mach, out, status, detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_end_wall_reflected_shock_pressure_ratio_r64(gamma, mach, out, detail)
  end subroutine

  subroutine end_wall_reflected_shock_pressure_ratio_r32(gamma, mach, out, status, detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_end_wall_reflected_shock_pressure_ratio_r32(gamma, mach, out, detail)
  end subroutine

  subroutine vibrational_gamma_r64(gamma, theta_v, temperature, out, status, detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: theta_v
    real(c_double), intent(in) :: temperature
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_vibrational_gamma_r64(gamma, theta_v, temperature, out, detail)
  end subroutine

  subroutine vibrational_gamma_r32(gamma, theta_v, temperature, out, status, detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: theta_v
    real(c_float), intent(in) :: temperature
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_vibrational_gamma_r32(gamma, theta_v, temperature, out, detail)
  end subroutine

  subroutine vibrational_isentropic_mach_r64(gamma, theta_v, total_temperature, temperature, out, status, detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: theta_v
    real(c_double), intent(in) :: total_temperature
    real(c_double), intent(in) :: temperature
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_vibrational_isentropic_mach_r64(gamma, theta_v, total_temperature, temperature, out, detail)
  end subroutine

  subroutine vibrational_isentropic_mach_r32(gamma, theta_v, total_temperature, temperature, out, status, detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: theta_v
    real(c_float), intent(in) :: total_temperature
    real(c_float), intent(in) :: temperature
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_vibrational_isentropic_mach_r32(gamma, theta_v, total_temperature, temperature, out, detail)
  end subroutine

  subroutine vibrational_isentropic_pressure_ratio_r64(gamma, theta_v, total_temperature, temperature, out, status, detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: theta_v
    real(c_double), intent(in) :: total_temperature
    real(c_double), intent(in) :: temperature
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_vibrational_isentropic_pressure_ratio_r64(gamma, theta_v, total_temperature, temperature, out, detail)
  end subroutine

  subroutine vibrational_isentropic_pressure_ratio_r32(gamma, theta_v, total_temperature, temperature, out, status, detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: theta_v
    real(c_float), intent(in) :: total_temperature
    real(c_float), intent(in) :: temperature
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_vibrational_isentropic_pressure_ratio_r32(gamma, theta_v, total_temperature, temperature, out, detail)
  end subroutine

  subroutine vibrational_normal_shock_r64(gamma, theta_v, mach, temperature, out, status, detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: theta_v
    real(c_double), intent(in) :: mach
    real(c_double), intent(in) :: temperature
    real(c_double), intent(out) :: out(3)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_vibrational_normal_shock_r64(gamma, theta_v, mach, temperature, out, detail)
  end subroutine

  subroutine vibrational_normal_shock_r32(gamma, theta_v, mach, temperature, out, status, detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: theta_v
    real(c_float), intent(in) :: mach
    real(c_float), intent(in) :: temperature
    real(c_float), intent(out) :: out(3)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_vibrational_normal_shock_r32(gamma, theta_v, mach, temperature, out, detail)
  end subroutine

end module ricemath_fluid_compressible_x28

! Fortran binding of the C interface of ricemath-fluid-compressible
! (capi/include/ricemath_fluid_compressible.h).
! Every subroutine takes its inputs, then out, status and an optional detail.
! status is 0 on success. On an error, out is NaN and the program goes on.
module ricemath_fluid_compressible
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  implicit none
  private

  public :: c_double, c_float, c_int32_t
  public :: error_detail, error_kind, error_kind_name, error_position
  public :: error_field, library_version

  integer(c_int32_t), parameter, public :: rm_ok = 0
  integer(c_int32_t), parameter, public :: rm_invalid_input = 1
  integer(c_int32_t), parameter, public :: rm_no_value = 2
  integer(c_int32_t), parameter, public :: rm_no_convergence = 3
  integer(c_int32_t), parameter, public :: rm_null_pointer = 4
  integer(c_int32_t), parameter, public :: rm_panic = 5
  integer(c_int32_t), parameter, public :: rm_unknown_error = 6
  integer(c_int32_t), parameter, public :: rm_subsonic = 0
  integer(c_int32_t), parameter, public :: rm_supersonic = 1
  integer(c_int32_t), parameter, public :: rm_weak = 0
  integer(c_int32_t), parameter, public :: rm_strong = 1

  public :: isentropic_temperature_ratio
  public :: isentropic_pressure_ratio
  public :: isentropic_density_ratio
  public :: isentropic_area_ratio
  public :: isentropic_mach_from_temperature_ratio
  public :: isentropic_mach_from_pressure_ratio
  public :: isentropic_mach_from_density_ratio
  public :: isentropic_mach_from_area_ratio
  public :: normal_shock_mach
  public :: normal_shock_pressure_ratio
  public :: normal_shock_density_ratio
  public :: normal_shock_temperature_ratio
  public :: normal_shock_total_pressure_ratio
  public :: normal_shock_pitot_ratio
  public :: oblique_shock_deflection
  public :: oblique_shock_downstream_mach
  public :: oblique_shock_max_deflection
  public :: oblique_shock_max_deflection_wave_angle
  public :: oblique_shock_sonic_wave_angle
  public :: oblique_shock_sonic_deflection
  public :: prandtl_meyer_angle
  public :: prandtl_meyer_max_angle
  public :: prandtl_meyer_mach
  public :: expansion_fan_mach
  public :: mach_angle
  public :: fanno_temperature_ratio
  public :: fanno_pressure_ratio
  public :: fanno_density_ratio
  public :: fanno_velocity_ratio
  public :: fanno_total_pressure_ratio
  public :: fanno_friction_parameter
  public :: rayleigh_pressure_ratio
  public :: rayleigh_temperature_ratio
  public :: rayleigh_density_ratio
  public :: rayleigh_velocity_ratio
  public :: rayleigh_total_temperature_ratio
  public :: rayleigh_total_pressure_ratio
  public :: normal_shock_mach_from_pressure_ratio
  public :: normal_shock_mach_from_density_ratio
  public :: normal_shock_mach_from_temperature_ratio
  public :: normal_shock_mach_from_total_pressure_ratio
  public :: normal_shock_mach_from_downstream_mach
  public :: fanno_mach_from_temperature_ratio
  public :: fanno_mach_from_pressure_ratio
  public :: rayleigh_mach_from_pressure_ratio
  public :: fanno_mach_from_friction_parameter
  public :: fanno_mach_from_total_pressure_ratio
  public :: rayleigh_mach_from_total_temperature_ratio
  public :: rayleigh_mach_from_total_pressure_ratio
  public :: oblique_shock_wave_angle

  type, bind(c) :: error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type

  interface isentropic_temperature_ratio
    module procedure isentropic_temperature_ratio_r64, isentropic_temperature_ratio_r32
  end interface isentropic_temperature_ratio
  interface isentropic_pressure_ratio
    module procedure isentropic_pressure_ratio_r64, isentropic_pressure_ratio_r32
  end interface isentropic_pressure_ratio
  interface isentropic_density_ratio
    module procedure isentropic_density_ratio_r64, isentropic_density_ratio_r32
  end interface isentropic_density_ratio
  interface isentropic_area_ratio
    module procedure isentropic_area_ratio_r64, isentropic_area_ratio_r32
  end interface isentropic_area_ratio
  interface isentropic_mach_from_temperature_ratio
    module procedure isentropic_mach_from_temperature_ratio_r64, isentropic_mach_from_temperature_ratio_r32
  end interface isentropic_mach_from_temperature_ratio
  interface isentropic_mach_from_pressure_ratio
    module procedure isentropic_mach_from_pressure_ratio_r64, isentropic_mach_from_pressure_ratio_r32
  end interface isentropic_mach_from_pressure_ratio
  interface isentropic_mach_from_density_ratio
    module procedure isentropic_mach_from_density_ratio_r64, isentropic_mach_from_density_ratio_r32
  end interface isentropic_mach_from_density_ratio
  interface isentropic_mach_from_area_ratio
    module procedure isentropic_mach_from_area_ratio_r64, isentropic_mach_from_area_ratio_r32
  end interface isentropic_mach_from_area_ratio
  interface normal_shock_mach
    module procedure normal_shock_mach_r64, normal_shock_mach_r32
  end interface normal_shock_mach
  interface normal_shock_pressure_ratio
    module procedure normal_shock_pressure_ratio_r64, normal_shock_pressure_ratio_r32
  end interface normal_shock_pressure_ratio
  interface normal_shock_density_ratio
    module procedure normal_shock_density_ratio_r64, normal_shock_density_ratio_r32
  end interface normal_shock_density_ratio
  interface normal_shock_temperature_ratio
    module procedure normal_shock_temperature_ratio_r64, normal_shock_temperature_ratio_r32
  end interface normal_shock_temperature_ratio
  interface normal_shock_total_pressure_ratio
    module procedure normal_shock_total_pressure_ratio_r64, normal_shock_total_pressure_ratio_r32
  end interface normal_shock_total_pressure_ratio
  interface normal_shock_pitot_ratio
    module procedure normal_shock_pitot_ratio_r64, normal_shock_pitot_ratio_r32
  end interface normal_shock_pitot_ratio
  interface oblique_shock_deflection
    module procedure oblique_shock_deflection_r64, oblique_shock_deflection_r32
  end interface oblique_shock_deflection
  interface oblique_shock_downstream_mach
    module procedure oblique_shock_downstream_mach_r64, oblique_shock_downstream_mach_r32
  end interface oblique_shock_downstream_mach
  interface oblique_shock_max_deflection
    module procedure oblique_shock_max_deflection_r64, oblique_shock_max_deflection_r32
  end interface oblique_shock_max_deflection
  interface oblique_shock_max_deflection_wave_angle
    module procedure oblique_shock_max_deflection_wave_angle_r64, oblique_shock_max_deflection_wave_angle_r32
  end interface oblique_shock_max_deflection_wave_angle
  interface oblique_shock_sonic_wave_angle
    module procedure oblique_shock_sonic_wave_angle_r64, oblique_shock_sonic_wave_angle_r32
  end interface oblique_shock_sonic_wave_angle
  interface oblique_shock_sonic_deflection
    module procedure oblique_shock_sonic_deflection_r64, oblique_shock_sonic_deflection_r32
  end interface oblique_shock_sonic_deflection
  interface prandtl_meyer_angle
    module procedure prandtl_meyer_angle_r64, prandtl_meyer_angle_r32
  end interface prandtl_meyer_angle
  interface prandtl_meyer_max_angle
    module procedure prandtl_meyer_max_angle_r64, prandtl_meyer_max_angle_r32
  end interface prandtl_meyer_max_angle
  interface prandtl_meyer_mach
    module procedure prandtl_meyer_mach_r64, prandtl_meyer_mach_r32
  end interface prandtl_meyer_mach
  interface expansion_fan_mach
    module procedure expansion_fan_mach_r64, expansion_fan_mach_r32
  end interface expansion_fan_mach
  interface mach_angle
    module procedure mach_angle_r64, mach_angle_r32
  end interface mach_angle
  interface fanno_temperature_ratio
    module procedure fanno_temperature_ratio_r64, fanno_temperature_ratio_r32
  end interface fanno_temperature_ratio
  interface fanno_pressure_ratio
    module procedure fanno_pressure_ratio_r64, fanno_pressure_ratio_r32
  end interface fanno_pressure_ratio
  interface fanno_density_ratio
    module procedure fanno_density_ratio_r64, fanno_density_ratio_r32
  end interface fanno_density_ratio
  interface fanno_velocity_ratio
    module procedure fanno_velocity_ratio_r64, fanno_velocity_ratio_r32
  end interface fanno_velocity_ratio
  interface fanno_total_pressure_ratio
    module procedure fanno_total_pressure_ratio_r64, fanno_total_pressure_ratio_r32
  end interface fanno_total_pressure_ratio
  interface fanno_friction_parameter
    module procedure fanno_friction_parameter_r64, fanno_friction_parameter_r32
  end interface fanno_friction_parameter
  interface rayleigh_pressure_ratio
    module procedure rayleigh_pressure_ratio_r64, rayleigh_pressure_ratio_r32
  end interface rayleigh_pressure_ratio
  interface rayleigh_temperature_ratio
    module procedure rayleigh_temperature_ratio_r64, rayleigh_temperature_ratio_r32
  end interface rayleigh_temperature_ratio
  interface rayleigh_density_ratio
    module procedure rayleigh_density_ratio_r64, rayleigh_density_ratio_r32
  end interface rayleigh_density_ratio
  interface rayleigh_velocity_ratio
    module procedure rayleigh_velocity_ratio_r64, rayleigh_velocity_ratio_r32
  end interface rayleigh_velocity_ratio
  interface rayleigh_total_temperature_ratio
    module procedure rayleigh_total_temperature_ratio_r64, rayleigh_total_temperature_ratio_r32
  end interface rayleigh_total_temperature_ratio
  interface rayleigh_total_pressure_ratio
    module procedure rayleigh_total_pressure_ratio_r64, rayleigh_total_pressure_ratio_r32
  end interface rayleigh_total_pressure_ratio
  interface normal_shock_mach_from_pressure_ratio
    module procedure normal_shock_mach_from_pressure_ratio_r64, normal_shock_mach_from_pressure_ratio_r32
  end interface normal_shock_mach_from_pressure_ratio
  interface normal_shock_mach_from_density_ratio
    module procedure normal_shock_mach_from_density_ratio_r64, normal_shock_mach_from_density_ratio_r32
  end interface normal_shock_mach_from_density_ratio
  interface normal_shock_mach_from_temperature_ratio
    module procedure normal_shock_mach_from_temperature_ratio_r64, normal_shock_mach_from_temperature_ratio_r32
  end interface normal_shock_mach_from_temperature_ratio
  interface normal_shock_mach_from_total_pressure_ratio
    module procedure normal_shock_mach_from_total_pressure_ratio_r64, normal_shock_mach_from_total_pressure_ratio_r32
  end interface normal_shock_mach_from_total_pressure_ratio
  interface normal_shock_mach_from_downstream_mach
    module procedure normal_shock_mach_from_downstream_mach_r64, normal_shock_mach_from_downstream_mach_r32
  end interface normal_shock_mach_from_downstream_mach
  interface fanno_mach_from_temperature_ratio
    module procedure fanno_mach_from_temperature_ratio_r64, fanno_mach_from_temperature_ratio_r32
  end interface fanno_mach_from_temperature_ratio
  interface fanno_mach_from_pressure_ratio
    module procedure fanno_mach_from_pressure_ratio_r64, fanno_mach_from_pressure_ratio_r32
  end interface fanno_mach_from_pressure_ratio
  interface rayleigh_mach_from_pressure_ratio
    module procedure rayleigh_mach_from_pressure_ratio_r64, rayleigh_mach_from_pressure_ratio_r32
  end interface rayleigh_mach_from_pressure_ratio
  interface fanno_mach_from_friction_parameter
    module procedure fanno_mach_from_friction_parameter_r64, fanno_mach_from_friction_parameter_r32
  end interface fanno_mach_from_friction_parameter
  interface fanno_mach_from_total_pressure_ratio
    module procedure fanno_mach_from_total_pressure_ratio_r64, fanno_mach_from_total_pressure_ratio_r32
  end interface fanno_mach_from_total_pressure_ratio
  interface rayleigh_mach_from_total_temperature_ratio
    module procedure rayleigh_mach_from_total_temperature_ratio_r64, rayleigh_mach_from_total_temperature_ratio_r32
  end interface rayleigh_mach_from_total_temperature_ratio
  interface rayleigh_mach_from_total_pressure_ratio
    module procedure rayleigh_mach_from_total_pressure_ratio_r64, rayleigh_mach_from_total_pressure_ratio_r32
  end interface rayleigh_mach_from_total_pressure_ratio
  interface oblique_shock_wave_angle
    module procedure oblique_shock_wave_angle_r64, oblique_shock_wave_angle_r32
  end interface oblique_shock_wave_angle

  interface
    pure function c_error_kind(code) bind(c, name="rm_comp_error_kind") result(kind)
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function

    function c_error_kind_name(code) bind(c, name="rm_comp_error_kind_name") result(text)
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: text
    end function

    function c_version() bind(c, name="rm_comp_version") result(text)
      import
      type(c_ptr) :: text
    end function

    pure function c_strlen(text) bind(c, name="strlen") result(length)
      import
      type(c_ptr), value :: text
      integer(c_size_t) :: length
    end function

    function c_isentropic_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_temperature_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_temperature_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_density_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_density_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_density_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_density_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_area_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_area_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_area_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_area_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_mach_from_temperature_ratio_r64(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_mach_from_temperature_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_mach_from_temperature_ratio_r32(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_mach_from_temperature_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_mach_from_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_mach_from_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_mach_from_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_mach_from_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_mach_from_density_ratio_r64(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_mach_from_density_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_mach_from_density_ratio_r32(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_mach_from_density_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_mach_from_area_ratio_r64(gamma, &
      ratio, &
      regime, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_mach_from_area_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      integer(c_int32_t), value :: regime
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_isentropic_mach_from_area_ratio_r32(gamma, &
      ratio, &
      regime, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_mach_from_area_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      integer(c_int32_t), value :: regime
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_mach_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_mach") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_mach_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_mach_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_density_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_density_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_density_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_density_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_temperature_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_temperature_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_total_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_total_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_total_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_total_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_pitot_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_pitot_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_pitot_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_pitot_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_deflection_r64(gamma, &
      mach, &
      beta, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_deflection") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), value :: beta
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_deflection_r32(gamma, &
      mach, &
      beta, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_deflection_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), value :: beta
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_downstream_mach_r64(gamma, &
      mach, &
      beta, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_downstream_mach") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), value :: beta
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_downstream_mach_r32(gamma, &
      mach, &
      beta, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_downstream_mach_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), value :: beta
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_max_deflection_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_max_deflection") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_max_deflection_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_max_deflection_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_max_deflection_wave_angle_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_max_deflection_wave_angle") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_max_deflection_wave_angle_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_max_deflection_wave_angle_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_sonic_wave_angle_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_sonic_wave_angle") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_sonic_wave_angle_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_sonic_wave_angle_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_sonic_deflection_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_sonic_deflection") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_sonic_deflection_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_sonic_deflection_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_prandtl_meyer_angle_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_prandtl_meyer_angle") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_prandtl_meyer_angle_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_prandtl_meyer_angle_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_prandtl_meyer_max_angle_r64(gamma, &
      out, &
      detail) &
        bind(c, name="rm_comp_prandtl_meyer_max_angle") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_prandtl_meyer_max_angle_r32(gamma, &
      out, &
      detail) &
        bind(c, name="rm_comp_prandtl_meyer_max_angle_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_prandtl_meyer_mach_r64(gamma, &
      nu, &
      out, &
      detail) &
        bind(c, name="rm_comp_prandtl_meyer_mach") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: nu
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_prandtl_meyer_mach_r32(gamma, &
      nu, &
      out, &
      detail) &
        bind(c, name="rm_comp_prandtl_meyer_mach_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: nu
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_expansion_fan_mach_r64(gamma, &
      mach, &
      turn, &
      out, &
      detail) &
        bind(c, name="rm_comp_expansion_fan_mach") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), value :: turn
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_expansion_fan_mach_r32(gamma, &
      mach, &
      turn, &
      out, &
      detail) &
        bind(c, name="rm_comp_expansion_fan_mach_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), value :: turn
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_mach_angle_r64(mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_mach_angle") result(code)
      import
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_mach_angle_r32(mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_mach_angle_f32") result(code)
      import
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_temperature_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_temperature_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_density_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_density_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_density_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_density_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_velocity_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_velocity_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_velocity_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_velocity_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_total_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_total_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_total_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_total_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_friction_parameter_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_friction_parameter") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_friction_parameter_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_friction_parameter_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_temperature_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_temperature_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_density_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_density_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_density_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_density_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_velocity_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_velocity_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_velocity_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_velocity_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_total_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_total_temperature_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_total_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_total_temperature_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_total_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_total_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_total_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_total_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_mach_from_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_mach_from_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_mach_from_density_ratio_r64(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_density_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_mach_from_density_ratio_r32(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_density_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_mach_from_temperature_ratio_r64(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_temperature_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_mach_from_temperature_ratio_r32(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_temperature_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_mach_from_total_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_total_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_mach_from_total_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_total_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_mach_from_downstream_mach_r64(gamma, &
      mach2, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_downstream_mach") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach2
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_normal_shock_mach_from_downstream_mach_r32(gamma, &
      mach2, &
      out, &
      detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_downstream_mach_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach2
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_mach_from_temperature_ratio_r64(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_mach_from_temperature_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_mach_from_temperature_ratio_r32(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_mach_from_temperature_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_mach_from_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_mach_from_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_mach_from_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_mach_from_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_mach_from_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_mach_from_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_mach_from_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_mach_from_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_mach_from_friction_parameter_r64(gamma, &
      value, &
      regime, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_mach_from_friction_parameter") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: value
      integer(c_int32_t), value :: regime
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_mach_from_friction_parameter_r32(gamma, &
      value, &
      regime, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_mach_from_friction_parameter_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: value
      integer(c_int32_t), value :: regime
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_mach_from_total_pressure_ratio_r64(gamma, &
      ratio, &
      regime, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_mach_from_total_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      integer(c_int32_t), value :: regime
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_fanno_mach_from_total_pressure_ratio_r32(gamma, &
      ratio, &
      regime, &
      out, &
      detail) &
        bind(c, name="rm_comp_fanno_mach_from_total_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      integer(c_int32_t), value :: regime
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_mach_from_total_temperature_ratio_r64(gamma, &
      ratio, &
      regime, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_mach_from_total_temperature_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      integer(c_int32_t), value :: regime
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_mach_from_total_temperature_ratio_r32(gamma, &
      ratio, &
      regime, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_mach_from_total_temperature_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      integer(c_int32_t), value :: regime
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_mach_from_total_pressure_ratio_r64(gamma, &
      ratio, &
      regime, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_mach_from_total_pressure_ratio") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: ratio
      integer(c_int32_t), value :: regime
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_rayleigh_mach_from_total_pressure_ratio_r32(gamma, &
      ratio, &
      regime, &
      out, &
      detail) &
        bind(c, name="rm_comp_rayleigh_mach_from_total_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: ratio
      integer(c_int32_t), value :: regime
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_wave_angle_r64(gamma, &
      mach, &
      theta, &
      branch, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_wave_angle") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: mach
      real(c_double), value :: theta
      integer(c_int32_t), value :: branch
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function

    function c_oblique_shock_wave_angle_r32(gamma, &
      mach, &
      theta, &
      branch, &
      out, &
      detail) &
        bind(c, name="rm_comp_oblique_shock_wave_angle_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: mach
      real(c_float), value :: theta
      integer(c_int32_t), value :: branch
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
  end interface

  ! BEGIN GENERATED MEASURED SPEC (tools/gen_fortran_measured.py)
  public :: measured, measured_result, note_text
  integer(c_int32_t), parameter, public :: rm_bad_std_dev = 7
  integer(c_int32_t), parameter, public :: rm_bad_correlation = 8
  integer(c_int32_t), parameter, public :: rm_unavailable = 9
  integer(c_int32_t), parameter, public :: rm_note_near_limit = 1
  integer(c_int32_t), parameter, public :: rm_note_unavailable = 2

  ! One measured input: a value and its standard deviation (0 for an exact input).
  type :: measured
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
  end type

  ! One measured output. note is the packed C note (0 for none); note_kind is
  ! rm_note_near_limit or rm_note_unavailable; note_input is the 1-based position of the
  ! input that the note names (0 for none). gradient holds d(output)/d(input) in plain order.
  type :: measured_result
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    integer(c_int32_t) :: note = 0
    integer(c_int32_t) :: note_kind = 0
    integer(c_int32_t) :: note_input = 0
    real(c_double), allocatable :: gradient(:)
  end type

  type, bind(c) :: c_measured_out
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    integer(c_int32_t) :: note = 0
  end type

  interface isentropic_temperature_ratio
    module procedure isentropic_temperature_ratio_measured
  end interface isentropic_temperature_ratio
  interface isentropic_pressure_ratio
    module procedure isentropic_pressure_ratio_measured
  end interface isentropic_pressure_ratio
  interface isentropic_density_ratio
    module procedure isentropic_density_ratio_measured
  end interface isentropic_density_ratio
  interface isentropic_area_ratio
    module procedure isentropic_area_ratio_measured
  end interface isentropic_area_ratio
  interface isentropic_mach_from_temperature_ratio
    module procedure isentropic_mach_from_temperature_ratio_measured
  end interface isentropic_mach_from_temperature_ratio
  interface isentropic_mach_from_pressure_ratio
    module procedure isentropic_mach_from_pressure_ratio_measured
  end interface isentropic_mach_from_pressure_ratio
  interface isentropic_mach_from_density_ratio
    module procedure isentropic_mach_from_density_ratio_measured
  end interface isentropic_mach_from_density_ratio
  interface isentropic_mach_from_area_ratio
    module procedure isentropic_mach_from_area_ratio_measured
  end interface isentropic_mach_from_area_ratio
  interface normal_shock_mach
    module procedure normal_shock_mach_measured
  end interface normal_shock_mach
  interface normal_shock_pressure_ratio
    module procedure normal_shock_pressure_ratio_measured
  end interface normal_shock_pressure_ratio
  interface normal_shock_density_ratio
    module procedure normal_shock_density_ratio_measured
  end interface normal_shock_density_ratio
  interface normal_shock_temperature_ratio
    module procedure normal_shock_temperature_ratio_measured
  end interface normal_shock_temperature_ratio
  interface normal_shock_total_pressure_ratio
    module procedure normal_shock_total_pressure_ratio_measured
  end interface normal_shock_total_pressure_ratio
  interface normal_shock_pitot_ratio
    module procedure normal_shock_pitot_ratio_measured
  end interface normal_shock_pitot_ratio
  interface oblique_shock_deflection
    module procedure oblique_shock_deflection_measured
  end interface oblique_shock_deflection
  interface oblique_shock_downstream_mach
    module procedure oblique_shock_downstream_mach_measured
  end interface oblique_shock_downstream_mach
  interface oblique_shock_max_deflection
    module procedure oblique_shock_max_deflection_measured
  end interface oblique_shock_max_deflection
  interface oblique_shock_max_deflection_wave_angle
    module procedure oblique_shock_max_deflection_wave_angle_measured
  end interface oblique_shock_max_deflection_wave_angle
  interface oblique_shock_sonic_wave_angle
    module procedure oblique_shock_sonic_wave_angle_measured
  end interface oblique_shock_sonic_wave_angle
  interface oblique_shock_sonic_deflection
    module procedure oblique_shock_sonic_deflection_measured
  end interface oblique_shock_sonic_deflection
  interface prandtl_meyer_angle
    module procedure prandtl_meyer_angle_measured
  end interface prandtl_meyer_angle
  interface prandtl_meyer_max_angle
    module procedure prandtl_meyer_max_angle_measured
  end interface prandtl_meyer_max_angle
  interface prandtl_meyer_mach
    module procedure prandtl_meyer_mach_measured
  end interface prandtl_meyer_mach
  interface expansion_fan_mach
    module procedure expansion_fan_mach_measured
  end interface expansion_fan_mach
  interface mach_angle
    module procedure mach_angle_measured
  end interface mach_angle
  interface fanno_temperature_ratio
    module procedure fanno_temperature_ratio_measured
  end interface fanno_temperature_ratio
  interface fanno_pressure_ratio
    module procedure fanno_pressure_ratio_measured
  end interface fanno_pressure_ratio
  interface fanno_density_ratio
    module procedure fanno_density_ratio_measured
  end interface fanno_density_ratio
  interface fanno_velocity_ratio
    module procedure fanno_velocity_ratio_measured
  end interface fanno_velocity_ratio
  interface fanno_total_pressure_ratio
    module procedure fanno_total_pressure_ratio_measured
  end interface fanno_total_pressure_ratio
  interface fanno_friction_parameter
    module procedure fanno_friction_parameter_measured
  end interface fanno_friction_parameter
  interface rayleigh_pressure_ratio
    module procedure rayleigh_pressure_ratio_measured
  end interface rayleigh_pressure_ratio
  interface rayleigh_temperature_ratio
    module procedure rayleigh_temperature_ratio_measured
  end interface rayleigh_temperature_ratio
  interface rayleigh_density_ratio
    module procedure rayleigh_density_ratio_measured
  end interface rayleigh_density_ratio
  interface rayleigh_velocity_ratio
    module procedure rayleigh_velocity_ratio_measured
  end interface rayleigh_velocity_ratio
  interface rayleigh_total_temperature_ratio
    module procedure rayleigh_total_temperature_ratio_measured
  end interface rayleigh_total_temperature_ratio
  interface rayleigh_total_pressure_ratio
    module procedure rayleigh_total_pressure_ratio_measured
  end interface rayleigh_total_pressure_ratio
  interface normal_shock_mach_from_pressure_ratio
    module procedure normal_shock_mach_from_pressure_ratio_measured
  end interface normal_shock_mach_from_pressure_ratio
  interface normal_shock_mach_from_density_ratio
    module procedure normal_shock_mach_from_density_ratio_measured
  end interface normal_shock_mach_from_density_ratio
  interface normal_shock_mach_from_temperature_ratio
    module procedure normal_shock_mach_from_temperature_ratio_measured
  end interface normal_shock_mach_from_temperature_ratio
  interface normal_shock_mach_from_total_pressure_ratio
    module procedure normal_shock_mach_from_total_pressure_ratio_measured
  end interface normal_shock_mach_from_total_pressure_ratio
  interface normal_shock_mach_from_downstream_mach
    module procedure normal_shock_mach_from_downstream_mach_measured
  end interface normal_shock_mach_from_downstream_mach
  interface fanno_mach_from_temperature_ratio
    module procedure fanno_mach_from_temperature_ratio_measured
  end interface fanno_mach_from_temperature_ratio
  interface fanno_mach_from_pressure_ratio
    module procedure fanno_mach_from_pressure_ratio_measured
  end interface fanno_mach_from_pressure_ratio
  interface rayleigh_mach_from_pressure_ratio
    module procedure rayleigh_mach_from_pressure_ratio_measured
  end interface rayleigh_mach_from_pressure_ratio
  interface fanno_mach_from_friction_parameter
    module procedure fanno_mach_from_friction_parameter_measured
  end interface fanno_mach_from_friction_parameter
  interface fanno_mach_from_total_pressure_ratio
    module procedure fanno_mach_from_total_pressure_ratio_measured
  end interface fanno_mach_from_total_pressure_ratio
  interface rayleigh_mach_from_total_temperature_ratio
    module procedure rayleigh_mach_from_total_temperature_ratio_measured
  end interface rayleigh_mach_from_total_temperature_ratio
  interface rayleigh_mach_from_total_pressure_ratio
    module procedure rayleigh_mach_from_total_pressure_ratio_measured
  end interface rayleigh_mach_from_total_pressure_ratio
  interface oblique_shock_wave_angle
    module procedure oblique_shock_wave_angle_measured
  end interface oblique_shock_wave_angle
  interface
    function c_note_text(note) bind(c, name="rm_fluid_compressible_note_text") result(text)
      import
      integer(c_int32_t), value :: note
      type(c_ptr) :: text
    end function
    function c_isentropic_temperature_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_isentropic_temperature_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_pressure_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_isentropic_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_density_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_isentropic_density_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_area_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_isentropic_area_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_mach_from_temperature_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_isentropic_mach_from_temperature_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_mach_from_pressure_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_isentropic_mach_from_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_mach_from_density_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_isentropic_mach_from_density_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_mach_from_area_ratio_prop(values, std_devs, correlation, &
        regime, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_isentropic_mach_from_area_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      integer(c_int32_t), value :: regime
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_normal_shock_mach_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_normal_shock_mach_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_normal_shock_pressure_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_normal_shock_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_normal_shock_density_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_normal_shock_density_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_normal_shock_temperature_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_normal_shock_temperature_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_normal_shock_total_pressure_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_normal_shock_total_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_normal_shock_pitot_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_normal_shock_pitot_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_oblique_shock_deflection_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_oblique_shock_deflection_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_oblique_shock_downstream_mach_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_oblique_shock_downstream_mach_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_oblique_shock_max_deflection_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_oblique_shock_max_deflection_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_oblique_shock_max_deflection_wave_angle_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_oblique_shock_max_deflection_wave_angle_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_oblique_shock_sonic_wave_angle_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_oblique_shock_sonic_wave_angle_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_oblique_shock_sonic_deflection_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_oblique_shock_sonic_deflection_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_prandtl_meyer_angle_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_prandtl_meyer_angle_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_prandtl_meyer_max_angle_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_prandtl_meyer_max_angle_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_prandtl_meyer_mach_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_prandtl_meyer_mach_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_expansion_fan_mach_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_expansion_fan_mach_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_mach_angle_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_mach_angle_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_fanno_temperature_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_fanno_temperature_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_fanno_pressure_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_fanno_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_fanno_density_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_fanno_density_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_fanno_velocity_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_fanno_velocity_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_fanno_total_pressure_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_fanno_total_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_fanno_friction_parameter_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_fanno_friction_parameter_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_rayleigh_pressure_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_rayleigh_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_rayleigh_temperature_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_rayleigh_temperature_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_rayleigh_density_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_rayleigh_density_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_rayleigh_velocity_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_rayleigh_velocity_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_rayleigh_total_temperature_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_rayleigh_total_temperature_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_rayleigh_total_pressure_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_rayleigh_total_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_normal_shock_mach_from_pressure_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_normal_shock_mach_from_density_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_density_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_normal_shock_mach_from_temperature_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_temperature_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_normal_shock_mach_from_total_pressure_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_total_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_normal_shock_mach_from_downstream_mach_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_normal_shock_mach_from_downstream_mach_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_fanno_mach_from_temperature_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_fanno_mach_from_temperature_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_fanno_mach_from_pressure_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_fanno_mach_from_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_rayleigh_mach_from_pressure_ratio_prop(values, std_devs, correlation, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_rayleigh_mach_from_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_fanno_mach_from_friction_parameter_prop(values, std_devs, correlation, &
        regime, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_fanno_mach_from_friction_parameter_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      integer(c_int32_t), value :: regime
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_fanno_mach_from_total_pressure_ratio_prop(values, std_devs, correlation, &
        regime, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_fanno_mach_from_total_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      integer(c_int32_t), value :: regime
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_rayleigh_mach_from_total_temperature_ratio_prop(values, std_devs, correlation, &
        regime, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_rayleigh_mach_from_total_temperature_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      integer(c_int32_t), value :: regime
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_rayleigh_mach_from_total_pressure_ratio_prop(values, std_devs, correlation, &
        regime, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_rayleigh_mach_from_total_pressure_ratio_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      integer(c_int32_t), value :: regime
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_oblique_shock_wave_angle_prop(values, std_devs, correlation, &
        branch, &
        out, out_grad, detail) &
        bind(c, name="rm_comp_oblique_shock_wave_angle_propagate") result(code)
      import
      real(c_double), intent(in) :: values(*), std_devs(*)
      type(c_ptr), value :: correlation
      integer(c_int32_t), value :: branch
      type(c_measured_out), intent(inout) :: out
      real(c_double), intent(inout) :: out_grad(*)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
  end interface
  ! END GENERATED MEASURED SPEC
contains

  ! The error kind of a status: one of the rm_ constants.
  integer(c_int32_t) function error_kind(status)
    integer(c_int32_t), intent(in) :: status
    error_kind = c_error_kind(status)
  end function

  ! The name of the error kind of a status.
  function error_kind_name(status) result(name)
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: name
    name = from_c(c_error_kind_name(status))
  end function

  ! The argument of the C function that the status names, counted from 0; -1 for none.
  integer function error_position(status)
    integer(c_int32_t), intent(in) :: status
    error_position = int(status / 256) - 1
  end function

  ! The name of the input that was refused, or an empty text.
  function error_field(detail) result(name)
    type(error_detail), intent(in) :: detail
    character(len=:), allocatable :: name
    integer :: i
    name = ""
    do i = 1, size(detail%field)
      if (detail%field(i) == c_null_char) exit
      name = name // detail%field(i)
    end do
  end function

  function library_version() result(version)
    character(len=:), allocatable :: version
    version = from_c(c_version())
  end function

  function from_c(text) result(copy)
    type(c_ptr), intent(in) :: text
    character(len=:), allocatable :: copy
    character(kind=c_char), pointer :: chars(:)
    integer :: i
    call c_f_pointer(text, chars, [c_strlen(text)])
    allocate (character(len=size(chars)) :: copy)
    do i = 1, size(chars)
      copy(i:i) = chars(i)
    end do
  end function

  subroutine isentropic_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_density_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_density_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_density_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_density_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_area_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_area_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_area_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_area_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_mach_from_temperature_ratio_r64(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_mach_from_temperature_ratio_r64(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_mach_from_temperature_ratio_r32(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_mach_from_temperature_ratio_r32(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_mach_from_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_mach_from_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_mach_from_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_mach_from_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_mach_from_density_ratio_r64(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_mach_from_density_ratio_r64(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_mach_from_density_ratio_r32(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_mach_from_density_ratio_r32(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_mach_from_area_ratio_r64(gamma, &
      ratio, &
      regime, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    integer(c_int32_t), intent(in) :: regime
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_mach_from_area_ratio_r64(gamma, &
      ratio, &
      regime, &
      out, &
      detail)
  end subroutine

  subroutine isentropic_mach_from_area_ratio_r32(gamma, &
      ratio, &
      regime, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    integer(c_int32_t), intent(in) :: regime
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_mach_from_area_ratio_r32(gamma, &
      ratio, &
      regime, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_mach_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_mach_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_mach_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_mach_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_density_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_density_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_density_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_density_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_total_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_total_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_total_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_total_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_pitot_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_pitot_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_pitot_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_pitot_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_deflection_r64(gamma, &
      mach, &
      beta, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(in) :: beta
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_deflection_r64(gamma, &
      mach, &
      beta, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_deflection_r32(gamma, &
      mach, &
      beta, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(in) :: beta
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_deflection_r32(gamma, &
      mach, &
      beta, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_downstream_mach_r64(gamma, &
      mach, &
      beta, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(in) :: beta
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_downstream_mach_r64(gamma, &
      mach, &
      beta, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_downstream_mach_r32(gamma, &
      mach, &
      beta, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(in) :: beta
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_downstream_mach_r32(gamma, &
      mach, &
      beta, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_max_deflection_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_max_deflection_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_max_deflection_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_max_deflection_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_max_deflection_wave_angle_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_max_deflection_wave_angle_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_max_deflection_wave_angle_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_max_deflection_wave_angle_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_sonic_wave_angle_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_sonic_wave_angle_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_sonic_wave_angle_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_sonic_wave_angle_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_sonic_deflection_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_sonic_deflection_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_sonic_deflection_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_sonic_deflection_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine prandtl_meyer_angle_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_prandtl_meyer_angle_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine prandtl_meyer_angle_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_prandtl_meyer_angle_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine prandtl_meyer_max_angle_r64(gamma, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_prandtl_meyer_max_angle_r64(gamma, &
      out, &
      detail)
  end subroutine

  subroutine prandtl_meyer_max_angle_r32(gamma, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_prandtl_meyer_max_angle_r32(gamma, &
      out, &
      detail)
  end subroutine

  subroutine prandtl_meyer_mach_r64(gamma, &
      nu, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: nu
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_prandtl_meyer_mach_r64(gamma, &
      nu, &
      out, &
      detail)
  end subroutine

  subroutine prandtl_meyer_mach_r32(gamma, &
      nu, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: nu
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_prandtl_meyer_mach_r32(gamma, &
      nu, &
      out, &
      detail)
  end subroutine

  subroutine expansion_fan_mach_r64(gamma, &
      mach, &
      turn, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(in) :: turn
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_expansion_fan_mach_r64(gamma, &
      mach, &
      turn, &
      out, &
      detail)
  end subroutine

  subroutine expansion_fan_mach_r32(gamma, &
      mach, &
      turn, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(in) :: turn
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_expansion_fan_mach_r32(gamma, &
      mach, &
      turn, &
      out, &
      detail)
  end subroutine

  subroutine mach_angle_r64(mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_mach_angle_r64(mach, &
      out, &
      detail)
  end subroutine

  subroutine mach_angle_r32(mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_mach_angle_r32(mach, &
      out, &
      detail)
  end subroutine

  subroutine fanno_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine fanno_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine fanno_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine fanno_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine fanno_density_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_density_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine fanno_density_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_density_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine fanno_velocity_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_velocity_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine fanno_velocity_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_velocity_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine fanno_total_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_total_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine fanno_total_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_total_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine fanno_friction_parameter_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_friction_parameter_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine fanno_friction_parameter_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_friction_parameter_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_density_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_density_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_density_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_density_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_velocity_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_velocity_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_velocity_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_velocity_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_total_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_total_temperature_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_total_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_total_temperature_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_total_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_total_pressure_ratio_r64(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_total_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_total_pressure_ratio_r32(gamma, &
      mach, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_mach_from_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_mach_from_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_mach_from_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_mach_from_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_mach_from_density_ratio_r64(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_mach_from_density_ratio_r64(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_mach_from_density_ratio_r32(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_mach_from_density_ratio_r32(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_mach_from_temperature_ratio_r64(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_mach_from_temperature_ratio_r64(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_mach_from_temperature_ratio_r32(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_mach_from_temperature_ratio_r32(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_mach_from_total_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_mach_from_total_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_mach_from_total_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_mach_from_total_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_mach_from_downstream_mach_r64(gamma, &
      mach2, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach2
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_mach_from_downstream_mach_r64(gamma, &
      mach2, &
      out, &
      detail)
  end subroutine

  subroutine normal_shock_mach_from_downstream_mach_r32(gamma, &
      mach2, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach2
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_normal_shock_mach_from_downstream_mach_r32(gamma, &
      mach2, &
      out, &
      detail)
  end subroutine

  subroutine fanno_mach_from_temperature_ratio_r64(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_mach_from_temperature_ratio_r64(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine fanno_mach_from_temperature_ratio_r32(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_mach_from_temperature_ratio_r32(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine fanno_mach_from_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_mach_from_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine fanno_mach_from_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_mach_from_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_mach_from_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_mach_from_pressure_ratio_r64(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_mach_from_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_mach_from_pressure_ratio_r32(gamma, &
      ratio, &
      out, &
      detail)
  end subroutine

  subroutine fanno_mach_from_friction_parameter_r64(gamma, &
      value, &
      regime, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: value
    integer(c_int32_t), intent(in) :: regime
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_mach_from_friction_parameter_r64(gamma, &
      value, &
      regime, &
      out, &
      detail)
  end subroutine

  subroutine fanno_mach_from_friction_parameter_r32(gamma, &
      value, &
      regime, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: value
    integer(c_int32_t), intent(in) :: regime
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_mach_from_friction_parameter_r32(gamma, &
      value, &
      regime, &
      out, &
      detail)
  end subroutine

  subroutine fanno_mach_from_total_pressure_ratio_r64(gamma, &
      ratio, &
      regime, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    integer(c_int32_t), intent(in) :: regime
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_mach_from_total_pressure_ratio_r64(gamma, &
      ratio, &
      regime, &
      out, &
      detail)
  end subroutine

  subroutine fanno_mach_from_total_pressure_ratio_r32(gamma, &
      ratio, &
      regime, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    integer(c_int32_t), intent(in) :: regime
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_fanno_mach_from_total_pressure_ratio_r32(gamma, &
      ratio, &
      regime, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_mach_from_total_temperature_ratio_r64(gamma, &
      ratio, &
      regime, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    integer(c_int32_t), intent(in) :: regime
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_mach_from_total_temperature_ratio_r64(gamma, &
      ratio, &
      regime, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_mach_from_total_temperature_ratio_r32(gamma, &
      ratio, &
      regime, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    integer(c_int32_t), intent(in) :: regime
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_mach_from_total_temperature_ratio_r32(gamma, &
      ratio, &
      regime, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_mach_from_total_pressure_ratio_r64(gamma, &
      ratio, &
      regime, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: ratio
    integer(c_int32_t), intent(in) :: regime
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_mach_from_total_pressure_ratio_r64(gamma, &
      ratio, &
      regime, &
      out, &
      detail)
  end subroutine

  subroutine rayleigh_mach_from_total_pressure_ratio_r32(gamma, &
      ratio, &
      regime, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: ratio
    integer(c_int32_t), intent(in) :: regime
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_rayleigh_mach_from_total_pressure_ratio_r32(gamma, &
      ratio, &
      regime, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_wave_angle_r64(gamma, &
      mach, &
      theta, &
      branch, &
      out, &
      status, &
      detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: mach
    real(c_double), intent(in) :: theta
    integer(c_int32_t), intent(in) :: branch
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_wave_angle_r64(gamma, &
      mach, &
      theta, &
      branch, &
      out, &
      detail)
  end subroutine

  subroutine oblique_shock_wave_angle_r32(gamma, &
      mach, &
      theta, &
      branch, &
      out, &
      status, &
      detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: mach
    real(c_float), intent(in) :: theta
    integer(c_int32_t), intent(in) :: branch
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_oblique_shock_wave_angle_r32(gamma, &
      mach, &
      theta, &
      branch, &
      out, &
      detail)
  end subroutine
  ! BEGIN GENERATED MEASURED PROCEDURES (tools/gen_fortran_measured.py)
  ! The text of a note (the note component of a measured_result).
  function note_text(note) result(text)
    integer(c_int32_t), intent(in) :: note
    character(len=:), allocatable :: text
    text = from_c(c_note_text(note))
  end function

  subroutine isentropic_temperature_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_isentropic_temperature_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine isentropic_pressure_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_isentropic_pressure_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine isentropic_density_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_isentropic_density_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine isentropic_area_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_isentropic_area_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine isentropic_mach_from_temperature_ratio_measured(gamma, ratio, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_isentropic_mach_from_temperature_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine isentropic_mach_from_pressure_ratio_measured(gamma, ratio, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_isentropic_mach_from_pressure_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine isentropic_mach_from_density_ratio_measured(gamma, ratio, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_isentropic_mach_from_density_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine isentropic_mach_from_area_ratio_measured(gamma, ratio, regime, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    integer(c_int32_t), intent(in) :: regime
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_isentropic_mach_from_area_ratio_prop(v, u, cp, &
      regime, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine normal_shock_mach_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_normal_shock_mach_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine normal_shock_pressure_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_normal_shock_pressure_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine normal_shock_density_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_normal_shock_density_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine normal_shock_temperature_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_normal_shock_temperature_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine normal_shock_total_pressure_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_normal_shock_total_pressure_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine normal_shock_pitot_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_normal_shock_pitot_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine oblique_shock_deflection_measured(gamma, mach, beta, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach, beta
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(3), u(3), cm(9)
    real(c_double) :: g(3)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(3))
    out%gradient = out%value
    v = [gamma%value, mach%value, beta%value]
    u = [gamma%std_dev, mach%std_dev, beta%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 3 .or. size(correlation, 2) /= 3) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_oblique_shock_deflection_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine oblique_shock_downstream_mach_measured(gamma, mach, beta, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach, beta
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(3), u(3), cm(9)
    real(c_double) :: g(3)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(3))
    out%gradient = out%value
    v = [gamma%value, mach%value, beta%value]
    u = [gamma%std_dev, mach%std_dev, beta%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 3 .or. size(correlation, 2) /= 3) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_oblique_shock_downstream_mach_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine oblique_shock_max_deflection_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_oblique_shock_max_deflection_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine oblique_shock_max_deflection_wave_angle_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_oblique_shock_max_deflection_wave_angle_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine oblique_shock_sonic_wave_angle_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_oblique_shock_sonic_wave_angle_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine oblique_shock_sonic_deflection_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_oblique_shock_sonic_deflection_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine prandtl_meyer_angle_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_prandtl_meyer_angle_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine prandtl_meyer_max_angle_measured(gamma, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(1), u(1), cm(1)
    real(c_double) :: g(1)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(1))
    out%gradient = out%value
    v = [gamma%value]
    u = [gamma%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 1 .or. size(correlation, 2) /= 1) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_prandtl_meyer_max_angle_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine prandtl_meyer_mach_measured(gamma, nu, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, nu
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, nu%value]
    u = [gamma%std_dev, nu%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_prandtl_meyer_mach_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine expansion_fan_mach_measured(gamma, mach, turn, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach, turn
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(3), u(3), cm(9)
    real(c_double) :: g(3)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(3))
    out%gradient = out%value
    v = [gamma%value, mach%value, turn%value]
    u = [gamma%std_dev, mach%std_dev, turn%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 3 .or. size(correlation, 2) /= 3) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_expansion_fan_mach_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine mach_angle_measured(mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(1), u(1), cm(1)
    real(c_double) :: g(1)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(1))
    out%gradient = out%value
    v = [mach%value]
    u = [mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 1 .or. size(correlation, 2) /= 1) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_mach_angle_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine fanno_temperature_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_fanno_temperature_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine fanno_pressure_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_fanno_pressure_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine fanno_density_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_fanno_density_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine fanno_velocity_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_fanno_velocity_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine fanno_total_pressure_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_fanno_total_pressure_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine fanno_friction_parameter_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_fanno_friction_parameter_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine rayleigh_pressure_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_rayleigh_pressure_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine rayleigh_temperature_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_rayleigh_temperature_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine rayleigh_density_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_rayleigh_density_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine rayleigh_velocity_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_rayleigh_velocity_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine rayleigh_total_temperature_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_rayleigh_total_temperature_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine rayleigh_total_pressure_ratio_measured(gamma, mach, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach%value]
    u = [gamma%std_dev, mach%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_rayleigh_total_pressure_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine normal_shock_mach_from_pressure_ratio_measured(gamma, ratio, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_normal_shock_mach_from_pressure_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine normal_shock_mach_from_density_ratio_measured(gamma, ratio, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_normal_shock_mach_from_density_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine normal_shock_mach_from_temperature_ratio_measured(gamma, ratio, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_normal_shock_mach_from_temperature_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine normal_shock_mach_from_total_pressure_ratio_measured(gamma, ratio, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_normal_shock_mach_from_total_pressure_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine normal_shock_mach_from_downstream_mach_measured(gamma, mach2, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach2
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, mach2%value]
    u = [gamma%std_dev, mach2%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_normal_shock_mach_from_downstream_mach_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine fanno_mach_from_temperature_ratio_measured(gamma, ratio, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_fanno_mach_from_temperature_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine fanno_mach_from_pressure_ratio_measured(gamma, ratio, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_fanno_mach_from_pressure_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine rayleigh_mach_from_pressure_ratio_measured(gamma, ratio, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_rayleigh_mach_from_pressure_ratio_prop(v, u, cp, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine fanno_mach_from_friction_parameter_measured(gamma, value, regime, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, value
    integer(c_int32_t), intent(in) :: regime
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, value%value]
    u = [gamma%std_dev, value%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_fanno_mach_from_friction_parameter_prop(v, u, cp, &
      regime, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine fanno_mach_from_total_pressure_ratio_measured(gamma, ratio, regime, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    integer(c_int32_t), intent(in) :: regime
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_fanno_mach_from_total_pressure_ratio_prop(v, u, cp, &
      regime, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine rayleigh_mach_from_total_temperature_ratio_measured(gamma, ratio, regime, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    integer(c_int32_t), intent(in) :: regime
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_rayleigh_mach_from_total_temperature_ratio_prop(v, u, cp, &
      regime, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine rayleigh_mach_from_total_pressure_ratio_measured(gamma, ratio, regime, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, ratio
    integer(c_int32_t), intent(in) :: regime
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(2), u(2), cm(4)
    real(c_double) :: g(2)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(2))
    out%gradient = out%value
    v = [gamma%value, ratio%value]
    u = [gamma%std_dev, ratio%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 2 .or. size(correlation, 2) /= 2) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_rayleigh_mach_from_total_pressure_ratio_prop(v, u, cp, &
      regime, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  subroutine oblique_shock_wave_angle_measured(gamma, mach, theta, branch, &
      out, status, detail, correlation)
    type(measured), intent(in) :: gamma, mach, theta
    integer(c_int32_t), intent(in) :: branch
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), target :: v(3), u(3), cm(9)
    real(c_double) :: g(3)
    type(c_measured_out) :: res
    type(c_ptr) :: cp

    out%value = ieee_value(out%value, ieee_quiet_nan)
    out%std_dev = out%value
    allocate (out%gradient(3))
    out%gradient = out%value
    v = [gamma%value, mach%value, theta%value]
    u = [gamma%std_dev, mach%std_dev, theta%std_dev]
    cp = c_null_ptr
    if (present(correlation)) then
      if (size(correlation, 1) /= 3 .or. size(correlation, 2) /= 3) then
        status = rm_bad_correlation
        return
      end if
      cm = reshape(transpose(correlation), [size(cm)])
      cp = c_loc(cm)
    end if
    status = c_oblique_shock_wave_angle_prop(v, u, cp, &
      branch, &
      res, g, detail)
    if (status == rm_ok) then
      out%value = res%value
      out%std_dev = res%std_dev
      out%note = res%note
      out%note_kind = int(iand(res%note, 255_c_int32_t), c_int32_t)
      out%note_input = res%note / 256_c_int32_t
      out%gradient = g
    end if
  end subroutine

  ! END GENERATED MEASURED PROCEDURES
end module ricemath_fluid_compressible

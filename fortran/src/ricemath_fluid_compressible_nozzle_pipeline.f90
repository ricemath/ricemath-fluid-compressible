! Made by tools/gen_fortran_nozzle_pipeline.py from capi/include/ricemath_fluid_compressible_nozzle_pipeline.h. Do not edit.
! Nozzle flow, compressor work and gas pipeline formulas. A function with several results gives
! them in the array out; the order is the order that the C header names. nozzle_regime gives an
! integer code (0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded); out is -1 on an error.
! pipeline_input has the fields of the C struct, in this order; pipeline_input_f32 is the 32-bit form.
module ricemath_fluid_compressible_nozzle_pipeline
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_fluid_compressible, only: error_detail
  implicit none
  private

  public :: pipeline_input, pipeline_input_f32
  public :: nozzle_mass_flow_parameter
  public :: nozzle_choked_flow_parameter
  public :: nozzle_mass_flow
  public :: nozzle_choked_mass_flow
  public :: nozzle_throat_area_for_mass_flow
  public :: nozzle_critical_pressure_ratio
  public :: nozzle_thrust_coefficient
  public :: nozzle_thrust
  public :: nozzle_characteristic_velocity
  public :: nozzle_specific_impulse
  public :: nozzle_discharge_mass_flow
  public :: nozzle_pressure_ratios
  public :: nozzle_shock_location
  public :: isothermal_work_compression
  public :: isentropic_work_compression
  public :: isentropic_t_rise_compression
  public :: polytropic_exponent
  public :: polytropic_efficiency_from_exponent
  public :: isentropic_efficiency_from_polytropic
  public :: polytropic_efficiency_from_isentropic
  public :: compression_power
  public :: compression_power_mass
  public :: nozzle_regime
  public :: pipeline_flow
  public :: pipeline_flow_all
  public :: pipeline_inlet_pressure
  public :: pipeline_outlet_pressure
  public :: pipeline_length
  public :: pipeline_diameter

  type, bind(c) :: pipeline_input
    real(c_double) :: sg
    real(c_double) :: t_avg
    real(c_double) :: length
    real(c_double) :: diameter
    real(c_double) :: p1
    real(c_double) :: p2
    real(c_double) :: z_avg
    real(c_double) :: efficiency
    real(c_double) :: viscosity
    real(c_double) :: t_std
    real(c_double) :: p_std
  end type

  type, bind(c) :: pipeline_input_f32
    real(c_float) :: sg
    real(c_float) :: t_avg
    real(c_float) :: length
    real(c_float) :: diameter
    real(c_float) :: p1
    real(c_float) :: p2
    real(c_float) :: z_avg
    real(c_float) :: efficiency
    real(c_float) :: viscosity
    real(c_float) :: t_std
    real(c_float) :: p_std
  end type

  interface nozzle_mass_flow_parameter
    module procedure nozzle_mass_flow_parameter_r64, nozzle_mass_flow_parameter_r32
  end interface nozzle_mass_flow_parameter

  interface nozzle_choked_flow_parameter
    module procedure nozzle_choked_flow_parameter_r64, nozzle_choked_flow_parameter_r32
  end interface nozzle_choked_flow_parameter

  interface nozzle_mass_flow
    module procedure nozzle_mass_flow_r64, nozzle_mass_flow_r32
  end interface nozzle_mass_flow

  interface nozzle_choked_mass_flow
    module procedure nozzle_choked_mass_flow_r64, nozzle_choked_mass_flow_r32
  end interface nozzle_choked_mass_flow

  interface nozzle_throat_area_for_mass_flow
    module procedure nozzle_throat_area_for_mass_flow_r64, nozzle_throat_area_for_mass_flow_r32
  end interface nozzle_throat_area_for_mass_flow

  interface nozzle_critical_pressure_ratio
    module procedure nozzle_critical_pressure_ratio_r64, nozzle_critical_pressure_ratio_r32
  end interface nozzle_critical_pressure_ratio

  interface nozzle_thrust_coefficient
    module procedure nozzle_thrust_coefficient_r64, nozzle_thrust_coefficient_r32
  end interface nozzle_thrust_coefficient

  interface nozzle_thrust
    module procedure nozzle_thrust_r64, nozzle_thrust_r32
  end interface nozzle_thrust

  interface nozzle_characteristic_velocity
    module procedure nozzle_characteristic_velocity_r64, nozzle_characteristic_velocity_r32
  end interface nozzle_characteristic_velocity

  interface nozzle_specific_impulse
    module procedure nozzle_specific_impulse_r64, nozzle_specific_impulse_r32
  end interface nozzle_specific_impulse

  interface nozzle_discharge_mass_flow
    module procedure nozzle_discharge_mass_flow_r64, nozzle_discharge_mass_flow_r32
  end interface nozzle_discharge_mass_flow

  interface nozzle_pressure_ratios
    module procedure nozzle_pressure_ratios_r64, nozzle_pressure_ratios_r32
  end interface nozzle_pressure_ratios

  interface nozzle_shock_location
    module procedure nozzle_shock_location_r64, nozzle_shock_location_r32
  end interface nozzle_shock_location

  interface isothermal_work_compression
    module procedure isothermal_work_compression_r64, isothermal_work_compression_r32
  end interface isothermal_work_compression

  interface isentropic_work_compression
    module procedure isentropic_work_compression_r64, isentropic_work_compression_r32
  end interface isentropic_work_compression

  interface isentropic_t_rise_compression
    module procedure isentropic_t_rise_compression_r64, isentropic_t_rise_compression_r32
  end interface isentropic_t_rise_compression

  interface polytropic_exponent
    module procedure polytropic_exponent_r64, polytropic_exponent_r32
  end interface polytropic_exponent

  interface polytropic_efficiency_from_exponent
    module procedure polytropic_efficiency_from_exponent_r64, polytropic_efficiency_from_exponent_r32
  end interface polytropic_efficiency_from_exponent

  interface isentropic_efficiency_from_polytropic
    module procedure isentropic_efficiency_from_polytropic_r64, isentropic_efficiency_from_polytropic_r32
  end interface isentropic_efficiency_from_polytropic

  interface polytropic_efficiency_from_isentropic
    module procedure polytropic_efficiency_from_isentropic_r64, polytropic_efficiency_from_isentropic_r32
  end interface polytropic_efficiency_from_isentropic

  interface compression_power
    module procedure compression_power_r64, compression_power_r32
  end interface compression_power

  interface compression_power_mass
    module procedure compression_power_mass_r64, compression_power_mass_r32
  end interface compression_power_mass

  interface nozzle_regime
    module procedure nozzle_regime_r64, nozzle_regime_r32
  end interface nozzle_regime

  interface pipeline_flow
    module procedure pipeline_flow_r64, pipeline_flow_r32
  end interface pipeline_flow

  interface pipeline_flow_all
    module procedure pipeline_flow_all_r64, pipeline_flow_all_r32
  end interface pipeline_flow_all

  interface pipeline_inlet_pressure
    module procedure pipeline_inlet_pressure_r64, pipeline_inlet_pressure_r32
  end interface pipeline_inlet_pressure

  interface pipeline_outlet_pressure
    module procedure pipeline_outlet_pressure_r64, pipeline_outlet_pressure_r32
  end interface pipeline_outlet_pressure

  interface pipeline_length
    module procedure pipeline_length_r64, pipeline_length_r32
  end interface pipeline_length

  interface pipeline_diameter
    module procedure pipeline_diameter_r64, pipeline_diameter_r32
  end interface pipeline_diameter

  interface
    function c_nozzle_mass_flow_parameter_r64(mach, &
      k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_mass_flow_parameter") result(code)
      import
      real(c_double), value :: mach
      real(c_double), value :: k
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_mass_flow_parameter_r32(mach, &
      k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_mass_flow_parameter_f32") result(code)
      import
      real(c_float), value :: mach
      real(c_float), value :: k
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_choked_flow_parameter_r64(k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_choked_flow_parameter") result(code)
      import
      real(c_double), value :: k
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_choked_flow_parameter_r32(k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_choked_flow_parameter_f32") result(code)
      import
      real(c_float), value :: k
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_mass_flow_r64(area, &
      mach, &
      p0, &
      t0, &
      k, &
      r, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_mass_flow") result(code)
      import
      real(c_double), value :: area
      real(c_double), value :: mach
      real(c_double), value :: p0
      real(c_double), value :: t0
      real(c_double), value :: k
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_mass_flow_r32(area, &
      mach, &
      p0, &
      t0, &
      k, &
      r, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_mass_flow_f32") result(code)
      import
      real(c_float), value :: area
      real(c_float), value :: mach
      real(c_float), value :: p0
      real(c_float), value :: t0
      real(c_float), value :: k
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_choked_mass_flow_r64(throat_area, &
      p0, &
      t0, &
      k, &
      r, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_choked_mass_flow") result(code)
      import
      real(c_double), value :: throat_area
      real(c_double), value :: p0
      real(c_double), value :: t0
      real(c_double), value :: k
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_choked_mass_flow_r32(throat_area, &
      p0, &
      t0, &
      k, &
      r, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_choked_mass_flow_f32") result(code)
      import
      real(c_float), value :: throat_area
      real(c_float), value :: p0
      real(c_float), value :: t0
      real(c_float), value :: k
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_throat_area_for_mass_flow_r64(mdot, &
      p0, &
      t0, &
      k, &
      r, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_throat_area_for_mass_flow") result(code)
      import
      real(c_double), value :: mdot
      real(c_double), value :: p0
      real(c_double), value :: t0
      real(c_double), value :: k
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_throat_area_for_mass_flow_r32(mdot, &
      p0, &
      t0, &
      k, &
      r, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_throat_area_for_mass_flow_f32") result(code)
      import
      real(c_float), value :: mdot
      real(c_float), value :: p0
      real(c_float), value :: t0
      real(c_float), value :: k
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_critical_pressure_ratio_r64(k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_critical_pressure_ratio") result(code)
      import
      real(c_double), value :: k
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_critical_pressure_ratio_r32(k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_critical_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: k
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_thrust_coefficient_r64(area_ratio, &
      ambient_pressure_ratio, &
      k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_thrust_coefficient") result(code)
      import
      real(c_double), value :: area_ratio
      real(c_double), value :: ambient_pressure_ratio
      real(c_double), value :: k
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_thrust_coefficient_r32(area_ratio, &
      ambient_pressure_ratio, &
      k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_thrust_coefficient_f32") result(code)
      import
      real(c_float), value :: area_ratio
      real(c_float), value :: ambient_pressure_ratio
      real(c_float), value :: k
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_thrust_r64(throat_area, &
      p0, &
      coefficient, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_thrust") result(code)
      import
      real(c_double), value :: throat_area
      real(c_double), value :: p0
      real(c_double), value :: coefficient
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_thrust_r32(throat_area, &
      p0, &
      coefficient, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_thrust_f32") result(code)
      import
      real(c_float), value :: throat_area
      real(c_float), value :: p0
      real(c_float), value :: coefficient
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_characteristic_velocity_r64(t0, &
      k, &
      r, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_characteristic_velocity") result(code)
      import
      real(c_double), value :: t0
      real(c_double), value :: k
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_characteristic_velocity_r32(t0, &
      k, &
      r, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_characteristic_velocity_f32") result(code)
      import
      real(c_float), value :: t0
      real(c_float), value :: k
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_specific_impulse_r64(thrust_coefficient, &
      characteristic_velocity, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_specific_impulse") result(code)
      import
      real(c_double), value :: thrust_coefficient
      real(c_double), value :: characteristic_velocity
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_specific_impulse_r32(thrust_coefficient, &
      characteristic_velocity, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_specific_impulse_f32") result(code)
      import
      real(c_float), value :: thrust_coefficient
      real(c_float), value :: characteristic_velocity
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_discharge_mass_flow_r64(area, &
      p0, &
      t0, &
      back_pressure, &
      k, &
      r, &
      discharge_coefficient, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_discharge_mass_flow") result(code)
      import
      real(c_double), value :: area
      real(c_double), value :: p0
      real(c_double), value :: t0
      real(c_double), value :: back_pressure
      real(c_double), value :: k
      real(c_double), value :: r
      real(c_double), value :: discharge_coefficient
      real(c_double), intent(inout) :: out(2)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_discharge_mass_flow_r32(area, &
      p0, &
      t0, &
      back_pressure, &
      k, &
      r, &
      discharge_coefficient, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_discharge_mass_flow_f32") result(code)
      import
      real(c_float), value :: area
      real(c_float), value :: p0
      real(c_float), value :: t0
      real(c_float), value :: back_pressure
      real(c_float), value :: k
      real(c_float), value :: r
      real(c_float), value :: discharge_coefficient
      real(c_float), intent(inout) :: out(2)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_pressure_ratios_r64(area_ratio, &
      k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_pressure_ratios") result(code)
      import
      real(c_double), value :: area_ratio
      real(c_double), value :: k
      real(c_double), intent(inout) :: out(3)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_pressure_ratios_r32(area_ratio, &
      k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_pressure_ratios_f32") result(code)
      import
      real(c_float), value :: area_ratio
      real(c_float), value :: k
      real(c_float), intent(inout) :: out(3)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_shock_location_r64(area_ratio, &
      back_pressure_ratio, &
      k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_shock_location") result(code)
      import
      real(c_double), value :: area_ratio
      real(c_double), value :: back_pressure_ratio
      real(c_double), value :: k
      real(c_double), intent(inout) :: out(4)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_shock_location_r32(area_ratio, &
      back_pressure_ratio, &
      k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_shock_location_f32") result(code)
      import
      real(c_float), value :: area_ratio
      real(c_float), value :: back_pressure_ratio
      real(c_float), value :: k
      real(c_float), intent(inout) :: out(4)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isothermal_work_compression_r64(p1, &
      p2, &
      t, &
      z, &
      out, &
      detail) &
        bind(c, name="rm_comp_isothermal_work_compression") result(code)
      import
      real(c_double), value :: p1
      real(c_double), value :: p2
      real(c_double), value :: t
      real(c_double), value :: z
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isothermal_work_compression_r32(p1, &
      p2, &
      t, &
      z, &
      out, &
      detail) &
        bind(c, name="rm_comp_isothermal_work_compression_f32") result(code)
      import
      real(c_float), value :: p1
      real(c_float), value :: p2
      real(c_float), value :: t
      real(c_float), value :: z
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_work_compression_r64(t1, &
      k, &
      p1, &
      p2, &
      z, &
      eta, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_work_compression") result(code)
      import
      real(c_double), value :: t1
      real(c_double), value :: k
      real(c_double), value :: p1
      real(c_double), value :: p2
      real(c_double), value :: z
      real(c_double), value :: eta
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_work_compression_r32(t1, &
      k, &
      p1, &
      p2, &
      z, &
      eta, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_work_compression_f32") result(code)
      import
      real(c_float), value :: t1
      real(c_float), value :: k
      real(c_float), value :: p1
      real(c_float), value :: p2
      real(c_float), value :: z
      real(c_float), value :: eta
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_t_rise_compression_r64(t1, &
      p1, &
      p2, &
      k, &
      eta, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_t_rise_compression") result(code)
      import
      real(c_double), value :: t1
      real(c_double), value :: p1
      real(c_double), value :: p2
      real(c_double), value :: k
      real(c_double), value :: eta
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_t_rise_compression_r32(t1, &
      p1, &
      p2, &
      k, &
      eta, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_t_rise_compression_f32") result(code)
      import
      real(c_float), value :: t1
      real(c_float), value :: p1
      real(c_float), value :: p2
      real(c_float), value :: k
      real(c_float), value :: eta
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_polytropic_exponent_r64(k, &
      eta_p, &
      out, &
      detail) &
        bind(c, name="rm_comp_polytropic_exponent") result(code)
      import
      real(c_double), value :: k
      real(c_double), value :: eta_p
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_polytropic_exponent_r32(k, &
      eta_p, &
      out, &
      detail) &
        bind(c, name="rm_comp_polytropic_exponent_f32") result(code)
      import
      real(c_float), value :: k
      real(c_float), value :: eta_p
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_polytropic_efficiency_from_exponent_r64(k, &
      n, &
      out, &
      detail) &
        bind(c, name="rm_comp_polytropic_efficiency_from_exponent") result(code)
      import
      real(c_double), value :: k
      real(c_double), value :: n
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_polytropic_efficiency_from_exponent_r32(k, &
      n, &
      out, &
      detail) &
        bind(c, name="rm_comp_polytropic_efficiency_from_exponent_f32") result(code)
      import
      real(c_float), value :: k
      real(c_float), value :: n
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_efficiency_from_polytropic_r64(pressure_ratio, &
      k, &
      eta_p, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_efficiency_from_polytropic") result(code)
      import
      real(c_double), value :: pressure_ratio
      real(c_double), value :: k
      real(c_double), value :: eta_p
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isentropic_efficiency_from_polytropic_r32(pressure_ratio, &
      k, &
      eta_p, &
      out, &
      detail) &
        bind(c, name="rm_comp_isentropic_efficiency_from_polytropic_f32") result(code)
      import
      real(c_float), value :: pressure_ratio
      real(c_float), value :: k
      real(c_float), value :: eta_p
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_polytropic_efficiency_from_isentropic_r64(pressure_ratio, &
      k, &
      eta_s, &
      out, &
      detail) &
        bind(c, name="rm_comp_polytropic_efficiency_from_isentropic") result(code)
      import
      real(c_double), value :: pressure_ratio
      real(c_double), value :: k
      real(c_double), value :: eta_s
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_polytropic_efficiency_from_isentropic_r32(pressure_ratio, &
      k, &
      eta_s, &
      out, &
      detail) &
        bind(c, name="rm_comp_polytropic_efficiency_from_isentropic_f32") result(code)
      import
      real(c_float), value :: pressure_ratio
      real(c_float), value :: k
      real(c_float), value :: eta_s
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_compression_power_r64(work_per_mol, &
      molar_flow, &
      out, &
      detail) &
        bind(c, name="rm_comp_compression_power") result(code)
      import
      real(c_double), value :: work_per_mol
      real(c_double), value :: molar_flow
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_compression_power_r32(work_per_mol, &
      molar_flow, &
      out, &
      detail) &
        bind(c, name="rm_comp_compression_power_f32") result(code)
      import
      real(c_float), value :: work_per_mol
      real(c_float), value :: molar_flow
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_compression_power_mass_r64(work_per_mol, &
      molar_mass, &
      mass_flow, &
      out, &
      detail) &
        bind(c, name="rm_comp_compression_power_mass") result(code)
      import
      real(c_double), value :: work_per_mol
      real(c_double), value :: molar_mass
      real(c_double), value :: mass_flow
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_compression_power_mass_r32(work_per_mol, &
      molar_mass, &
      mass_flow, &
      out, &
      detail) &
        bind(c, name="rm_comp_compression_power_mass_f32") result(code)
      import
      real(c_float), value :: work_per_mol
      real(c_float), value :: molar_mass
      real(c_float), value :: mass_flow
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_regime_r64(area_ratio, &
      back_pressure_ratio, &
      k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_regime") result(code)
      import
      real(c_double), value :: area_ratio
      real(c_double), value :: back_pressure_ratio
      real(c_double), value :: k
      integer(c_int32_t), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_nozzle_regime_r32(area_ratio, &
      back_pressure_ratio, &
      k, &
      out, &
      detail) &
        bind(c, name="rm_comp_nozzle_regime_f32") result(code)
      import
      real(c_float), value :: area_ratio
      real(c_float), value :: back_pressure_ratio
      real(c_float), value :: k
      integer(c_int32_t), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_pipeline_flow_r64(formula, &
      input, &
      out, &
      detail) &
        bind(c, name="rm_comp_pipeline_flow") result(code)
      import
      integer(c_int32_t), value :: formula
      type(pipeline_input), intent(in) :: input
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_pipeline_flow_r32(formula, &
      input, &
      out, &
      detail) &
        bind(c, name="rm_comp_pipeline_flow_f32") result(code)
      import
      integer(c_int32_t), value :: formula
      type(pipeline_input_f32), intent(in) :: input
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_pipeline_flow_all_r64(input, &
      out, &
      detail) &
        bind(c, name="rm_comp_pipeline_flow_all") result(code)
      import
      type(pipeline_input), intent(in) :: input
      real(c_double), intent(inout) :: out(8)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_pipeline_flow_all_r32(input, &
      out, &
      detail) &
        bind(c, name="rm_comp_pipeline_flow_all_f32") result(code)
      import
      type(pipeline_input_f32), intent(in) :: input
      real(c_float), intent(inout) :: out(8)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_pipeline_inlet_pressure_r64(formula, &
      input, &
      q, &
      out, &
      detail) &
        bind(c, name="rm_comp_pipeline_inlet_pressure") result(code)
      import
      integer(c_int32_t), value :: formula
      type(pipeline_input), intent(in) :: input
      real(c_double), value :: q
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_pipeline_inlet_pressure_r32(formula, &
      input, &
      q, &
      out, &
      detail) &
        bind(c, name="rm_comp_pipeline_inlet_pressure_f32") result(code)
      import
      integer(c_int32_t), value :: formula
      type(pipeline_input_f32), intent(in) :: input
      real(c_float), value :: q
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_pipeline_outlet_pressure_r64(formula, &
      input, &
      q, &
      out, &
      detail) &
        bind(c, name="rm_comp_pipeline_outlet_pressure") result(code)
      import
      integer(c_int32_t), value :: formula
      type(pipeline_input), intent(in) :: input
      real(c_double), value :: q
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_pipeline_outlet_pressure_r32(formula, &
      input, &
      q, &
      out, &
      detail) &
        bind(c, name="rm_comp_pipeline_outlet_pressure_f32") result(code)
      import
      integer(c_int32_t), value :: formula
      type(pipeline_input_f32), intent(in) :: input
      real(c_float), value :: q
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_pipeline_length_r64(formula, &
      input, &
      q, &
      out, &
      detail) &
        bind(c, name="rm_comp_pipeline_length") result(code)
      import
      integer(c_int32_t), value :: formula
      type(pipeline_input), intent(in) :: input
      real(c_double), value :: q
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_pipeline_length_r32(formula, &
      input, &
      q, &
      out, &
      detail) &
        bind(c, name="rm_comp_pipeline_length_f32") result(code)
      import
      integer(c_int32_t), value :: formula
      type(pipeline_input_f32), intent(in) :: input
      real(c_float), value :: q
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_pipeline_diameter_r64(formula, &
      input, &
      q, &
      out, &
      detail) &
        bind(c, name="rm_comp_pipeline_diameter") result(code)
      import
      integer(c_int32_t), value :: formula
      type(pipeline_input), intent(in) :: input
      real(c_double), value :: q
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_pipeline_diameter_r32(formula, &
      input, &
      q, &
      out, &
      detail) &
        bind(c, name="rm_comp_pipeline_diameter_f32") result(code)
      import
      integer(c_int32_t), value :: formula
      type(pipeline_input_f32), intent(in) :: input
      real(c_float), value :: q
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
  end interface

contains

  subroutine nozzle_mass_flow_parameter_r64(mach, k, out, status, detail)
    real(c_double), intent(in) :: mach
    real(c_double), intent(in) :: k
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_mass_flow_parameter_r64(mach, k, out, detail)
  end subroutine

  subroutine nozzle_mass_flow_parameter_r32(mach, k, out, status, detail)
    real(c_float), intent(in) :: mach
    real(c_float), intent(in) :: k
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_mass_flow_parameter_r32(mach, k, out, detail)
  end subroutine

  subroutine nozzle_choked_flow_parameter_r64(k, out, status, detail)
    real(c_double), intent(in) :: k
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_choked_flow_parameter_r64(k, out, detail)
  end subroutine

  subroutine nozzle_choked_flow_parameter_r32(k, out, status, detail)
    real(c_float), intent(in) :: k
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_choked_flow_parameter_r32(k, out, detail)
  end subroutine

  subroutine nozzle_mass_flow_r64(area, mach, p0, t0, k, r, out, status, detail)
    real(c_double), intent(in) :: area
    real(c_double), intent(in) :: mach
    real(c_double), intent(in) :: p0
    real(c_double), intent(in) :: t0
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: r
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_mass_flow_r64(area, mach, p0, t0, k, r, out, detail)
  end subroutine

  subroutine nozzle_mass_flow_r32(area, mach, p0, t0, k, r, out, status, detail)
    real(c_float), intent(in) :: area
    real(c_float), intent(in) :: mach
    real(c_float), intent(in) :: p0
    real(c_float), intent(in) :: t0
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: r
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_mass_flow_r32(area, mach, p0, t0, k, r, out, detail)
  end subroutine

  subroutine nozzle_choked_mass_flow_r64(throat_area, p0, t0, k, r, out, status, detail)
    real(c_double), intent(in) :: throat_area
    real(c_double), intent(in) :: p0
    real(c_double), intent(in) :: t0
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: r
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_choked_mass_flow_r64(throat_area, p0, t0, k, r, out, detail)
  end subroutine

  subroutine nozzle_choked_mass_flow_r32(throat_area, p0, t0, k, r, out, status, detail)
    real(c_float), intent(in) :: throat_area
    real(c_float), intent(in) :: p0
    real(c_float), intent(in) :: t0
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: r
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_choked_mass_flow_r32(throat_area, p0, t0, k, r, out, detail)
  end subroutine

  subroutine nozzle_throat_area_for_mass_flow_r64(mdot, p0, t0, k, r, out, status, detail)
    real(c_double), intent(in) :: mdot
    real(c_double), intent(in) :: p0
    real(c_double), intent(in) :: t0
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: r
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_throat_area_for_mass_flow_r64(mdot, p0, t0, k, r, out, detail)
  end subroutine

  subroutine nozzle_throat_area_for_mass_flow_r32(mdot, p0, t0, k, r, out, status, detail)
    real(c_float), intent(in) :: mdot
    real(c_float), intent(in) :: p0
    real(c_float), intent(in) :: t0
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: r
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_throat_area_for_mass_flow_r32(mdot, p0, t0, k, r, out, detail)
  end subroutine

  subroutine nozzle_critical_pressure_ratio_r64(k, out, status, detail)
    real(c_double), intent(in) :: k
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_critical_pressure_ratio_r64(k, out, detail)
  end subroutine

  subroutine nozzle_critical_pressure_ratio_r32(k, out, status, detail)
    real(c_float), intent(in) :: k
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_critical_pressure_ratio_r32(k, out, detail)
  end subroutine

  subroutine nozzle_thrust_coefficient_r64(area_ratio, ambient_pressure_ratio, k, out, status, detail)
    real(c_double), intent(in) :: area_ratio
    real(c_double), intent(in) :: ambient_pressure_ratio
    real(c_double), intent(in) :: k
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_thrust_coefficient_r64(area_ratio, ambient_pressure_ratio, k, out, detail)
  end subroutine

  subroutine nozzle_thrust_coefficient_r32(area_ratio, ambient_pressure_ratio, k, out, status, detail)
    real(c_float), intent(in) :: area_ratio
    real(c_float), intent(in) :: ambient_pressure_ratio
    real(c_float), intent(in) :: k
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_thrust_coefficient_r32(area_ratio, ambient_pressure_ratio, k, out, detail)
  end subroutine

  subroutine nozzle_thrust_r64(throat_area, p0, coefficient, out, status, detail)
    real(c_double), intent(in) :: throat_area
    real(c_double), intent(in) :: p0
    real(c_double), intent(in) :: coefficient
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_thrust_r64(throat_area, p0, coefficient, out, detail)
  end subroutine

  subroutine nozzle_thrust_r32(throat_area, p0, coefficient, out, status, detail)
    real(c_float), intent(in) :: throat_area
    real(c_float), intent(in) :: p0
    real(c_float), intent(in) :: coefficient
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_thrust_r32(throat_area, p0, coefficient, out, detail)
  end subroutine

  subroutine nozzle_characteristic_velocity_r64(t0, k, r, out, status, detail)
    real(c_double), intent(in) :: t0
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: r
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_characteristic_velocity_r64(t0, k, r, out, detail)
  end subroutine

  subroutine nozzle_characteristic_velocity_r32(t0, k, r, out, status, detail)
    real(c_float), intent(in) :: t0
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: r
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_characteristic_velocity_r32(t0, k, r, out, detail)
  end subroutine

  subroutine nozzle_specific_impulse_r64(thrust_coefficient, characteristic_velocity, out, status, detail)
    real(c_double), intent(in) :: thrust_coefficient
    real(c_double), intent(in) :: characteristic_velocity
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_specific_impulse_r64(thrust_coefficient, characteristic_velocity, out, detail)
  end subroutine

  subroutine nozzle_specific_impulse_r32(thrust_coefficient, characteristic_velocity, out, status, detail)
    real(c_float), intent(in) :: thrust_coefficient
    real(c_float), intent(in) :: characteristic_velocity
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_specific_impulse_r32(thrust_coefficient, characteristic_velocity, out, detail)
  end subroutine

  subroutine nozzle_discharge_mass_flow_r64(area, p0, t0, back_pressure, k, r, discharge_coefficient, out, &
      status, detail)
    real(c_double), intent(in) :: area
    real(c_double), intent(in) :: p0
    real(c_double), intent(in) :: t0
    real(c_double), intent(in) :: back_pressure
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: r
    real(c_double), intent(in) :: discharge_coefficient
    real(c_double), intent(out) :: out(2)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_discharge_mass_flow_r64(area, p0, t0, back_pressure, k, r, discharge_coefficient, out, &
        detail)
  end subroutine

  subroutine nozzle_discharge_mass_flow_r32(area, p0, t0, back_pressure, k, r, discharge_coefficient, out, &
      status, detail)
    real(c_float), intent(in) :: area
    real(c_float), intent(in) :: p0
    real(c_float), intent(in) :: t0
    real(c_float), intent(in) :: back_pressure
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: r
    real(c_float), intent(in) :: discharge_coefficient
    real(c_float), intent(out) :: out(2)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_discharge_mass_flow_r32(area, p0, t0, back_pressure, k, r, discharge_coefficient, out, &
        detail)
  end subroutine

  subroutine nozzle_pressure_ratios_r64(area_ratio, k, out, status, detail)
    real(c_double), intent(in) :: area_ratio
    real(c_double), intent(in) :: k
    real(c_double), intent(out) :: out(3)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_pressure_ratios_r64(area_ratio, k, out, detail)
  end subroutine

  subroutine nozzle_pressure_ratios_r32(area_ratio, k, out, status, detail)
    real(c_float), intent(in) :: area_ratio
    real(c_float), intent(in) :: k
    real(c_float), intent(out) :: out(3)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_pressure_ratios_r32(area_ratio, k, out, detail)
  end subroutine

  subroutine nozzle_shock_location_r64(area_ratio, back_pressure_ratio, k, out, status, detail)
    real(c_double), intent(in) :: area_ratio
    real(c_double), intent(in) :: back_pressure_ratio
    real(c_double), intent(in) :: k
    real(c_double), intent(out) :: out(4)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_shock_location_r64(area_ratio, back_pressure_ratio, k, out, detail)
  end subroutine

  subroutine nozzle_shock_location_r32(area_ratio, back_pressure_ratio, k, out, status, detail)
    real(c_float), intent(in) :: area_ratio
    real(c_float), intent(in) :: back_pressure_ratio
    real(c_float), intent(in) :: k
    real(c_float), intent(out) :: out(4)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_nozzle_shock_location_r32(area_ratio, back_pressure_ratio, k, out, detail)
  end subroutine

  subroutine isothermal_work_compression_r64(p1, p2, t, z, out, status, detail)
    real(c_double), intent(in) :: p1
    real(c_double), intent(in) :: p2
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: z
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isothermal_work_compression_r64(p1, p2, t, z, out, detail)
  end subroutine

  subroutine isothermal_work_compression_r32(p1, p2, t, z, out, status, detail)
    real(c_float), intent(in) :: p1
    real(c_float), intent(in) :: p2
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: z
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isothermal_work_compression_r32(p1, p2, t, z, out, detail)
  end subroutine

  subroutine isentropic_work_compression_r64(t1, k, p1, p2, z, eta, out, status, detail)
    real(c_double), intent(in) :: t1
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: p1
    real(c_double), intent(in) :: p2
    real(c_double), intent(in) :: z
    real(c_double), intent(in) :: eta
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_work_compression_r64(t1, k, p1, p2, z, eta, out, detail)
  end subroutine

  subroutine isentropic_work_compression_r32(t1, k, p1, p2, z, eta, out, status, detail)
    real(c_float), intent(in) :: t1
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: p1
    real(c_float), intent(in) :: p2
    real(c_float), intent(in) :: z
    real(c_float), intent(in) :: eta
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_work_compression_r32(t1, k, p1, p2, z, eta, out, detail)
  end subroutine

  subroutine isentropic_t_rise_compression_r64(t1, p1, p2, k, eta, out, status, detail)
    real(c_double), intent(in) :: t1
    real(c_double), intent(in) :: p1
    real(c_double), intent(in) :: p2
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: eta
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_t_rise_compression_r64(t1, p1, p2, k, eta, out, detail)
  end subroutine

  subroutine isentropic_t_rise_compression_r32(t1, p1, p2, k, eta, out, status, detail)
    real(c_float), intent(in) :: t1
    real(c_float), intent(in) :: p1
    real(c_float), intent(in) :: p2
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: eta
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_t_rise_compression_r32(t1, p1, p2, k, eta, out, detail)
  end subroutine

  subroutine polytropic_exponent_r64(k, eta_p, out, status, detail)
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: eta_p
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_polytropic_exponent_r64(k, eta_p, out, detail)
  end subroutine

  subroutine polytropic_exponent_r32(k, eta_p, out, status, detail)
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: eta_p
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_polytropic_exponent_r32(k, eta_p, out, detail)
  end subroutine

  subroutine polytropic_efficiency_from_exponent_r64(k, n, out, status, detail)
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: n
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_polytropic_efficiency_from_exponent_r64(k, n, out, detail)
  end subroutine

  subroutine polytropic_efficiency_from_exponent_r32(k, n, out, status, detail)
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: n
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_polytropic_efficiency_from_exponent_r32(k, n, out, detail)
  end subroutine

  subroutine isentropic_efficiency_from_polytropic_r64(pressure_ratio, k, eta_p, out, status, detail)
    real(c_double), intent(in) :: pressure_ratio
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: eta_p
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_efficiency_from_polytropic_r64(pressure_ratio, k, eta_p, out, detail)
  end subroutine

  subroutine isentropic_efficiency_from_polytropic_r32(pressure_ratio, k, eta_p, out, status, detail)
    real(c_float), intent(in) :: pressure_ratio
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: eta_p
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isentropic_efficiency_from_polytropic_r32(pressure_ratio, k, eta_p, out, detail)
  end subroutine

  subroutine polytropic_efficiency_from_isentropic_r64(pressure_ratio, k, eta_s, out, status, detail)
    real(c_double), intent(in) :: pressure_ratio
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: eta_s
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_polytropic_efficiency_from_isentropic_r64(pressure_ratio, k, eta_s, out, detail)
  end subroutine

  subroutine polytropic_efficiency_from_isentropic_r32(pressure_ratio, k, eta_s, out, status, detail)
    real(c_float), intent(in) :: pressure_ratio
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: eta_s
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_polytropic_efficiency_from_isentropic_r32(pressure_ratio, k, eta_s, out, detail)
  end subroutine

  subroutine compression_power_r64(work_per_mol, molar_flow, out, status, detail)
    real(c_double), intent(in) :: work_per_mol
    real(c_double), intent(in) :: molar_flow
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_compression_power_r64(work_per_mol, molar_flow, out, detail)
  end subroutine

  subroutine compression_power_r32(work_per_mol, molar_flow, out, status, detail)
    real(c_float), intent(in) :: work_per_mol
    real(c_float), intent(in) :: molar_flow
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_compression_power_r32(work_per_mol, molar_flow, out, detail)
  end subroutine

  subroutine compression_power_mass_r64(work_per_mol, molar_mass, mass_flow, out, status, detail)
    real(c_double), intent(in) :: work_per_mol
    real(c_double), intent(in) :: molar_mass
    real(c_double), intent(in) :: mass_flow
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_compression_power_mass_r64(work_per_mol, molar_mass, mass_flow, out, detail)
  end subroutine

  subroutine compression_power_mass_r32(work_per_mol, molar_mass, mass_flow, out, status, detail)
    real(c_float), intent(in) :: work_per_mol
    real(c_float), intent(in) :: molar_mass
    real(c_float), intent(in) :: mass_flow
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_compression_power_mass_r32(work_per_mol, molar_mass, mass_flow, out, detail)
  end subroutine

  subroutine nozzle_regime_r64(area_ratio, back_pressure_ratio, k, out, status, detail)
    real(c_double), intent(in) :: area_ratio
    real(c_double), intent(in) :: back_pressure_ratio
    real(c_double), intent(in) :: k
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = -1_c_int32_t
    status = c_nozzle_regime_r64(area_ratio, back_pressure_ratio, k, out, detail)
  end subroutine

  subroutine nozzle_regime_r32(area_ratio, back_pressure_ratio, k, out, status, detail)
    real(c_float), intent(in) :: area_ratio
    real(c_float), intent(in) :: back_pressure_ratio
    real(c_float), intent(in) :: k
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = -1_c_int32_t
    status = c_nozzle_regime_r32(area_ratio, back_pressure_ratio, k, out, detail)
  end subroutine

  subroutine pipeline_flow_r64(formula, input, out, status, detail)
    integer(c_int32_t), intent(in) :: formula
    type(pipeline_input), intent(in) :: input
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_pipeline_flow_r64(formula, input, out, detail)
  end subroutine

  subroutine pipeline_flow_r32(formula, input, out, status, detail)
    integer(c_int32_t), intent(in) :: formula
    type(pipeline_input_f32), intent(in) :: input
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_pipeline_flow_r32(formula, input, out, detail)
  end subroutine

  subroutine pipeline_flow_all_r64(input, out, status, detail)
    type(pipeline_input), intent(in) :: input
    real(c_double), intent(out) :: out(8)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_pipeline_flow_all_r64(input, out, detail)
  end subroutine

  subroutine pipeline_flow_all_r32(input, out, status, detail)
    type(pipeline_input_f32), intent(in) :: input
    real(c_float), intent(out) :: out(8)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_pipeline_flow_all_r32(input, out, detail)
  end subroutine

  subroutine pipeline_inlet_pressure_r64(formula, input, q, out, status, detail)
    integer(c_int32_t), intent(in) :: formula
    type(pipeline_input), intent(in) :: input
    real(c_double), intent(in) :: q
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_pipeline_inlet_pressure_r64(formula, input, q, out, detail)
  end subroutine

  subroutine pipeline_inlet_pressure_r32(formula, input, q, out, status, detail)
    integer(c_int32_t), intent(in) :: formula
    type(pipeline_input_f32), intent(in) :: input
    real(c_float), intent(in) :: q
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_pipeline_inlet_pressure_r32(formula, input, q, out, detail)
  end subroutine

  subroutine pipeline_outlet_pressure_r64(formula, input, q, out, status, detail)
    integer(c_int32_t), intent(in) :: formula
    type(pipeline_input), intent(in) :: input
    real(c_double), intent(in) :: q
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_pipeline_outlet_pressure_r64(formula, input, q, out, detail)
  end subroutine

  subroutine pipeline_outlet_pressure_r32(formula, input, q, out, status, detail)
    integer(c_int32_t), intent(in) :: formula
    type(pipeline_input_f32), intent(in) :: input
    real(c_float), intent(in) :: q
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_pipeline_outlet_pressure_r32(formula, input, q, out, detail)
  end subroutine

  subroutine pipeline_length_r64(formula, input, q, out, status, detail)
    integer(c_int32_t), intent(in) :: formula
    type(pipeline_input), intent(in) :: input
    real(c_double), intent(in) :: q
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_pipeline_length_r64(formula, input, q, out, detail)
  end subroutine

  subroutine pipeline_length_r32(formula, input, q, out, status, detail)
    integer(c_int32_t), intent(in) :: formula
    type(pipeline_input_f32), intent(in) :: input
    real(c_float), intent(in) :: q
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_pipeline_length_r32(formula, input, q, out, detail)
  end subroutine

  subroutine pipeline_diameter_r64(formula, input, q, out, status, detail)
    integer(c_int32_t), intent(in) :: formula
    type(pipeline_input), intent(in) :: input
    real(c_double), intent(in) :: q
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_pipeline_diameter_r64(formula, input, q, out, detail)
  end subroutine

  subroutine pipeline_diameter_r32(formula, input, q, out, status, detail)
    integer(c_int32_t), intent(in) :: formula
    type(pipeline_input_f32), intent(in) :: input
    real(c_float), intent(in) :: q
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_pipeline_diameter_r32(formula, input, q, out, detail)
  end subroutine

end module ricemath_fluid_compressible_nozzle_pipeline

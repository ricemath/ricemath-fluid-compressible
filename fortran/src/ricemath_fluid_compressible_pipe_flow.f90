! Made by tools/gen_fortran_pipe_flow.py from capi/include/ricemath_fluid_compressible_pipe_flow.h. Do not edit.
! The pipe flow group: isothermal and adiabatic flow in a pipe with friction, and
! the volume flow at a reference state. A function with several results gives them in the array out; the order is
! the order that the C header names.
module ricemath_fluid_compressible_pipe_flow
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_fluid_compressible, only: error_detail
  implicit none
  private

  public :: isothermal_choke_pressure_ratio
  public :: isothermal_mass_flux
  public :: isothermal_outlet_pressure
  public :: isothermal_inlet_pressure
  public :: adiabatic_mass_flux
  public :: volumetric_flow_at_reference

  interface isothermal_choke_pressure_ratio
    module procedure isothermal_choke_pressure_ratio_r64, isothermal_choke_pressure_ratio_r32
  end interface isothermal_choke_pressure_ratio

  interface isothermal_mass_flux
    module procedure isothermal_mass_flux_r64, isothermal_mass_flux_r32
  end interface isothermal_mass_flux

  interface isothermal_outlet_pressure
    module procedure isothermal_outlet_pressure_r64, isothermal_outlet_pressure_r32
  end interface isothermal_outlet_pressure

  interface isothermal_inlet_pressure
    module procedure isothermal_inlet_pressure_r64, isothermal_inlet_pressure_r32
  end interface isothermal_inlet_pressure

  interface adiabatic_mass_flux
    module procedure adiabatic_mass_flux_r64, adiabatic_mass_flux_r32
  end interface adiabatic_mass_flux

  interface volumetric_flow_at_reference
    module procedure volumetric_flow_at_reference_r64, volumetric_flow_at_reference_r32
  end interface volumetric_flow_at_reference

  interface
    function c_isothermal_choke_pressure_ratio_r64(loss, &
      out, &
      detail) &
        bind(c, name="rm_comp_isothermal_choke_pressure_ratio") result(code)
      import
      real(c_double), value :: loss
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isothermal_choke_pressure_ratio_r32(loss, &
      out, &
      detail) &
        bind(c, name="rm_comp_isothermal_choke_pressure_ratio_f32") result(code)
      import
      real(c_float), value :: loss
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isothermal_mass_flux_r64(p1, &
      p2, &
      temperature, &
      gas_constant, &
      friction_factor, &
      length, &
      diameter, &
      out, &
      detail) &
        bind(c, name="rm_comp_isothermal_mass_flux") result(code)
      import
      real(c_double), value :: p1
      real(c_double), value :: p2
      real(c_double), value :: temperature
      real(c_double), value :: gas_constant
      real(c_double), value :: friction_factor
      real(c_double), value :: length
      real(c_double), value :: diameter
      real(c_double), intent(inout) :: out(3)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isothermal_mass_flux_r32(p1, &
      p2, &
      temperature, &
      gas_constant, &
      friction_factor, &
      length, &
      diameter, &
      out, &
      detail) &
        bind(c, name="rm_comp_isothermal_mass_flux_f32") result(code)
      import
      real(c_float), value :: p1
      real(c_float), value :: p2
      real(c_float), value :: temperature
      real(c_float), value :: gas_constant
      real(c_float), value :: friction_factor
      real(c_float), value :: length
      real(c_float), value :: diameter
      real(c_float), intent(inout) :: out(3)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isothermal_outlet_pressure_r64(p1, &
      mass_flux, &
      temperature, &
      gas_constant, &
      friction_factor, &
      length, &
      diameter, &
      out, &
      detail) &
        bind(c, name="rm_comp_isothermal_outlet_pressure") result(code)
      import
      real(c_double), value :: p1
      real(c_double), value :: mass_flux
      real(c_double), value :: temperature
      real(c_double), value :: gas_constant
      real(c_double), value :: friction_factor
      real(c_double), value :: length
      real(c_double), value :: diameter
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isothermal_outlet_pressure_r32(p1, &
      mass_flux, &
      temperature, &
      gas_constant, &
      friction_factor, &
      length, &
      diameter, &
      out, &
      detail) &
        bind(c, name="rm_comp_isothermal_outlet_pressure_f32") result(code)
      import
      real(c_float), value :: p1
      real(c_float), value :: mass_flux
      real(c_float), value :: temperature
      real(c_float), value :: gas_constant
      real(c_float), value :: friction_factor
      real(c_float), value :: length
      real(c_float), value :: diameter
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isothermal_inlet_pressure_r64(p2, &
      mass_flux, &
      temperature, &
      gas_constant, &
      friction_factor, &
      length, &
      diameter, &
      out, &
      detail) &
        bind(c, name="rm_comp_isothermal_inlet_pressure") result(code)
      import
      real(c_double), value :: p2
      real(c_double), value :: mass_flux
      real(c_double), value :: temperature
      real(c_double), value :: gas_constant
      real(c_double), value :: friction_factor
      real(c_double), value :: length
      real(c_double), value :: diameter
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_isothermal_inlet_pressure_r32(p2, &
      mass_flux, &
      temperature, &
      gas_constant, &
      friction_factor, &
      length, &
      diameter, &
      out, &
      detail) &
        bind(c, name="rm_comp_isothermal_inlet_pressure_f32") result(code)
      import
      real(c_float), value :: p2
      real(c_float), value :: mass_flux
      real(c_float), value :: temperature
      real(c_float), value :: gas_constant
      real(c_float), value :: friction_factor
      real(c_float), value :: length
      real(c_float), value :: diameter
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_adiabatic_mass_flux_r64(gamma, &
      p1, &
      t1, &
      p2, &
      gas_constant, &
      loss, &
      out, &
      detail) &
        bind(c, name="rm_comp_adiabatic_mass_flux") result(code)
      import
      real(c_double), value :: gamma
      real(c_double), value :: p1
      real(c_double), value :: t1
      real(c_double), value :: p2
      real(c_double), value :: gas_constant
      real(c_double), value :: loss
      real(c_double), intent(inout) :: out(6)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_adiabatic_mass_flux_r32(gamma, &
      p1, &
      t1, &
      p2, &
      gas_constant, &
      loss, &
      out, &
      detail) &
        bind(c, name="rm_comp_adiabatic_mass_flux_f32") result(code)
      import
      real(c_float), value :: gamma
      real(c_float), value :: p1
      real(c_float), value :: t1
      real(c_float), value :: p2
      real(c_float), value :: gas_constant
      real(c_float), value :: loss
      real(c_float), intent(inout) :: out(6)
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_volumetric_flow_at_reference_r64(mass_flow, &
      gas_constant, &
      reference_pressure, &
      reference_temperature, &
      out, &
      detail) &
        bind(c, name="rm_comp_volumetric_flow_at_reference") result(code)
      import
      real(c_double), value :: mass_flow
      real(c_double), value :: gas_constant
      real(c_double), value :: reference_pressure
      real(c_double), value :: reference_temperature
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
    function c_volumetric_flow_at_reference_r32(mass_flow, &
      gas_constant, &
      reference_pressure, &
      reference_temperature, &
      out, &
      detail) &
        bind(c, name="rm_comp_volumetric_flow_at_reference_f32") result(code)
      import
      real(c_float), value :: mass_flow
      real(c_float), value :: gas_constant
      real(c_float), value :: reference_pressure
      real(c_float), value :: reference_temperature
      real(c_float), intent(inout) :: out
      type(error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: code
    end function
  end interface

contains

  subroutine isothermal_choke_pressure_ratio_r64(loss, out, status, detail)
    real(c_double), intent(in) :: loss
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isothermal_choke_pressure_ratio_r64(loss, out, detail)
  end subroutine

  subroutine isothermal_choke_pressure_ratio_r32(loss, out, status, detail)
    real(c_float), intent(in) :: loss
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isothermal_choke_pressure_ratio_r32(loss, out, detail)
  end subroutine

  subroutine isothermal_mass_flux_r64(p1, p2, temperature, gas_constant, friction_factor, length, diameter, &
      out, status, detail)
    real(c_double), intent(in) :: p1
    real(c_double), intent(in) :: p2
    real(c_double), intent(in) :: temperature
    real(c_double), intent(in) :: gas_constant
    real(c_double), intent(in) :: friction_factor
    real(c_double), intent(in) :: length
    real(c_double), intent(in) :: diameter
    real(c_double), intent(out) :: out(3)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isothermal_mass_flux_r64(p1, p2, temperature, gas_constant, friction_factor, length, diameter, &
        out, detail)
  end subroutine

  subroutine isothermal_mass_flux_r32(p1, p2, temperature, gas_constant, friction_factor, length, diameter, &
      out, status, detail)
    real(c_float), intent(in) :: p1
    real(c_float), intent(in) :: p2
    real(c_float), intent(in) :: temperature
    real(c_float), intent(in) :: gas_constant
    real(c_float), intent(in) :: friction_factor
    real(c_float), intent(in) :: length
    real(c_float), intent(in) :: diameter
    real(c_float), intent(out) :: out(3)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isothermal_mass_flux_r32(p1, p2, temperature, gas_constant, friction_factor, length, diameter, &
        out, detail)
  end subroutine

  subroutine isothermal_outlet_pressure_r64(p1, mass_flux, temperature, gas_constant, friction_factor, &
      length, diameter, out, status, detail)
    real(c_double), intent(in) :: p1
    real(c_double), intent(in) :: mass_flux
    real(c_double), intent(in) :: temperature
    real(c_double), intent(in) :: gas_constant
    real(c_double), intent(in) :: friction_factor
    real(c_double), intent(in) :: length
    real(c_double), intent(in) :: diameter
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isothermal_outlet_pressure_r64(p1, mass_flux, temperature, gas_constant, friction_factor, &
        length, diameter, out, detail)
  end subroutine

  subroutine isothermal_outlet_pressure_r32(p1, mass_flux, temperature, gas_constant, friction_factor, &
      length, diameter, out, status, detail)
    real(c_float), intent(in) :: p1
    real(c_float), intent(in) :: mass_flux
    real(c_float), intent(in) :: temperature
    real(c_float), intent(in) :: gas_constant
    real(c_float), intent(in) :: friction_factor
    real(c_float), intent(in) :: length
    real(c_float), intent(in) :: diameter
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isothermal_outlet_pressure_r32(p1, mass_flux, temperature, gas_constant, friction_factor, &
        length, diameter, out, detail)
  end subroutine

  subroutine isothermal_inlet_pressure_r64(p2, mass_flux, temperature, gas_constant, friction_factor, length, &
      diameter, out, status, detail)
    real(c_double), intent(in) :: p2
    real(c_double), intent(in) :: mass_flux
    real(c_double), intent(in) :: temperature
    real(c_double), intent(in) :: gas_constant
    real(c_double), intent(in) :: friction_factor
    real(c_double), intent(in) :: length
    real(c_double), intent(in) :: diameter
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isothermal_inlet_pressure_r64(p2, mass_flux, temperature, gas_constant, friction_factor, &
        length, diameter, out, detail)
  end subroutine

  subroutine isothermal_inlet_pressure_r32(p2, mass_flux, temperature, gas_constant, friction_factor, length, &
      diameter, out, status, detail)
    real(c_float), intent(in) :: p2
    real(c_float), intent(in) :: mass_flux
    real(c_float), intent(in) :: temperature
    real(c_float), intent(in) :: gas_constant
    real(c_float), intent(in) :: friction_factor
    real(c_float), intent(in) :: length
    real(c_float), intent(in) :: diameter
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_isothermal_inlet_pressure_r32(p2, mass_flux, temperature, gas_constant, friction_factor, &
        length, diameter, out, detail)
  end subroutine

  subroutine adiabatic_mass_flux_r64(gamma, p1, t1, p2, gas_constant, loss, out, status, detail)
    real(c_double), intent(in) :: gamma
    real(c_double), intent(in) :: p1
    real(c_double), intent(in) :: t1
    real(c_double), intent(in) :: p2
    real(c_double), intent(in) :: gas_constant
    real(c_double), intent(in) :: loss
    real(c_double), intent(out) :: out(6)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_adiabatic_mass_flux_r64(gamma, p1, t1, p2, gas_constant, loss, out, detail)
  end subroutine

  subroutine adiabatic_mass_flux_r32(gamma, p1, t1, p2, gas_constant, loss, out, status, detail)
    real(c_float), intent(in) :: gamma
    real(c_float), intent(in) :: p1
    real(c_float), intent(in) :: t1
    real(c_float), intent(in) :: p2
    real(c_float), intent(in) :: gas_constant
    real(c_float), intent(in) :: loss
    real(c_float), intent(out) :: out(6)
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_adiabatic_mass_flux_r32(gamma, p1, t1, p2, gas_constant, loss, out, detail)
  end subroutine

  subroutine volumetric_flow_at_reference_r64(mass_flow, gas_constant, reference_pressure, &
      reference_temperature, out, status, detail)
    real(c_double), intent(in) :: mass_flow
    real(c_double), intent(in) :: gas_constant
    real(c_double), intent(in) :: reference_pressure
    real(c_double), intent(in) :: reference_temperature
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_volumetric_flow_at_reference_r64(mass_flow, gas_constant, reference_pressure, &
        reference_temperature, out, detail)
  end subroutine

  subroutine volumetric_flow_at_reference_r32(mass_flow, gas_constant, reference_pressure, &
      reference_temperature, out, status, detail)
    real(c_float), intent(in) :: mass_flow
    real(c_float), intent(in) :: gas_constant
    real(c_float), intent(in) :: reference_pressure
    real(c_float), intent(in) :: reference_temperature
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(error_detail), intent(out), optional :: detail

    out = ieee_value(out, ieee_quiet_nan)
    status = c_volumetric_flow_at_reference_r32(mass_flow, gas_constant, reference_pressure, &
        reference_temperature, out, detail)
  end subroutine

end module ricemath_fluid_compressible_pipe_flow

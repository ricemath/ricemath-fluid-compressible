! Input that the C library refuses gives a status. The program goes on.
program errors
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use ricemath_fluid_compressible
  implicit none
  real(c_double) :: y
  real(c_float) :: ys
  integer(c_int32_t) :: status
  type(error_detail) :: detail

  call isentropic_temperature_ratio(0.5_c_double, 2.0_c_double, y, status, detail)
  call check(error_kind(status) == rm_invalid_input, "bad gamma kind")
  call check(error_kind_name(status) /= "", "kind name")
  call check(error_field(detail) == "gamma", "bad gamma name")
  call check(error_position(status) == 0, "bad gamma position")
  call check(ieee_is_nan(y), "out is NaN")

  call normal_shock_mach(1.4_c_float, 0.5_c_float, ys, status)
  call check(error_kind(status) == rm_invalid_input, "subsonic shock")
  call check(error_position(status) == 1, "subsonic shock position")

  call isentropic_mach_from_area_ratio(1.4_c_double, 2.0_c_double, 7_c_int32_t, y, status, detail)
  call check(error_kind(status) == rm_invalid_input, "bad regime")
  call check(error_field(detail) == "regime", "bad regime name")

  call oblique_shock_wave_angle(1.4_c_double, 2.0_c_double, 1.5_c_double, rm_weak, y, status)
  call check(error_kind(status) == rm_no_value, "detached shock")

  call isentropic_temperature_ratio(1.4_c_double, 2.0_c_double, y, status, detail)
  call check(status == rm_ok .and. detail%code == 0, "success after errors")
  call check(library_version() /= "", "version")
  print *, "errors: ok"

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what

    if (.not. ok) then
      print *, "failed: ", what
      error stop 1
    end if
  end subroutine
end program

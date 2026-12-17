program quickstart
  use ricemath_fluid_compressible
  implicit none
  real(c_double) :: pressure, mach2
  integer(c_int32_t) :: status
  type(error_detail) :: detail

  call normal_shock_pressure_ratio(1.4_c_double, 2.0_c_double, pressure, status)
  if (status /= rm_ok) error stop "pressure ratio failed"
  call normal_shock_mach(1.4_c_double, 2.0_c_double, mach2, status)
  if (status /= rm_ok) error stop "downstream Mach failed"
  print "(a, f8.4)", "pressure ratio:  ", pressure
  print "(a, f8.4)", "downstream Mach: ", mach2

  call normal_shock_mach(1.4_c_double, 0.5_c_double, mach2, status, detail)
  print "(4a)", "error: ", error_kind_name(status), " in ", error_field(detail)
end program

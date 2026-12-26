! Replays the pipe flow functions against the reference rows of ../tests/pipe_flow/refs.rs (made by
! tools/oracle) at the tolerance of tests/pipe_flow.rs, gives an invalid input to each function, and
! checks that every double function of the C header is public in
! src/ricemath_fluid_compressible_pipe_flow.f90. Run from the fortran/ folder.
program pipe_flow
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use ricemath_fluid_compressible
  use ricemath_fluid_compressible_pipe_flow
  implicit none
  integer :: failures, unit, io, n_iso, n_adi
  character(len=512) :: line
  character(len=1) :: tag
  real(c_double) :: iso(8, 16), adi(6, 16), row(8)
  real(c_double) :: o1, o3(3), o6(6), ratio, p1, t1, r
  real(c_float) :: s1, s3(3)
  integer(c_int32_t) :: status
  type(error_detail) :: detail
  integer :: i

  failures = 0
  n_iso = 0
  n_adi = 0
  tag = " "
  ! the reference rows are read in place
  open (newunit=unit, file="../tests/pipe_flow/refs.rs", status="old", action="read")
  do
    read (unit, "(a)", iostat=io) line
    if (io /= 0) exit
    if (index(line, "const ISO:") > 0) then
      tag = "I"
    else if (index(line, "const ADI:") > 0) then
      tag = "A"
    else if (index(line, "];") == 1) then
      tag = " "
    else if (tag /= " " .and. index(line, "[") > 0 .and. index(line, "],") > 0) then
      if (tag == "I") then
        n_iso = n_iso + 1
        call parse_row(line, iso(:, n_iso), 8)
      else
        n_adi = n_adi + 1
        call parse_row(line, adi(:, n_adi), 6)
      end if
    end if
  end do
  close (unit)
  call check(n_iso == 5, "five isothermal rows")
  call check(n_adi == 6, "six adiabatic rows")

  ! isothermal rows: p1, G, T, R, f, L, D, p2
  do i = 1, n_iso
    row = iso(:, i)
    call isothermal_mass_flux(row(1), row(8), row(3), row(4), row(5), row(6), row(7), o3, status)
    call check(status == rm_ok .and. same(o3(3), 0.0_c_double), "isothermal flow is not choked")
    call near(o3(1), row(2), 1.0e-9_c_double, "isothermal_mass_flux")
    call isothermal_outlet_pressure(row(1), row(2), row(3), row(4), row(5), row(6), row(7), o1, status)
    call near(o1, row(8), 1.0e-9_c_double, "isothermal_outlet_pressure")
    call isothermal_inlet_pressure(row(8), row(2), row(3), row(4), row(5), row(6), row(7), o1, status)
    call near(o1, row(1), 1.0e-9_c_double, "isothermal_inlet_pressure")
  end do
  call isothermal_mass_flux(real(iso(1, 1), c_float), real(iso(8, 1), c_float), real(iso(3, 1), c_float), &
    real(iso(4, 1), c_float), real(iso(5, 1), c_float), real(iso(6, 1), c_float), real(iso(7, 1), c_float), s3, status)
  call near(real(s3(1), c_double), iso(2, 1), 1.0e-3_c_double, "isothermal_mass_flux single")

  call isothermal_choke_pressure_ratio(0.02_c_double * 100.0_c_double / 0.05_c_double, ratio, status)
  call near(ratio**2 - 1.0_c_double - 2.0_c_double * log(ratio), 40.0_c_double, 1.0e-9_c_double, "choke ratio equation")
  call isothermal_choke_pressure_ratio(0.0_c_double, o1, status)
  call check(same(o1, 1.0_c_double), "no loss gives ratio 1")
  call isothermal_choke_pressure_ratio(40.0_c_float, s1, status)
  call near(real(s1, c_double), ratio, 1.0e-3_c_double, "choke ratio single")
  call isothermal_mass_flux(5.0e5_c_double, 1.0e3_c_double, 300.0_c_double, 287.05_c_double, 0.02_c_double, &
    100.0_c_double, 0.05_c_double, o3, status)
  call check(same(o3(3), 1.0_c_double), "a low outlet pressure chokes the flow")
  call near(o3(2), 5.0e5_c_double / ratio, 1.0e-9_c_double, "choked outlet pressure")

  ! adiabatic rows: gamma, M1, f L / D, M2, p2/p1, T2/T1
  p1 = 3.0e5_c_double
  t1 = 300.0_c_double
  r = 287.05_c_double
  do i = 1, n_adi
    call adiabatic_mass_flux(adi(1, i), p1, t1, p1 * adi(5, i), r, adi(3, i), o6, status)
    call check(status == rm_ok .and. same(o6(6), 0.0_c_double), "adiabatic flow is not choked")
    call near(o6(2), adi(2, i), 1.0e-8_c_double, "adiabatic Mach 1")
    call near(o6(3), adi(4, i), 1.0e-8_c_double, "adiabatic Mach 2")
    call near(o6(4), t1 * adi(6, i), 1.0e-9_c_double, "adiabatic outlet temperature")
    call near(o6(1), p1 * adi(2, i) * sqrt(adi(1, i) / (r * t1)), 1.0e-8_c_double, "adiabatic mass flux")
  end do
  call adiabatic_mass_flux(1.4_c_double, 3.0e5_c_double, 300.0_c_double, 1.0e3_c_double, r, 32.0_c_double, o6, status)
  call check(same(o6(3), 1.0_c_double) .and. same(o6(6), 1.0_c_double), "the adiabatic flow chokes at Mach 1")

  call volumetric_flow_at_reference(2.0_c_double, r, 101325.0_c_double, 273.15_c_double, o1, status)
  call near(o1, 2.0_c_double * r * 273.15_c_double / 101325.0_c_double, 1.0e-14_c_double, "volumetric_flow_at_reference")
  call volumetric_flow_at_reference(0.0_c_double, r, 1.0e5_c_double, 300.0_c_double, o1, status)
  call check(same(o1, 0.0_c_double), "zero mass flow")
  call volumetric_flow_at_reference(2.0_c_float, 287.05_c_float, 101325.0_c_float, 273.15_c_float, s1, status)
  call near(real(s1, c_double), 2.0_c_double * r * 273.15_c_double / 101325.0_c_double, 1.0e-5_c_double, "volumetric single")

  ! an invalid input gives a status, names the input and gives NaN
  call isothermal_mass_flux(0.0_c_double, 4.0e5_c_double, 300.0_c_double, r, 0.02_c_double, 100.0_c_double, &
    0.05_c_double, o3, status, detail)
  call check(error_kind(status) == rm_invalid_input .and. error_field(detail) == "p1", "bad p1")
  call check(all(ieee_is_nan(o3)), "out is NaN")
  call isothermal_choke_pressure_ratio(-1.0_c_double, o1, status)
  call check(error_kind(status) == rm_invalid_input, "negative loss")
  call isothermal_outlet_pressure(5.0e5_c_double, 100.0_c_double, 300.0_c_double, r, 0.02_c_double, 100.0_c_double, &
    0.0_c_double, o1, status)
  call check(error_kind(status) == rm_invalid_input, "zero diameter")
  call isothermal_inlet_pressure(4.0e5_c_double, 100.0_c_double, 300.0_c_double, r, 0.02_c_double, -1.0_c_double, &
    0.05_c_double, o1, status)
  call check(error_kind(status) == rm_invalid_input, "negative length")
  call adiabatic_mass_flux(0.5_c_double, 3.0e5_c_double, 300.0_c_double, 2.0e5_c_double, r, 5.0_c_double, o6, status)
  call check(error_kind(status) == rm_invalid_input, "gamma below 1")
  call volumetric_flow_at_reference(1.0_c_double, r, 0.0_c_double, 300.0_c_double, o1, status, detail)
  call check(error_kind(status) == rm_invalid_input .and. error_field(detail) == "reference_pressure", &
    "zero reference pressure")

  call coverage("../capi/include/ricemath_fluid_compressible_pipe_flow.h", &
    "src/ricemath_fluid_compressible_pipe_flow.f90")

  if (failures > 0) then
    print *, "pipe_flow: failures:", failures
    error stop 1
  end if
  print *, "pipe_flow: ok"

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print *, "FAIL: ", what
    end if
  end subroutine

  logical function same(a, b)
    real(c_double), intent(in) :: a, b
    same = abs(a - b) <= 0.0_c_double
  end function

  subroutine near(got, want, tol, what)
    real(c_double), intent(in) :: got, want, tol
    character(len=*), intent(in) :: what
    call check(abs(got - want) <= tol * abs(want), what)
  end subroutine

  ! numbers of a line like "    [500_000.0, 116.1, ...],"
  subroutine parse_row(text, values, count)
    character(len=*), intent(in) :: text
    integer, intent(in) :: count
    real(c_double), intent(out) :: values(count)
    character(len=512) :: work
    integer :: k, a, b, q
    work = text
    a = index(work, "[") + 1
    b = index(work, "]") - 1
    work = work(a:b)
    do k = 1, len_trim(work)
      if (work(k:k) == "_") work(k:k) = " "
    end do
    ! squeeze the blanks out of the digit groups
    q = 0
    do k = 1, len_trim(work)
      if (work(k:k) /= " ") then
        q = q + 1
        work(q:q) = work(k:k)
      end if
    end do
    work(q + 1:) = ""
    read (work, *) values
  end subroutine

  ! every double function of the header is public in the module source
  subroutine coverage(header, module_file)
    character(len=*), intent(in) :: header, module_file
    character(len=512) :: hline
    character(len=64) :: name
    character(len=8192) :: text
    integer :: u, ios, pos, q, n, listed
    text = ""
    n = 1
    open (newunit=u, file=module_file, status="old", action="read")
    do
      read (u, "(a)", iostat=ios) hline
      if (ios /= 0) exit
      if (index(hline, "  public :: ") == 1) then
        text(n:) = trim(hline) // " "
        n = n + len_trim(hline) + 1
      end if
    end do
    close (u)
    listed = 0
    open (newunit=u, file=header, status="old", action="read")
    do
      read (u, "(a)", iostat=ios) hline
      if (ios /= 0) exit
      pos = index(hline, "int32_t rm_comp_")
      if (pos /= 1) cycle
      q = index(hline, "(")
      if (index(hline(1:q), "##") > 0 .or. q < 17) cycle
      name = hline(17:q - 1)
      if (len_trim(name) > 4) then
        if (name(len_trim(name) - 3:len_trim(name)) == "_f32") cycle
      end if
      listed = listed + 1
      call check(index(text, ":: " // trim(name) // " ") > 0, "not in the Fortran module: " // trim(name))
    end do
    close (u)
    call check(listed >= 6, "the header lists the pipe flow functions")
  end subroutine

end program pipe_flow

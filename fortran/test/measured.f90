! Measured generics: plain bits, reference table, correlation, exact inputs, errors, notes.
program measured_check
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan, ieee_value, ieee_quiet_nan, ieee_positive_inf
  use ricemath_fluid_compressible
  use, intrinsic :: iso_c_binding, only: c_int64_t
  implicit none
  integer :: failures = 0, rows = 0

  call plain_and_exact()
  call correlation_and_variance()
  call errors_and_notes()
  call table("../tests/data/uncertain_reference.tsv")
  if (rows == 0 .or. failures > 0) error stop 1
  print *, "measured: ok", rows, "rows"

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what

    if (.not. ok) then
      print *, "failed: ", what
      failures = failures + 1
    end if
  end subroutine

  logical function same(a, b)
    real(c_double), intent(in) :: a, b
    same = transfer(a, 0_c_int64_t) == transfer(b, 0_c_int64_t)
  end function

  logical function close(a, b)
    real(c_double), intent(in) :: a, b
    close = abs(a - b) <= 1.0e-12_c_double * (1.0_c_double + abs(b))
  end function

  subroutine plain_and_exact()
    real(c_double) :: y
    type(measured_result) :: r, e
    integer(c_int32_t) :: status

    call isentropic_temperature_ratio(1.4_c_double, 2.0_c_double, y, status)
    call isentropic_temperature_ratio(measured(1.4_c_double, 0.01_c_double), &
      measured(2.0_c_double, 0.05_c_double), r, status)
    call check(status == rm_ok .and. same(r%value, y), "nominal bits equal plain call")
    call check(size(r%gradient) == 2 .and. r%note == 0, "gradient size, no note")
    ! Exact inputs add nothing; all-exact gives a zero deviation.
    call isentropic_temperature_ratio(measured(1.4_c_double, 0.0_c_double), &
      measured(2.0_c_double, 0.05_c_double), e, status)
    call check(close(e%std_dev, abs(e%gradient(2)) * 0.05_c_double), "exact input vanishes")
    call isentropic_temperature_ratio(measured(1.4_c_double, 0.0_c_double), &
      measured(2.0_c_double, 0.0_c_double), e, status)
    call check(status == rm_ok .and. same(e%std_dev, 0.0_c_double), "all exact deviation is zero")
    ! A regime code keeps its plain position.
    call isentropic_mach_from_area_ratio(measured(1.4_c_double, 0.0_c_double), &
      measured(2.0_c_double, 0.01_c_double), rm_supersonic, r, status)
    call isentropic_mach_from_area_ratio(1.4_c_double, 2.0_c_double, rm_supersonic, y, status)
    call check(same(r%value, y), "regime call nominal bits")
  end subroutine

  subroutine correlation_and_variance()
    type(measured_result) :: a, b, c
    type(measured) :: g, m
    real(c_double) :: id(2, 2), rho(2, 2), var
    integer(c_int32_t) :: status

    g = measured(1.4_c_double, 0.02_c_double)
    m = measured(2.0_c_double, 0.05_c_double)
    id = reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [2, 2])
    call isentropic_pressure_ratio(g, m, a, status)
    call isentropic_pressure_ratio(g, m, b, status, correlation=id)
    call check(same(a%std_dev, b%std_dev), "omitted correlation is the identity")
    rho = reshape([1.0_c_double, 0.5_c_double, 0.5_c_double, 1.0_c_double], [2, 2])
    call isentropic_pressure_ratio(g, m, c, status, correlation=rho)
    var = (a%gradient(1) * g%std_dev)**2 + (a%gradient(2) * m%std_dev)**2 &
      + 2 * a%gradient(1) * a%gradient(2) * g%std_dev * m%std_dev * 0.5_c_double
    call check(status == rm_ok .and. close(c%std_dev, sqrt(var)), "full double sum")
  end subroutine

  subroutine errors_and_notes()
    type(measured_result) :: r
    type(error_detail) :: d
    integer(c_int32_t) :: status
    real(c_double) :: nan, inf

    nan = ieee_value(nan, ieee_quiet_nan)
    inf = ieee_value(inf, ieee_positive_inf)
    call isentropic_temperature_ratio(measured(1.4_c_double, -0.1_c_double), &
      measured(2.0_c_double, 0.0_c_double), r, status, d)
    call check(error_kind(status) == rm_bad_std_dev .and. error_field(d) == "std_dev", "negative std_dev")
    call isentropic_temperature_ratio(measured(1.4_c_double, 0.0_c_double), &
      measured(2.0_c_double, inf), r, status, d)
    call check(error_kind(status) == rm_bad_std_dev .and. error_position(status) == 1, "infinite std_dev")
    call isentropic_temperature_ratio(measured(1.4_c_double, 0.0_c_double), &
      measured(2.0_c_double, nan), r, status, d)
    call check(error_kind(status) == rm_bad_std_dev, "NaN std_dev")
    call check(ieee_is_nan(r%value), "error leaves NaN")
    call isentropic_temperature_ratio(measured(0.5_c_double, 0.0_c_double), &
      measured(2.0_c_double, 0.1_c_double), r, status, d)
    call check(error_kind(status) == rm_invalid_input .and. error_field(d) == "gamma", "nominal error reason")
    ! gamma 1.04 with u = 0.03: two deviations reach 0.98, below the bound 1.
    call isentropic_temperature_ratio(measured(1.04_c_double, 0.03_c_double), &
      measured(2.0_c_double, 0.0_c_double), r, status)
    call check(status == rm_ok .and. r%note_kind == rm_note_near_limit .and. r%note_input == 1, "near_limit note")
    call check(index(r%note_message, "near_limit") > 0 .and. index(r%note_message, "(input gamma)") > 0, &
      "note text names near_limit and input")
    call check(.not. ieee_is_nan(r%value) .and. r%std_dev > 0, "near limit keeps full results")
    ! The slope of the area ratio is not finite at ratio 1: no output remains available.
    call isentropic_mach_from_area_ratio(measured(1.4_c_double, 0.0_c_double), &
      measured(1.0_c_double, 0.01_c_double), 0_c_int32_t, r, status)
    call check(error_kind(status) == rm_unavailable, "jump reports unavailable")
  end subroutine

  subroutine table(path)
    character(len=*), intent(in) :: path
    character(len=2000) :: line
    character(len=64) :: name, branch
    real(c_double) :: gm, x, ug, ux, val, dg, dx, sd, plain
    type(measured_result) :: r
    integer(c_int32_t) :: status
    integer :: unit, ios

    open (newunit=unit, file=path, status="old", action="read", iostat=ios)
    if (ios /= 0) then
      print *, "failed: reference table not found"
      failures = failures + 1
      return
    end if
    do
      read (unit, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#") cycle
      read (line, *, iostat=ios) name
      if (ios /= 0) cycle
      if (.not. any(name == [character(len=64) :: "isentropic_temperature_ratio", "isentropic_pressure_ratio", &
        "isentropic_density_ratio", "isentropic_area_ratio", "fanno_temperature_ratio", "fanno_pressure_ratio"])) cycle
      read (line, *) name, branch, gm, x, ug, ux, val, dg, dx, sd
      select case (trim(name))
      case ("isentropic_temperature_ratio")
        call isentropic_temperature_ratio(measured(gm, ug), measured(x, ux), r, status)
        call isentropic_temperature_ratio(gm, x, plain, status)
      case ("isentropic_pressure_ratio")
        call isentropic_pressure_ratio(measured(gm, ug), measured(x, ux), r, status)
        call isentropic_pressure_ratio(gm, x, plain, status)
      case ("isentropic_density_ratio")
        call isentropic_density_ratio(measured(gm, ug), measured(x, ux), r, status)
        call isentropic_density_ratio(gm, x, plain, status)
      case ("isentropic_area_ratio")
        call isentropic_area_ratio(measured(gm, ug), measured(x, ux), r, status)
        call isentropic_area_ratio(gm, x, plain, status)
      case ("fanno_temperature_ratio")
        call fanno_temperature_ratio(measured(gm, ug), measured(x, ux), r, status)
        call fanno_temperature_ratio(gm, x, plain, status)
      case default
        call fanno_pressure_ratio(measured(gm, ug), measured(x, ux), r, status)
        call fanno_pressure_ratio(gm, x, plain, status)
      end select
      rows = rows + 1
      call check(status == rm_ok .and. same(r%value, plain) .and. close(r%value, val) &
        .and. close(r%gradient(1), dg) .and. close(r%gradient(2), dx) .and. close(r%std_dev, sd), &
        "table row " // trim(name))
    end do
    close (unit)
  end subroutine
end program

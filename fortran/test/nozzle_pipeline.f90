! Replays the reference rows of ../tests/data/nozzle_reference.tsv, of ../tests/pipeline/refs.rs and of
! ../tests/pipeline/refs_compression.rs (read in place; made by tools/oracle) at the tolerance of
! tests/nozzle.rs, tests/pipeline.rs and tests/compression.rs, gives one invalid input to each function,
! and checks that every double function of the C header is public in
! src/ricemath_fluid_compressible_nozzle_pipeline.f90. Run from the fortran/ folder.
program nozzle_pipeline
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use ricemath_fluid_compressible
  use ricemath_fluid_compressible_nozzle_pipeline
  implicit none
  integer :: failures, unit, io, p, n_cases, i, f
  character(len=1024) :: line
  character(len=24) :: tag
  real(c_double) :: v(9), o1, o2(2), o3(3), o4(4), o8(8), tol, cases(11, 64), q, e, iso, isen, tr1, tr2, pex, es
  real(c_float) :: s1, s2(2), s3(3), s8(8)
  integer(c_int32_t) :: status, code
  integer :: n_rows
  type(error_detail) :: detail
  type(pipeline_input) :: inp
  type(pipeline_input_f32) :: inps
  logical :: in_cases

  failures = 0
  n_rows = 0
  open (newunit=unit, file="../tests/data/nozzle_reference.tsv", status="old", action="read")
  do
    read (unit, "(a)", iostat=io) line
    if (io /= 0) exit
    if (line(1:1) == "#" .or. len_trim(line) == 0) cycle
    do p = 1, len_trim(line)
      if (line(p:p) == achar(9)) line(p:p) = " "
    end do
    p = index(line, " ")
    tag = line(1:p - 1)
    v = 0.0_c_double
    n_rows = n_rows + 1
    select case (trim(tag))
    case ("critical", "choked_param")
      read (line(p:), *) v(1:2)
      if (trim(tag) == "critical") then
        call nozzle_critical_pressure_ratio(v(1), o1, status)
      else
        call nozzle_choked_flow_parameter(v(1), o1, status)
      end if
      call near(o1, v(2), 1.0e-11_c_double, trim(tag))
    case ("param")
      read (line(p:), *) v(1:3)
      call nozzle_mass_flow_parameter(v(2), v(1), o1, status)
      call near(o1, v(3), 1.0e-11_c_double, "nozzle_mass_flow_parameter")
    case ("ratios")
      read (line(p:), *) v(1:5)
      tol = merge(1.0e-8_c_double, 1.0e-11_c_double, v(2) < 1.01_c_double)
      call nozzle_pressure_ratios(v(2), v(1), o3, status)
      call near(o3(1), v(3), tol, "nozzle_pressure_ratios r1")
      call near(o3(2), v(4), tol, "nozzle_pressure_ratios r2")
      call near(o3(3), v(5), tol, "nozzle_pressure_ratios r3")
    case ("cf")
      read (line(p:), *) v(1:4)
      tol = merge(1.0e-8_c_double, 1.0e-11_c_double, v(2) < 1.01_c_double)
      call nozzle_thrust_coefficient(v(2), v(3), v(1), o1, status)
      call near(o1, v(4), tol, "nozzle_thrust_coefficient")
    case ("regime")
      read (line(p:), *) v(1:4)
      call nozzle_regime(v(2), v(3), v(1), code, status)
      call check(status == rm_ok .and. code == nint(v(4), c_int32_t), "nozzle_regime")
    case ("shock")
      read (line(p:), *) v(1:7)
      tol = merge(1.0e-7_c_double, 1.0e-10_c_double, v(2) < 1.01_c_double)
      call nozzle_shock_location(v(2), v(3), v(1), o4, status)
      call near(o4(1), v(4), tol, "shock mach")
      call near(o4(2), v(5), tol, "shock area ratio")
      call near(o4(3), v(6), tol, "exit mach")
      call near(o4(4), v(7), tol, "total pressure ratio")
    case ("choked_mdot")
      read (line(p:), *) v(1:6)
      call nozzle_choked_mass_flow(v(1), v(2), v(3), v(4), v(5), o1, status)
      call near(o1, v(6), 1.0e-11_c_double, "nozzle_choked_mass_flow")
      call nozzle_throat_area_for_mass_flow(v(6), v(2), v(3), v(4), v(5), o1, status)
      call near(o1, v(1), 1.0e-11_c_double, "nozzle_throat_area_for_mass_flow")
      call nozzle_mass_flow(v(1), 1.0_c_double, v(2), v(3), v(4), v(5), o1, status)
      call check(status == rm_ok .and. o1 > 0.0_c_double, "nozzle_mass_flow at Mach 1")
      call near(o1, v(6), 1.0e-9_c_double, "nozzle_mass_flow at Mach 1 is the choked flow")
    case ("discharge")
      read (line(p:), *) v(1:9)
      call nozzle_discharge_mass_flow(v(1), v(2), v(3), v(4), v(5), v(6), v(7), o2, status)
      call near(o2(1), v(8), 1.0e-11_c_double, "nozzle_discharge_mass_flow")
      call check(abs(o2(2) - v(9)) <= 0.0_c_double, "discharge choked flag")
    case ("cstar")
      read (line(p:), *) v(1:4)
      call nozzle_characteristic_velocity(v(1), v(2), v(3), o1, status)
      call near(o1, v(4), 1.0e-11_c_double, "nozzle_characteristic_velocity")
    case ("isp")
      read (line(p:), *) v(1:3)
      call nozzle_specific_impulse(v(1), v(2), o1, status)
      call near(o1, v(3), 1.0e-11_c_double, "nozzle_specific_impulse")
    case default
      call check(.false., "unknown tag " // trim(tag))
    end select
  end do
  close (unit)
  call check(n_rows >= 80, "the nozzle table has 80 rows or more")
  call nozzle_thrust(0.001_c_double, 1.0e6_c_double, 1.5_c_double, o1, status)
  call near(o1, 1500.0_c_double, 1.0e-15_c_double, "nozzle_thrust")

  ! pipeline rows: formula, sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, Q
  n_cases = 0
  in_cases = .false.
  open (newunit=unit, file="../tests/pipeline/refs.rs", status="old", action="read")
  do
    read (unit, "(a)", iostat=io) line
    if (io /= 0) exit
    if (index(line, "const CASES:") > 0) then
      in_cases = .true.
    else if (index(line, "];") == 1) then
      in_cases = .false.
    else if (in_cases .and. index(line, "[") > 0 .and. index(line, "],") > 0) then
      n_cases = n_cases + 1
      call parse_row(line, cases(:, n_cases), 11)
    end if
  end do
  close (unit)
  call check(n_cases == 60, "sixty pipeline cases")
  do i = 1, n_cases
    f = nint(cases(1, i))
    inp = pipeline_input(cases(2, i), cases(3, i), cases(4, i), cases(5, i), cases(6, i), cases(7, i), &
      cases(8, i), cases(9, i), cases(10, i), 288.7_c_double, 101325.0_c_double)
    q = cases(11, i)
    call pipeline_flow(int(f, c_int32_t), inp, o1, status)
    call near(o1, q, 1.0e-12_c_double, "pipeline_flow")
    call pipeline_inlet_pressure(int(f, c_int32_t), inp, q, o1, status)
    call near(o1, inp%p1, 1.0e-10_c_double, "pipeline_inlet_pressure")
    call pipeline_outlet_pressure(int(f, c_int32_t), inp, q, o1, status)
    call near(o1, inp%p2, 1.0e-10_c_double, "pipeline_outlet_pressure")
    call pipeline_length(int(f, c_int32_t), inp, q, o1, status)
    call near(o1, inp%length, 1.0e-10_c_double, "pipeline_length")
    call pipeline_diameter(int(f, c_int32_t), inp, q, o1, status)
    call near(o1, inp%diameter, 1.0e-10_c_double, "pipeline_diameter")
  end do
  inp = pipeline_input(0.693_c_double, 277.15_c_double, 160000.0_c_double, 0.34_c_double, 9.0e6_c_double, &
    2.0e6_c_double, 1.0_c_double, 1.0_c_double, 1.0e-5_c_double, 288.7_c_double, 101325.0_c_double)
  call pipeline_flow_all(inp, o8, status)
  call check(status == rm_ok, "pipeline_flow_all status")
  do i = 0, 7
    call pipeline_flow(int(i, c_int32_t), inp, o1, status)
    call check(abs(o8(i + 1) - o1) <= 0.0_c_double, "pipeline_flow_all is in enum order")
  end do
  inps = pipeline_input_f32(0.693_c_float, 277.15_c_float, 160000.0_c_float, 0.34_c_float, 9.0e6_c_float, &
    2.0e6_c_float, 1.0_c_float, 1.0_c_float, 1.0e-5_c_float, 288.7_c_float, 101325.0_c_float)
  call pipeline_flow_all(inps, s8, status)
  call near(real(s8(1), c_double), o8(1), 1.0e-4_c_double, "pipeline_flow_all single")

  ! compression: the values of refs_compression.rs, read in place
  iso = const_of("ISO_WORK:")
  isen = const_of("ISEN_WORK:")
  tr1 = const_of("T_RISE_ETA1:")
  tr2 = const_of("T_RISE_ETA078:")
  pex = const_of("POLY_EXP:")
  es = const_of("ETA_S:")
  call isothermal_work_compression(1.0e5_c_double, 1.0e6_c_double, 300.0_c_double, 1.0_c_double, o1, status)
  call near(o1, iso, 1.0e-13_c_double, "isothermal_work_compression")
  call isentropic_work_compression(300.0_c_double, 1.4_c_double, 1.0e5_c_double, 1.0e6_c_double, &
    1.0_c_double, 0.78_c_double, o1, status)
  call near(o1, isen, 1.0e-13_c_double, "isentropic_work_compression")
  call isentropic_t_rise_compression(286.8_c_double, 54050.0_c_double, 432400.0_c_double, 1.4_c_double, &
    1.0_c_double, o1, status)
  call near(o1, tr1, 1.0e-13_c_double, "isentropic_t_rise_compression eta 1")
  call isentropic_t_rise_compression(286.8_c_double, 54050.0_c_double, 432400.0_c_double, 1.4_c_double, &
    0.78_c_double, o1, status)
  call near(o1, tr2, 1.0e-13_c_double, "isentropic_t_rise_compression eta 0.78")
  call polytropic_exponent(1.4_c_double, 0.78_c_double, o1, status)
  call near(o1, pex, 1.0e-13_c_double, "polytropic_exponent")
  call polytropic_efficiency_from_exponent(1.4_c_double, o1, e, status)
  call near(e, 0.78_c_double, 1.0e-13_c_double, "polytropic_efficiency_from_exponent")
  call isentropic_efficiency_from_polytropic(10.0_c_double, 1.4_c_double, 0.78_c_double, o1, status)
  call near(o1, es, 1.0e-13_c_double, "isentropic_efficiency_from_polytropic")
  call polytropic_efficiency_from_isentropic(10.0_c_double, 1.4_c_double, o1, e, status)
  call near(e, 0.78_c_double, 1.0e-12_c_double, "polytropic_efficiency_from_isentropic")
  call compression_power(5000.0_c_double, 3.0_c_double, o1, status)
  call check(abs(o1 - 15000.0_c_double) <= 0.0_c_double, "compression_power")
  call compression_power_mass(5000.0_c_double, 0.016_c_double, 2.0_c_double, o1, status)
  call near(o1, 625000.0_c_double, 1.0e-15_c_double, "compression_power_mass")
  call compression_power(5000.0_c_float, 3.0_c_float, s1, status)
  call check(abs(s1 - 15000.0_c_float) <= 0.0_c_float, "compression_power single")

  ! an invalid input gives a status, names the input and gives NaN
  call nozzle_mass_flow_parameter(-1.0_c_double, 1.4_c_double, o1, status)
  call bad("nozzle_mass_flow_parameter")
  call nozzle_choked_flow_parameter(1.0_c_double, o1, status)
  call bad("nozzle_choked_flow_parameter")
  call nozzle_mass_flow(0.0_c_double, 1.0_c_double, 1.0e6_c_double, 300.0_c_double, 1.4_c_double, 287.0_c_double, o1, status)
  call bad("nozzle_mass_flow")
  call nozzle_choked_mass_flow(0.001_c_double, -1.0_c_double, 300.0_c_double, 1.4_c_double, 287.0_c_double, o1, status)
  call bad("nozzle_choked_mass_flow")
  call nozzle_throat_area_for_mass_flow(0.0_c_double, 1.0e6_c_double, 300.0_c_double, 1.4_c_double, 287.0_c_double, o1, status)
  call bad("nozzle_throat_area_for_mass_flow")
  call nozzle_critical_pressure_ratio(0.5_c_double, o1, status)
  call bad("nozzle_critical_pressure_ratio")
  call nozzle_thrust_coefficient(0.5_c_double, 0.1_c_double, 1.4_c_double, o1, status)
  call bad("nozzle_thrust_coefficient")
  call nozzle_thrust(-0.001_c_double, 1.0e6_c_double, 1.5_c_double, o1, status)
  call bad("nozzle_thrust")
  call nozzle_characteristic_velocity(-300.0_c_double, 1.4_c_double, 287.0_c_double, o1, status)
  call bad("nozzle_characteristic_velocity")
  call nozzle_specific_impulse(1.5_c_double, -400.0_c_double, o1, status)
  call bad("nozzle_specific_impulse")
  call nozzle_discharge_mass_flow(0.001_c_double, 1.0e6_c_double, 300.0_c_double, 5.0e5_c_double, 1.4_c_double, &
    287.0_c_double, 0.0_c_double, o2, status, detail)
  call check(error_kind(status) == rm_invalid_input .and. all(ieee_is_nan(o2)), "bad discharge coefficient")
  call nozzle_pressure_ratios(0.5_c_double, 1.4_c_double, o3, status)
  call check(error_kind(status) == rm_invalid_input .and. all(ieee_is_nan(o3)), "nozzle_pressure_ratios")
  call nozzle_shock_location(2.0_c_double, 0.95_c_double, 1.4_c_double, o4, status)
  call check(error_kind(status) == rm_no_value .and. all(ieee_is_nan(o4)), "nozzle_shock_location is not a shock inside")
  call nozzle_regime(-2.0_c_double, 0.5_c_double, 1.4_c_double, code, status)
  call check(error_kind(status) == rm_invalid_input, "nozzle_regime")
  call isothermal_work_compression(0.0_c_double, 1.0e6_c_double, 300.0_c_double, 1.0_c_double, o1, status, detail)
  call check(error_kind(status) == rm_invalid_input .and. error_field(detail) == "p1", "bad p1")
  call isentropic_work_compression(300.0_c_double, 1.0_c_double, 1.0e5_c_double, 1.0e6_c_double, &
    1.0_c_double, 0.8_c_double, o1, status)
  call bad("isentropic_work_compression")
  call isentropic_t_rise_compression(300.0_c_double, 1.0e5_c_double, 1.0e6_c_double, 1.4_c_double, 1.5_c_double, o1, status)
  call bad("isentropic_t_rise_compression")
  call polytropic_exponent(1.4_c_double, 0.0_c_double, o1, status)
  call bad("polytropic_exponent")
  call polytropic_efficiency_from_exponent(1.0_c_double, 1.2_c_double, o1, status)
  call bad("polytropic_efficiency_from_exponent")
  call isentropic_efficiency_from_polytropic(-1.0_c_double, 1.4_c_double, 0.8_c_double, o1, status)
  call bad("isentropic_efficiency_from_polytropic")
  call polytropic_efficiency_from_isentropic(10.0_c_double, 1.4_c_double, 0.0_c_double, o1, status)
  call bad("polytropic_efficiency_from_isentropic")
  call compression_power(5000.0_c_double, -3.0_c_double, o1, status)
  call bad("compression_power")
  call compression_power_mass(5000.0_c_double, 0.0_c_double, 2.0_c_double, o1, status)
  call bad("compression_power_mass")
  inp%p2 = inp%p1
  call pipeline_flow(0_c_int32_t, inp, o1, status, detail)
  call check(error_kind(status) == rm_invalid_input .and. error_field(detail) == "p2", "pipeline_flow p2")
  call pipeline_flow_all(inp, o8, status)
  call check(error_kind(status) == rm_invalid_input .and. all(ieee_is_nan(o8)), "pipeline_flow_all")
  call pipeline_inlet_pressure(0_c_int32_t, inp, -1.0_c_double, o1, status)
  call bad("pipeline_inlet_pressure")
  call pipeline_outlet_pressure(0_c_int32_t, inp, -1.0_c_double, o1, status)
  call bad("pipeline_outlet_pressure")
  call pipeline_length(0_c_int32_t, inp, -1.0_c_double, o1, status)
  call bad("pipeline_length")
  call pipeline_diameter(0_c_int32_t, inp, -1.0_c_double, o1, status)
  call bad("pipeline_diameter")
  call nozzle_choked_flow_parameter(1.4_c_float, s1, status)
  call check(status == rm_ok, "single")
  call nozzle_thrust_coefficient(2.0_c_float, 0.05_c_float, 1.4_c_float, s1, status)
  call check(status == rm_ok .and. s1 > 0.0_c_float, "thrust coefficient single")
  call nozzle_discharge_mass_flow(0.001_c_float, 1.0e6_c_float, 300.0_c_float, 5.0e5_c_float, 1.4_c_float, &
    287.0_c_float, 0.9_c_float, s2, status)
  call check(status == rm_ok, "discharge single")
  call nozzle_pressure_ratios(2.0_c_float, 1.4_c_float, s3, status)
  call check(status == rm_ok, "ratios single")

  call coverage("../capi/include/ricemath_fluid_compressible_nozzle_pipeline.h", &
    "src/ricemath_fluid_compressible_nozzle_pipeline.f90")

  if (failures > 0) then
    print *, "nozzle_pipeline: failures:", failures
    error stop 1
  end if
  print *, "nozzle_pipeline: ok"

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print *, "FAIL: ", what
    end if
  end subroutine

  subroutine near(got, want, tol, what)
    real(c_double), intent(in) :: got, want, tol
    character(len=*), intent(in) :: what
    call check(abs(got - want) <= tol * abs(want), what)
  end subroutine

  ! the status is an invalid-input error and out is NaN
  subroutine bad(what)
    character(len=*), intent(in) :: what
    call check(error_kind(status) == rm_invalid_input .and. ieee_is_nan(o1), "invalid input: " // what)
  end subroutine

  ! numbers of a line like "    [500_000.0, 116.1, ...],"
  subroutine parse_row(text, values, count)
    character(len=*), intent(in) :: text
    integer, intent(in) :: count
    real(c_double), intent(out) :: values(count)
    character(len=1024) :: work
    integer :: k, a, b, qq
    work = text
    a = index(work, "[") + 1
    b = index(work, "]") - 1
    work = work(a:b)
    qq = 0
    do k = 1, len_trim(work)
      if (work(k:k) /= " " .and. work(k:k) /= "_") then
        qq = qq + 1
        work(qq:qq) = work(k:k)
      end if
    end do
    work(qq + 1:) = ""
    read (work, *) values
  end subroutine

  ! the number of a line "pub(crate) const NAME: f64 = 1.5;" of refs_compression.rs
  real(c_double) function const_of(key)
    character(len=*), intent(in) :: key
    character(len=1024) :: text
    integer :: u, ios, a, b, k, qq
    const_of = 0.0_c_double
    open (newunit=u, file="../tests/pipeline/refs_compression.rs", status="old", action="read")
    do
      read (u, "(a)", iostat=ios) text
      if (ios /= 0) exit
      if (index(text, key) > 0) then
        a = index(text, "=") + 1
        b = index(text, ";") - 1
        text = text(a:b)
        qq = 0
        do k = 1, len_trim(text)
          if (text(k:k) /= " " .and. text(k:k) /= "_") then
            qq = qq + 1
            text(qq:qq) = text(k:k)
          end if
        end do
        text(qq + 1:) = ""
        read (text, *) const_of
        exit
      end if
    end do
    close (u)
    call check(abs(const_of) > 0.0_c_double, "constant " // key)
  end function

  ! every double function of the header is public in the module source
  subroutine coverage(header, module_file)
    character(len=*), intent(in) :: header, module_file
    character(len=512) :: hline
    character(len=64) :: name
    character(len=8192) :: text
    integer :: u, ios, pos, qq, n, listed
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
      qq = index(hline, "(")
      if (qq < 17) cycle
      name = hline(17:qq - 1)
      if (len_trim(name) > 4) then
        if (name(len_trim(name) - 3:len_trim(name)) == "_f32") cycle
      end if
      listed = listed + 1
      call check(index(text, ":: " // trim(name) // " ") > 0, "not in the Fortran module: " // trim(name))
    end do
    close (u)
    call check(listed >= 29, "the header lists the nozzle and pipeline functions")
  end subroutine

end program nozzle_pipeline

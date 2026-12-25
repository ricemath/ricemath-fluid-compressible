! Replays the X28 functions against ../tests/data/plain_api.txt (exact result bits of the Rust
! crate), gives an invalid input to each kind of function, and checks that every X28 function
! of the C header is public in src/ricemath_fluid_compressible_x28.f90. Run from the fortran/ folder.
program x28
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use, intrinsic :: iso_fortran_env, only: int64
  use ricemath_fluid_compressible
  use ricemath_fluid_compressible_x28
  implicit none
  integer :: failures, i
  real(c_double) :: g(3), m(3), b(3), t(3)
  real(c_double) :: o1, o2(2), o3(3), o6(6)
  real(c_float) :: s1, s2(2), s3(3), s6(6)
  integer(c_int32_t) :: status
  integer(c_int32_t), parameter :: br(3) = [rm_weak, rm_strong, rm_weak]
  integer(c_int32_t), parameter :: br2(3) = [rm_weak, rm_strong, rm_weak]
  real(c_double) :: theta(3), beta(3), thv, tt(3), tk(3), mv(3)
  type(error_detail) :: detail

  failures = 0
  g = [1.3_c_double, 1.4_c_double, 1.6_c_double]
  m = [2.0_c_double, 2.5_c_double, 3.0_c_double]
  b = [0.7_c_double, 0.8_c_double, 0.9_c_double]
  theta = [0.15_c_double, 0.2_c_double, 0.25_c_double]
  beta = [0.6_c_double, 0.55_c_double, 0.5_c_double]
  thv = 3055.0_c_double
  tk = [500.0_c_double, 800.0_c_double, 1000.0_c_double]
  tt = 2000.0_c_double
  mv = m

  do i = 1, 3
    call conical_shock_flow_taylor_maccoll(g(i), m(i), b(i), o3, status)
    call conical_shock_flow_taylor_maccoll(real(g(i), c_float), real(m(i), c_float), real(b(i), c_float), s3, status)
    call replay("conical_shock_flow_taylor_maccoll", i, o3, s3)
    call conical_shock_max_cone_angle_taylor_maccoll(g(i), m(i), o1, status)
    call conical_shock_max_cone_angle_taylor_maccoll(real(g(i), c_float), real(m(i), c_float), s1, status)
    call replay("conical_shock_max_cone_angle_taylor_maccoll", i, [o1], [s1])
    call conical_shock_wave_angle_taylor_maccoll(g(i), m(i), theta(i), br(i), o1, status)
    call conical_shock_wave_angle_taylor_maccoll(real(g(i), c_float), real(m(i), c_float), real(theta(i), c_float), &
      br(i), s1, status)
    call replay("conical_shock_wave_angle_taylor_maccoll", i, [o1], [s1])
    call shock_polar_velocity(g(i), m(i), b(i), o2, status)
    call shock_polar_velocity(real(g(i), c_float), real(m(i), c_float), real(b(i), c_float), s2, status)
    call replay("shock_polar_velocity", i, o2, s2)
    call shock_polar_pressure(g(i), m(i), b(i), o2, status)
    call shock_polar_pressure(real(g(i), c_float), real(m(i), c_float), real(b(i), c_float), s2, status)
    call replay("shock_polar_pressure", i, o2, s2)
    call oblique_shock_regular_reflection(g(i), m(i), beta(i), br2(i), o6, status)
    call oblique_shock_regular_reflection(real(g(i), c_float), real(m(i), c_float), real(beta(i), c_float), &
      br2(i), s6, status)
    call replay("oblique_shock_regular_reflection", i, o6, s6)
    call end_wall_reflected_shock_pressure_ratio(g(i), m(i), o1, status)
    call end_wall_reflected_shock_pressure_ratio(real(g(i), c_float), real(m(i), c_float), s1, status)
    call replay("end_wall_reflected_shock_pressure_ratio", i, [o1], [s1])
    call vibrational_gamma(g(i), thv, tk(i), o1, status)
    call vibrational_gamma(real(g(i), c_float), real(thv, c_float), real(tk(i), c_float), s1, status)
    call replay("vibrational_gamma", i, [o1], [s1])
    call vibrational_isentropic_mach(g(i), thv, tt(i), tk(i), o1, status)
    call vibrational_isentropic_mach(real(g(i), c_float), real(thv, c_float), real(tt(i), c_float), &
      real(tk(i), c_float), s1, status)
    call replay("vibrational_isentropic_mach", i, [o1], [s1])
    call vibrational_isentropic_pressure_ratio(g(i), thv, tt(i), tk(i), o1, status)
    call vibrational_isentropic_pressure_ratio(real(g(i), c_float), real(thv, c_float), real(tt(i), c_float), &
      real(tk(i), c_float), s1, status)
    call replay("vibrational_isentropic_pressure_ratio", i, [o1], [s1])
    call vibrational_normal_shock(g(i), thv, mv(i), tk(i), o3, status)
    call vibrational_normal_shock(real(g(i), c_float), real(thv, c_float), real(mv(i), c_float), &
      real(tk(i), c_float), s3, status)
    call replay("vibrational_normal_shock", i, o3, s3)
  end do

  ! an invalid input gives a status, names the input and gives NaN
  call shock_polar_pressure(0.5_c_double, 2.0_c_double, 0.7_c_double, o2, status, detail)
  call check(error_kind(status) == rm_invalid_input .and. error_field(detail) == "gamma", "bad gamma")
  call check(all(ieee_is_nan(o2)), "out is NaN")
  call end_wall_reflected_shock_pressure_ratio(1.4_c_float, 0.5_c_float, s1, status, detail)
  call check(error_kind(status) == rm_invalid_input, "subsonic end wall")
  call oblique_shock_regular_reflection(1.4_c_double, 2.0_c_double, 0.6_c_double, 7_c_int32_t, o6, status, detail)
  call check(error_kind(status) == rm_invalid_input .and. error_field(detail) == "branch", "bad branch")
  call vibrational_normal_shock(1.4_c_double, -1.0_c_double, 2.0_c_double, 500.0_c_double, o3, status)
  call check(status /= rm_ok, "bad theta_v")

  call coverage("../capi/include/ricemath_fluid_compressible_x28.h", &
    "src/ricemath_fluid_compressible_x28.f90")

  if (failures > 0) then
    print *, "x28: failures:", failures
    error stop 1
  end if
  print *, "x28: ok"

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print *, "FAIL: ", what
    end if
  end subroutine

  ! one decimal text of an unsigned 64-bit number to its bit pattern
  function bits_of(text) result(bits)
    character(len=*), intent(in) :: text
    integer(int64) :: bits
    integer(int64) :: hi, lo
    integer :: k
    hi = 0
    lo = 0
    do k = 1, len_trim(text)
      lo = lo * 10_int64 + int(iachar(text(k:k)) - iachar("0"), int64)
      hi = hi * 10_int64 + lo / 4294967296_int64
      lo = mod(lo, 4294967296_int64)
    end do
    bits = ior(shiftl(hi, 32), lo)
  end function

  ! compare the double and the single results of point i with the line of the data file
  subroutine replay(name, point, d, s)
    character(len=*), intent(in) :: name
    integer, intent(in) :: point
    real(c_double), intent(in) :: d(:)
    real(c_float), intent(in) :: s(:)
    character(len=64) :: item
    integer :: kind_index, k
    do kind_index = 1, 2
      call find_row(name, point, kind_index == 2, k, item)
      call check(k == size(d), trim(name) // ": row has the number of results")
    end do
    call compare(name, point, .false., d, s)
    call compare(name, point, .true., d, s)
  end subroutine

  subroutine find_row(name, point, single, count, first)
    character(len=*), intent(in) :: name
    integer, intent(in) :: point
    logical, intent(in) :: single
    integer, intent(out) :: count
    character(len=*), intent(out) :: first
    character(len=1024) :: line
    character(len=128) :: key
    integer :: unit, io, tab, p
    write (key, "(a,i0)") "bits:" // name // merge(":f32:", ":f64:", single), point - 1
    count = 0
    first = ""
    open (newunit=unit, file="../tests/data/plain_api.txt", status="old", action="read")
    do
      read (unit, "(a)", iostat=io) line
      if (io /= 0) exit
      tab = index(line, achar(9))
      if (tab == 0) cycle
      if (line(1:tab - 1) == trim(key)) then
        first = line(tab + 1:)
        count = 1
        do p = tab + 1, len_trim(line)
          if (line(p:p) == ",") count = count + 1
        end do
        exit
      end if
    end do
    close (unit)
  end subroutine

  subroutine compare(name, point, single, d, s)
    character(len=*), intent(in) :: name
    integer, intent(in) :: point
    logical, intent(in) :: single
    real(c_double), intent(in) :: d(:)
    real(c_float), intent(in) :: s(:)
    character(len=1024) :: row
    integer :: n, k, start, stop_at
    integer(int64) :: want, got
    call find_row(name, point, single, n, row)
    start = 1
    do k = 1, n
      stop_at = index(row(start:), ",")
      stop_at = merge(start + stop_at - 2, len_trim(row), stop_at > 0)
      want = bits_of(row(start:stop_at))
      if (single) then
        got = iand(int(transfer(s(k), 0_c_int32_t), int64), 4294967295_int64)
      else
        got = transfer(d(k), 0_int64)
      end if
      call check(got == want, trim(name) // ": bits of result")
      start = stop_at + 2
    end do
  end subroutine

  ! every double function of the header is public in the module source
  subroutine coverage(header, module_file)
    character(len=*), intent(in) :: header, module_file
    character(len=512) :: line
    character(len=64) :: name
    character(len=200000) :: text
    integer :: unit, io, p, q, n, listed
    ! the module source in one string
    text = ""
    n = 1
    open (newunit=unit, file=module_file, status="old", action="read")
    do
      read (unit, "(a)", iostat=io) line
      if (io /= 0) exit
      if (index(line, "  public :: ") == 1) then
        text(n:) = trim(line) // " "
        n = n + len_trim(line) + 1
      end if
    end do
    close (unit)
    listed = 0
    open (newunit=unit, file=header, status="old", action="read")
    do
      read (unit, "(a)", iostat=io) line
      if (io /= 0) exit
      p = index(line, "int32_t rm_comp_")
      if (p /= 1) cycle
      q = index(line, "(")
      if (index(line(1:q), "##") > 0 .or. q < 17) cycle
      name = line(17:q - 1)
      if (len_trim(name) > 4) then
        if (name(len_trim(name) - 3:len_trim(name)) == "_f32") cycle
      end if
      listed = listed + 1
      call check(index(text, ":: " // trim(name) // " ") > 0, "not in the Fortran module: " // trim(name))
    end do
    close (unit)
    call check(listed >= 11, "the header lists the X28 functions")
  end subroutine

end program x28

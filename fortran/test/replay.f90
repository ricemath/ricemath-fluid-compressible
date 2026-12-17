! Replays tests/fixtures/values.tsv and values_f32.tsv of the repository.
! Run from the fortran/ folder. Route O: |y - o| <= k * eps * scale.
program replay
  use calls
  use ricemath_fluid_compressible
  implicit none
  integer :: failures
  character(len=43) :: names(function_count)

  failures = 0
  call function_names(names)
  call replay_file("../tests/fixtures/values.tsv", .false.)
  call replay_file("../tests/fixtures/values_f32.tsv", .true.)
  if (failures > 0) then
    print *, "replay: failures:", failures
    error stop 1
  end if
  print *, "replay: ok"

contains

  subroutine replay_file(path, single)
    character(len=*), intent(in) :: path
    logical, intent(in) :: single
    character(len=2048) :: line
    character(len=128) :: cell(12)
    integer :: unit, io, rows, i, n
    integer :: seen(function_count)
    logical :: header

    seen = 0
    rows = 0
    header = .true.
    open (newunit=unit, file=path, status="old", action="read")
    do
      read (unit, "(a)", iostat=io) line
      if (io /= 0) exit
      if (line(1:1) == "#") cycle
      if (header) then
        header = .false.
        cycle
      end if
      call split(line, cell)
      do i = 1, function_count
        if (cell(1) == names(i)) seen(i) = seen(i) + 1
      end do
      rows = rows + 1
      call check_row(cell, single)
    end do
    close (unit)
    do n = 1, function_count
      if (seen(n) == 0) call fail("no rows of " // trim(names(n)), path)
    end do
    print *, path, " rows:", rows
  end subroutine

  subroutine split(line, cell)
    character(len=*), intent(in) :: line
    character(len=*), intent(out) :: cell(:)
    integer :: i, start, stop_at

    start = 1
    do i = 1, size(cell)
      stop_at = index(line(start:), achar(9))
      if (stop_at == 0) then
        cell(i) = line(start:)
        start = len(line)
      else
        cell(i) = line(start:start + stop_at - 2)
        start = start + stop_at
      end if
    end do
  end subroutine

  ! Cells: function gamma branch a1 a2 error o o_dec scale k x mono.
  subroutine check_row(cell, single)
    character(len=*), intent(in) :: cell(:)
    logical, intent(in) :: single
    real(c_double) :: x(3), o, y, scale, k, eps
    real(c_float) :: xs(3), ys
    integer(c_int32_t) :: branch, status
    type(error_detail) :: detail
    character(len=256) :: row
    integer :: i, n, columns(3)

    row = trim(cell(1)) // " gamma=" // trim(cell(2)) // " " // trim(cell(3)) // &
      " a1=" // trim(cell(4)) // " a2=" // trim(cell(5))
    columns = [2, 4, 5]
    x = 0
    n = 0
    do i = 1, 3
      if (cell(columns(i)) == "-") cycle
      n = n + 1
      read (cell(columns(i)), *) x(n)
    end do
    branch = 0
    if (cell(3) == "supersonic" .or. cell(3) == "strong") branch = 1

    if (single) then
      xs = real(x, c_float)
      call call_r32(trim(cell(1)), xs, branch, ys, status, detail)
      y = real(ys, c_double)
      eps = real(epsilon(ys), c_double)
    else
      call call_r64(trim(cell(1)), x, branch, y, status, detail)
      eps = epsilon(y)
    end if

    if (cell(6) == "NoValue") then
      if (error_kind(status) /= rm_no_value) call fail("expected NoValue", row)
    else if (cell(6)(1:13) == "InvalidInput:") then
      if (error_kind(status) /= rm_invalid_input) then
        call fail("expected InvalidInput", row)
      else if (error_field(detail) /= trim(cell(6)(14:))) then
        call fail("wrong input name " // error_field(detail), row)
      end if
    else if (status /= rm_ok) then
      call fail("unexpected " // error_kind_name(status), row)
    else
      read (cell(7), *) o
      read (cell(9), *) scale
      read (cell(10), *) k
      if (.not. abs(y - o) <= k * eps * scale) call fail("outside the bound", row)
    end if
  end subroutine

  subroutine fail(what, where_at)
    character(len=*), intent(in) :: what, where_at

    failures = failures + 1
    if (failures <= 20) print *, what, ": ", trim(where_at)
  end subroutine
end program

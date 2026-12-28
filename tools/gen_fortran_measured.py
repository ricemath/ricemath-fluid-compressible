"""Add the measured generic interfaces to fortran/src/ricemath_fluid_compressible.f90.

Reads capi/include/ricemath_fluid_compressible_uncertain_calls.h (double calls only) and
writes two marked regions into the module: a specification part before `contains` and the
procedures before `end module`. Run again to refresh; the regions are replaced. Standard
library only.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_fluid_compressible_uncertain_calls.h"
MODULE = ROOT / "fortran/src/ricemath_fluid_compressible.f90"
SPEC_BEGIN = "  ! BEGIN GENERATED MEASURED SPEC (tools/gen_fortran_measured.py)"
SPEC_END = "  ! END GENERATED MEASURED SPEC"
PROC_BEGIN = "  ! BEGIN GENERATED MEASURED PROCEDURES (tools/gen_fortran_measured.py)"
PROC_END = "  ! END GENERATED MEASURED PROCEDURES"


def parse() -> list[tuple[str, list[str], str | None]]:
    """Return parse."""
    funcs = []
    for m in re.finditer(r"int32_t rm_comp_(\w+)_u\(([^)]*)\);", HEADER.read_text()):
        name, args = m.group(1), m.group(2)
        if name.endswith("_f32"):
            continue
        reals, code = [], None
        for a in (x.strip() for x in args.split(",")):
            if a.startswith("rm_measured "):
                reals.append(a.split()[1])
            elif a.startswith("int32_t "):
                code = a.split()[1]
        funcs.append((name, reals, code))
    return funcs


def strip(text: str, begin: str, end: str) -> str:
    """Return strip."""
    out, skip = [], False
    for line in text.split("\n"):
        if line == begin:
            skip = True
        if not skip:
            out.append(line)
        if line == end:
            skip = False
    return "\n".join(out)


def _lines(text: str) -> list[str]:
    """Return  lines."""
    return text.split("\n")


def spec(funcs: list[tuple[str, list[str], str | None]]) -> str:
    """Return spec."""
    s = [SPEC_BEGIN]
    s += _lines("""  public :: measured, measured_result, note_text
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
  ! input that the note names (0 for none). note_message is the note text, with the
  ! input name added; empty for no note. gradient holds d(output)/d(input) in plain order.
  type :: measured_result
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    integer(c_int32_t) :: note = 0
    integer(c_int32_t) :: note_kind = 0
    integer(c_int32_t) :: note_input = 0
    character(len=:), allocatable :: note_message
    real(c_double), allocatable :: gradient(:)
  end type

  type, bind(c) :: c_measured_out
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    integer(c_int32_t) :: note = 0
  end type
""")
    for name, _, _ in funcs:
        s.append(f"  interface {name}")
        s.append(f"    module procedure {name}_measured")
        s.append(f"  end interface {name}")
    s.append("  interface")
    s.append(
        "    function c_note_text(note) bind(c, "
        'name="rm_fluid_compressible_note_text") result(text)'
    )
    s.append("      import")
    s.append("      integer(c_int32_t), value :: note")
    s.append("      type(c_ptr) :: text")
    s.append("    end function")
    for name, _reals, code in funcs:
        s.append(f"    function c_{name}_prop(values, std_devs, correlation, &")
        if code:
            s.append(f"        {code}, &")
        s.append("        out, out_grad, detail) &")
        s.append(f'        bind(c, name="rm_comp_{name}_propagate") result(code)')
        s.append("      import")
        s.append("      real(c_double), intent(in) :: values(*), std_devs(*)")
        s.append("      type(c_ptr), value :: correlation")
        if code:
            s.append(f"      integer(c_int32_t), value :: {code}")
        s.append("      type(c_measured_out), intent(inout) :: out")
        s.append("      real(c_double), intent(inout) :: out_grad(*)")
        s.append("      type(error_detail), intent(inout), optional :: detail")
        s.append("      integer(c_int32_t) :: code")
        s.append("    end function")
    s.append("  end interface")
    s.append(SPEC_END)
    return "\n".join(s)


def procs(funcs: list[tuple[str, list[str], str | None]]) -> str:
    """Return procs."""
    s = [PROC_BEGIN]
    s += _lines("""  ! The text of a note (the note component of a measured_result).
  function note_text(note) result(text)
    integer(c_int32_t), intent(in) :: note
    character(len=:), allocatable :: text
    text = from_c(c_note_text(note))
  end function
""")
    s += _lines(
        "  ! Copy the C output into a measured_result; names is "
        "the comma list of input names.\n  subroutine "
        "fill_result(res, g, names, out)\n    "
        "type(c_measured_out), intent(in) :: res\n    "
        "real(c_double), intent(in) :: g(:)\n    "
        "character(len=*), intent(in) :: names\n    "
        "type(measured_result), intent(inout) :: out\n    "
        "integer :: i, first\n\n    out%value = res%value\n    "
        "out%std_dev = res%std_dev\n    out%note = res%note\n    "
        "out%note_kind = iand(res%note, 255_c_int32_t)\n    "
        "out%note_input = res%note / 256_c_int32_t\n    "
        'out%gradient = g\n    out%note_message = ""\n    if '
        "(res%note == 0) return\n    out%note_message = "
        "note_text(res%note)\n    first = 1\n    do i = 1, "
        "out%note_input\n      if (i == out%note_input) then\n    "
        '    out%note_message = out%note_message // " (input " '
        '// names(first:first + index(names(first:) // ",", '
        '",") - 2) // ")"\n      end if\n      first = first + '
        'index(names(first:), ",")\n    end do\n  end subroutine\n'
    )
    for name, reals, code in funcs:
        n = len(reals)
        args = ", ".join(reals + ([code] if code else []))
        s.append(f"  subroutine {name}_measured({args}, &")
        s.append("      out, status, detail, correlation)")
        s.append(f"    type(measured), intent(in) :: {', '.join(reals)}")
        if code:
            s.append(f"    integer(c_int32_t), intent(in) :: {code}")
        s.append("    type(measured_result), intent(out) :: out")
        s.append("    integer(c_int32_t), intent(out) :: status")
        s.append("    type(error_detail), intent(out), optional :: detail")
        s.append("    real(c_double), intent(in), optional :: correlation(:, :)")
        s.append(f"    real(c_double), target :: v({n}), u({n}), cm({n * n})")
        s.append(f"    real(c_double) :: g({n})")
        s.append("    type(c_measured_out) :: res")
        s.append("    type(c_ptr) :: cp")
        s.append("")
        s.append("    out%value = ieee_value(out%value, ieee_quiet_nan)")
        s.append("    out%std_dev = out%value")
        s.append(f"    allocate (out%gradient({n}))")
        s.append("    out%gradient = out%value")
        s.append('    out%note_message = ""')
        s.append("    v = [" + ", ".join(f"{r}%value" for r in reals) + "]")
        s.append("    u = [" + ", ".join(f"{r}%std_dev" for r in reals) + "]")
        s.append("    cp = c_null_ptr")
        s.append("    if (present(correlation)) then")
        s.append(f"      if (size(correlation, 1) /= {n} .or. size(correlation, 2) /= {n}) then")
        s.append("        status = rm_bad_correlation")
        s.append("        return")
        s.append("      end if")
        s.append("      cm = reshape(transpose(correlation), [size(cm)])")
        s.append("      cp = c_loc(cm)")
        s.append("    end if")
        call = f"    status = c_{name}_prop(v, u, cp, &"
        s.append(call)
        if code:
            s.append(f"      {code}, &")
        s.append("      res, g, detail)")
        s.append("    if (status == rm_ok) then")
        s.append(f'      call fill_result(res, g, "{",".join(reals)}", out)')
        s.append("    end if")
        s.append("  end subroutine")
    s.append(PROC_END)
    return "\n".join(s)


def main() -> None:
    """Run the generator or checker."""
    funcs = parse()
    text = strip(strip(MODULE.read_text(), SPEC_BEGIN, SPEC_END), PROC_BEGIN, PROC_END)
    lines: list[str] = _lines(text)
    ci = lines.index("contains")
    lines.insert(ci, spec(funcs))
    ei = max(i for i, line in enumerate(lines) if line.startswith("end module"))
    lines.insert(ei, procs(funcs))
    MODULE.write_text("\n".join(lines))
    print(f"{len(funcs)} measured generics")


if __name__ == "__main__":
    sys.exit(main())

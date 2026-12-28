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


def spec(funcs: list[tuple[str, list[str], str | None]]) -> str:
    """Return spec."""
    s = [SPEC_BEGIN]
    s += [
        "  public :: measured, measured_result, note_text",
        "  integer(c_int32_t), parameter, public :: rm_bad_std_dev = 7",
        "  integer(c_int32_t), parameter, public :: rm_bad_correlation = 8",
        "  integer(c_int32_t), parameter, public :: rm_unavailable = 9",
        "  integer(c_int32_t), parameter, public :: rm_note_near_limit = 1",
        "  integer(c_int32_t), parameter, public :: rm_note_unavailable = 2",
        "",
        "  ! One measured input: a value and its standard deviation (0 for an exact input).",
        "  type :: measured",
        "    real(c_double) :: value = 0",
        "    real(c_double) :: std_dev = 0",
        "  end type",
        "",
        "  ! One measured output. note is the packed C note (0 for none); note_kind is",
        "  ! rm_note_near_limit or rm_note_unavailable; note_input is the 1-based position of the",
        "  ! input that the note names (0 for none). note_message is the note text, with the",
        (
            "  ! input name added; empty for no note. gradient holds"
            " d(output)/d(input) in plain order."
        ),
        "  type :: measured_result",
        "    real(c_double) :: value = 0",
        "    real(c_double) :: std_dev = 0",
        "    integer(c_int32_t) :: note = 0",
        "    integer(c_int32_t) :: note_kind = 0",
        "    integer(c_int32_t) :: note_input = 0",
        "    character(len=:), allocatable :: note_message",
        "    real(c_double), allocatable :: gradient(:)",
        "  end type",
        "",
        "  type, bind(c) :: c_measured_out",
        "    real(c_double) :: value = 0",
        "    real(c_double) :: std_dev = 0",
        "    integer(c_int32_t) :: note = 0",
        "  end type",
        "",
    ]
    for name, _, _ in funcs:
        s.extend(
            (
                f"  interface {name}",
                f"    module procedure {name}_measured",
                f"  end interface {name}",
            )
        )
    s.extend(
        (
            "  interface",
            (
                "    function c_note_text(note) bind(c, "
                'name="rm_fluid_compressible_note_text") result(text)'
            ),
            "      import",
            "      integer(c_int32_t), value :: note",
            "      type(c_ptr) :: text",
            "    end function",
        )
    )
    for name, _reals, code in funcs:
        s.append(f"    function c_{name}_prop(values, std_devs, correlation, &")
        if code:
            s.append(f"        {code}, &")
        s.extend(
            (
                "        out, out_grad, detail) &",
                f'        bind(c, name="rm_comp_{name}_propagate") result(code)',
                "      import",
                "      real(c_double), intent(in) :: values(*), std_devs(*)",
                "      type(c_ptr), value :: correlation",
            )
        )
        if code:
            s.append(f"      integer(c_int32_t), value :: {code}")
        s.extend(
            (
                "      type(c_measured_out), intent(inout) :: out",
                "      real(c_double), intent(inout) :: out_grad(*)",
                "      type(error_detail), intent(inout), optional :: detail",
                "      integer(c_int32_t) :: code",
                "    end function",
            )
        )
    s.extend(
        (
            "  end interface",
            SPEC_END,
        )
    )
    return "\n".join(s)


def procs(funcs: list[tuple[str, list[str], str | None]]) -> str:
    """Return procs."""
    s = [PROC_BEGIN]
    s += [
        "  ! The text of a note (the note component of a measured_result).",
        "  function note_text(note) result(text)",
        "    integer(c_int32_t), intent(in) :: note",
        "    character(len=:), allocatable :: text",
        "    text = from_c(c_note_text(note))",
        "  end function",
        "",
    ]
    s += [
        "  ! Copy the C output into a measured_result; names is the comma list of input names.",
        "  subroutine fill_result(res, g, names, out)",
        "    type(c_measured_out), intent(in) :: res",
        "    real(c_double), intent(in) :: g(:)",
        "    character(len=*), intent(in) :: names",
        "    type(measured_result), intent(inout) :: out",
        "    integer :: i, first",
        "",
        "    out%value = res%value",
        "    out%std_dev = res%std_dev",
        "    out%note = res%note",
        "    out%note_kind = iand(res%note, 255_c_int32_t)",
        "    out%note_input = res%note / 256_c_int32_t",
        "    out%gradient = g",
        '    out%note_message = ""',
        "    if (res%note == 0) return",
        "    out%note_message = note_text(res%note)",
        "    first = 1",
        "    do i = 1, out%note_input",
        "      if (i == out%note_input) then",
        (
            '        out%note_message = out%note_message // " (input'
            ' " // names(first:first + index(names(first:) // ",", "'
            ',") - 2) // ")"'
        ),
        "      end if",
        '      first = first + index(names(first:), ",")',
        "    end do",
        "  end subroutine",
        "",
    ]
    for name, reals, code in funcs:
        n = len(reals)
        args = ", ".join(reals + ([code] if code else []))
        s.extend(
            (
                f"  subroutine {name}_measured({args}, &",
                "      out, status, detail, correlation)",
                f"    type(measured), intent(in) :: {', '.join(reals)}",
            )
        )
        if code:
            s.append(f"    integer(c_int32_t), intent(in) :: {code}")
        s.extend(
            (
                "    type(measured_result), intent(out) :: out",
                "    integer(c_int32_t), intent(out) :: status",
                "    type(error_detail), intent(out), optional :: detail",
                "    real(c_double), intent(in), optional :: correlation(:, :)",
                f"    real(c_double), target :: v({n}), u({n}), cm({n * n})",
                f"    real(c_double) :: g({n})",
                "    type(c_measured_out) :: res",
                "    type(c_ptr) :: cp",
                "",
                "    out%value = ieee_value(out%value, ieee_quiet_nan)",
                "    out%std_dev = out%value",
                f"    allocate (out%gradient({n}))",
                "    out%gradient = out%value",
                '    out%note_message = ""',
                "    v = [" + ", ".join(f"{r}%value" for r in reals) + "]",
                "    u = [" + ", ".join(f"{r}%std_dev" for r in reals) + "]",
                "    cp = c_null_ptr",
                "    if (present(correlation)) then",
                f"      if (size(correlation, 1) /= {n} .or. size(correlation, 2) /= {n}) then",
                "        status = rm_bad_correlation",
                "        return",
                "      end if",
                "      cm = reshape(transpose(correlation), [size(cm)])",
                "      cp = c_loc(cm)",
                "    end if",
            )
        )
        call = f"    status = c_{name}_prop(v, u, cp, &"
        s.append(call)
        if code:
            s.append(f"      {code}, &")
        s.extend(
            (
                "      res, g, detail)",
                "    if (status == rm_ok) then",
                f'      call fill_result(res, g, "{",".join(reals)}", out)',
                "    end if",
                "  end subroutine",
            )
        )
    s.append(PROC_END)
    return "\n".join(s)


def main() -> None:
    """Run the generator or checker."""
    funcs = parse()
    lines = strip(
        strip(MODULE.read_text(), SPEC_BEGIN, SPEC_END), PROC_BEGIN, PROC_END
    ).split("\n")
    ci = lines.index("contains")
    lines.insert(ci, spec(funcs))
    ei = max(i for i, line in enumerate(lines) if line.startswith("end module"))
    lines.insert(ei, procs(funcs))
    MODULE.write_text("\n".join(lines))
    print(f"{len(funcs)} measured generics")


if __name__ == "__main__":
    sys.exit(main())

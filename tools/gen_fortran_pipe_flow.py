"""Write the pipe flow Fortran module from the pipe flow C header.

Output: fortran/src/ricemath_fluid_compressible_pipe_flow.f90.
Input: capi/include/ricemath_fluid_compressible_pipe_flow.h.

Run from anywhere: python3 tools/gen_fortran_pipe_flow.py   (standard library only)
Each subroutine takes its inputs, then out (a scalar, or an array when the C function gives
several numbers), status and an optional detail, like the subroutines of the main module.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_fortran_x28 as x28  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
# Count of numbers that the C function writes to out.
COUNT = {
    "isothermal_choke_pressure_ratio": 1,
    "isothermal_mass_flux": 3,
    "isothermal_outlet_pressure": 1,
    "isothermal_inlet_pressure": 1,
    "adiabatic_mass_flux": 6,
    "volumetric_flow_at_reference": 1,
}
KIND = {"double": "real(c_double)", "float": "real(c_float)", "int32_t": "integer(c_int32_t)"}


def header_functions() -> list[tuple[str, list[tuple[str, str]]]]:
    """Return the double functions of the pipe flow header (shared parser of the x28 generator)."""
    return x28.header_functions("capi/include/ricemath_fluid_compressible_pipe_flow.h")


declarations = x28.declarations


def wrap(line: str, limit: int = 110) -> str:
    """Break a long code line at commas with Fortran continuation marks (limit is 132)."""
    if line.lstrip().startswith("!"):
        return line
    indent = len(line) - len(line.lstrip()) + 4
    if line.rstrip().endswith("&"):
        return line
    parts = []
    while len(line) > limit and ", " in line[:limit]:
        cut = line.rfind(", ", 0, limit) + 1
        parts.append(line[:cut] + " &")
        line = " " * indent + line[cut + 1 :]
    parts.append(line)
    return "\n".join(parts)


def source() -> str:
    """Return the text of the module."""
    functions = [(n, a) for n, a in header_functions() if not n.endswith("_f32")]
    out = [
        (
            "! Made by tools/gen_fortran_pipe_flow.py from "
            "capi/include/ricemath_fluid_compressible_pipe_flow.h. Do not edit."
        ),
        (
            "! The pipe flow group: isothermal and adiabatic flow in a pipe with friction, "
            "and"
        ),
        (
            "! the volume flow at a reference state. A function with several results gives them in the "
            "array out; the order is"
        ),
        "! the order that the C header names.",
        "module ricemath_fluid_compressible_pipe_flow",
        "  use, intrinsic :: iso_c_binding",
        "  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan",
        "  use ricemath_fluid_compressible, only: error_detail",
        "  implicit none",
        "  private",
        "",
    ]
    out += [f"  public :: {n}" for n, _ in functions]
    out.append("")
    for n, _ in functions:
        out += [
            f"  interface {n}",
            f"    module procedure {n}_r64, {n}_r32",
            f"  end interface {n}",
            "",
        ]
    out += ["  interface"]
    for n, args in functions:
        for real, suffix, cname in (("double", "r64", n), ("float", "r32", n + "_f32")):
            names = ", &\n      ".join([a for _, a in args] + ["out", "detail"])
            out += [
                f"    function c_{n}_{suffix}({names}) &",
                f'        bind(c, name="rm_comp_{cname}") result(code)',
                "      import",
            ]
            out_dim = f"({COUNT[n]})" if COUNT[n] > 1 else ""
            for t, a in args:
                kind = KIND["int32_t" if t == "int32_t" else real]
                out.append(f"      {kind}, value :: {a}")
            out += [
                f"      {KIND[real]}, intent(inout) :: out{out_dim}",
                "      type(error_detail), intent(inout), optional :: detail",
                "      integer(c_int32_t) :: code",
                "    end function",
            ]
    out += ["  end interface", "", "contains", ""]
    for n, args in functions:
        for real, suffix in (("double", "r64"), ("float", "r32")):
            names = ", ".join([a for _, a in args] + ["out", "status", "detail"])
            out += [f"  subroutine {n}_{suffix}({names})"]
            out += [f"    {line}" for line in declarations(args, real, COUNT[n])]
            out += [
                "",
                "    out = ieee_value(out, ieee_quiet_nan)",
                f"    status = c_{n}_{suffix}({', '.join(a for _, a in args)}, out, detail)",
                "  end subroutine",
                "",
            ]
    out.append("end module ricemath_fluid_compressible_pipe_flow")
    return "\n".join(wrap(piece) for line in out for piece in line.split("\n")) + "\n"


if __name__ == "__main__":
    (ROOT / "fortran/src/ricemath_fluid_compressible_pipe_flow.f90").write_text(source())

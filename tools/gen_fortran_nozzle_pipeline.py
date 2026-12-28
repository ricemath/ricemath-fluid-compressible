"""Write the nozzle, compression and pipeline Fortran module from the C header.

Output: fortran/src/ricemath_fluid_compressible_nozzle_pipeline.f90.
Input: capi/include/ricemath_fluid_compressible_nozzle_pipeline.h.

Run from anywhere: python3 tools/gen_fortran_nozzle_pipeline.py   (standard library only)
Each subroutine takes its inputs, then out (a scalar, or an array when the C function gives
several numbers), status and an optional detail, like the subroutines of the main module.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_fortran_pipe_flow as pf

ROOT = Path(__file__).resolve().parents[1]
HEADER = "capi/include/ricemath_fluid_compressible_nozzle_pipeline.h"
# Count of numbers that the C function writes to out (default 1).
COUNT = {
    "nozzle_discharge_mass_flow": 2,
    "nozzle_pressure_ratios": 3,
    "nozzle_shock_location": 4,
    "pipeline_flow_all": 8,
}
KIND = {
    "double": "real(c_double)",
    "float": "real(c_float)",
    "int32_t": "integer(c_int32_t)",
}
STRUCT = {"double": "pipeline_input", "float": "pipeline_input_f32"}
FIELDS = [
    "sg",
    "t_avg",
    "length",
    "diameter",
    "p1",
    "p2",
    "z_avg",
    "efficiency",
    "viscosity",
    "t_std",
    "p_std",
]


def header_functions(
    header: str = HEADER,
) -> list[tuple[str, bool, list[tuple[str, str]]]]:
    """Return (name, is_f32, [(c_type, argument)]) for each function, without out and detail."""
    text = (ROOT / header).read_text()
    pattern = (
        "^int32_t rm_comp_(\\w+)\\((.*), (double|float|int32_t) \\*out, "
        "rm_comp_error_detail \\*detail\\);"
    )
    found = []
    for m in re.finditer(pattern, text, re.MULTILINE):
        args = []
        for a in m[2].split(","):
            t, n = a.strip().replace("const ", "").rsplit(" ", 1)
            args.append(
                (
                    t.strip(" *").strip() + ("*" if n.startswith("*") else ""),
                    n.lstrip("*"),
                )
            )
        found.append((m[1], m[1].endswith("_f32"), args))
    return found


def kind_of(t: str, real: str) -> str:
    """Return the Fortran declaration type of a C type."""
    if t == "int32_t":
        return KIND["int32_t"]
    if t.startswith("rm_comp_pipeline_input"):
        return f"type({STRUCT[real]})"
    return KIND[real]


def out_kind(base: str, real: str) -> str:
    """Return the Fortran type of out."""
    return KIND["int32_t"] if base == "nozzle_regime" else KIND[real]


def source() -> str:
    """Return the text of the module."""
    allf = header_functions()
    functions = [(n, a) for n, f32, a in allf if not f32]
    out = [
        (
            "! Made by tools/gen_fortran_nozzle_pipeline.py from "
            "capi/include/ricemath_fluid_compressible_nozzle_pipeline.h. Do not edit."
        ),
        (
            "! Nozzle flow, compressor work and gas pipeline formulas. A "
            "function with several results gives"
        ),
        (
            "! them in the array out; the order is the order that the C "
            "header names. nozzle_regime gives an"
        ),
        (
            "! integer code (0 subsonic, 1 shock inside, 2 overexpanded, "
            "3 design, 4 underexpanded); out is -1 on an error."
        ),
        (
            "! pipeline_input has the fields of the C struct, in this "
            "order; pipeline_input_f32 is the 32-bit form."
        ),
        "module ricemath_fluid_compressible_nozzle_pipeline",
        "  use, intrinsic :: iso_c_binding",
        "  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan",
        "  use ricemath_fluid_compressible, only: error_detail",
        "  implicit none",
        "  private",
        "",
        "  public :: pipeline_input, pipeline_input_f32",
    ]
    out += [f"  public :: {n}" for n, _ in functions]
    out += ["", "  type, bind(c) :: pipeline_input"]
    out += [f"    real(c_double) :: {f}" for f in FIELDS]
    out += ["  end type", "", "  type, bind(c) :: pipeline_input_f32"]
    out += [f"    real(c_float) :: {f}" for f in FIELDS]
    out += ["  end type", ""]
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
            dim = f"({COUNT[n]})" if n in COUNT else ""
            for t, a in args:
                if t.startswith("rm_comp_pipeline_input"):
                    out.append(f"      type({STRUCT[real]}), intent(in) :: {a}")
                else:
                    out.append(f"      {kind_of(t, real)}, value :: {a}")
            out += [
                f"      {out_kind(n, real)}, intent(inout) :: out{dim}",
                "      type(error_detail), intent(inout), optional :: detail",
                "      integer(c_int32_t) :: code",
                "    end function",
            ]
    out += ["  end interface", "", "contains", ""]
    for n, args in functions:
        for real, suffix in (("double", "r64"), ("float", "r32")):
            names = ", ".join([a for _, a in args] + ["out", "status", "detail"])
            out.append(f"  subroutine {n}_{suffix}({names})")
            out.extend(f"    {kind_of(t, real)}, intent(in) :: {a}" for (t, a) in args)
            dim = f"({COUNT[n]})" if n in COUNT else ""
            out += [
                f"    {out_kind(n, real)}, intent(out) :: out{dim}",
                "    integer(c_int32_t), intent(out) :: status",
                "    type(error_detail), intent(out), optional :: detail",
                "",
            ]
            out.append(
                "    out = -1_c_int32_t"
                if n == "nozzle_regime"
                else "    out = ieee_value(out, ieee_quiet_nan)"
            )
            out += [
                f"    status = c_{n}_{suffix}({', '.join(a for _, a in args)}, out, detail)",
                "  end subroutine",
                "",
            ]
    out.append("end module ricemath_fluid_compressible_nozzle_pipeline")
    return "\n".join(pf.wrap(p) for line in out for p in line.split("\n")) + "\n"


if __name__ == "__main__":
    (ROOT / "fortran/src/ricemath_fluid_compressible_nozzle_pipeline.f90").write_text(
        source()
    )

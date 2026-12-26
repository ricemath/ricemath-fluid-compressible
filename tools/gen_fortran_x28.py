"""Write the X28 Fortran module from the X28 C header.

Output: fortran/src/ricemath_fluid_compressible_x28.f90.
Input: capi/include/ricemath_fluid_compressible_x28.h.

Run from anywhere: python3 tools/gen_fortran_x28.py   (standard library only)
Each subroutine takes its inputs, then out (a scalar, or an array when the C function gives
several numbers), status and an optional detail, like the subroutines of the main module.
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# Count of numbers that the C function writes to out.
COUNT = {
    "conical_shock_flow_taylor_maccoll": 3,
    "conical_shock_max_cone_angle_taylor_maccoll": 1,
    "conical_shock_wave_angle_taylor_maccoll": 1,
    "shock_polar_velocity": 2,
    "shock_polar_pressure": 2,
    "oblique_shock_regular_reflection": 6,
    "end_wall_reflected_shock_pressure_ratio": 1,
    "vibrational_gamma": 1,
    "vibrational_isentropic_mach": 1,
    "vibrational_isentropic_pressure_ratio": 1,
    "vibrational_normal_shock": 3,
}
KIND = {"double": "real(c_double)", "float": "real(c_float)", "int32_t": "integer(c_int32_t)"}


def header_functions(
    header: str = "capi/include/ricemath_fluid_compressible_x28.h",
) -> list[tuple[str, list[tuple[str, str]]]]:
    """Return (name, [(c_type, argument)]) of the double functions, without out and detail."""
    text = (ROOT / header).read_text()
    pattern = (
        r"^int32_t rm_comp_(\w+)\((.*), (?:double|float) \*out, "
        r"rm_comp_error_detail \*detail\);"
    )
    found = []
    for match in re.finditer(pattern, text, re.MULTILINE):
        args = [tuple(a.strip().rsplit(" ", 1)) for a in match[2].split(",")]
        found.append((match[1], args))
    return found


def declarations(args: list[tuple[str, str]], real: str, count: int) -> list[str]:
    """Return the dummy argument declarations of a subroutine."""
    lines = [f"{KIND[t if t == 'int32_t' else real]}, intent(in) :: {a}" for t, a in args]
    shape = f"({count})" if count > 1 else ""
    lines.extend(
        (
            f"{KIND[real]}, intent(out) :: out{shape}",
            "integer(c_int32_t), intent(out) :: status",
            "type(error_detail), intent(out), optional :: detail",
        )
    )
    return lines


def source() -> str:
    """Return the text of the module."""
    functions = [(n, a) for n, a in header_functions() if not n.endswith("_f32")]
    out = [
        (
            "! Made by tools/gen_fortran_x28.py from "
            "capi/include/ricemath_fluid_compressible_x28.h. Do not edit."
        ),
        (
            "! The X28 group: conical shocks, shock polars, regular reflection, "
            "end-wall reflection and"
        ),
        (
            "! the vibrating gas. A function with several results gives them in the "
            "array out; the order is"
        ),
        "! the order that the C header names.",
        "module ricemath_fluid_compressible_x28",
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
    out.append("end module ricemath_fluid_compressible_x28")
    return "\n".join(out) + "\n"


if __name__ == "__main__":
    (ROOT / "fortran/src/ricemath_fluid_compressible_x28.f90").write_text(source())

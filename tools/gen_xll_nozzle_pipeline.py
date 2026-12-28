"""Write the XLL rows of the nozzle, compression and pipeline functions from the two C headers.

Output: excel-xll/src/udf_list_nozzle_pipeline.h (included by excel-xll/src/udf_list.h) and the
table rows of docs/excel-xll.md (inserted once, after the vibrational_normal_shock row).
Input: capi/include/ricemath_fluid_compressible_nozzle_pipeline.h and ..._pipe_flow.h.

Run from anywhere: python3 tools/gen_xll_nozzle_pipeline.py   (standard library only)
Shape text: B number, I regime or formula code, N integer result, M<n> count of results. A
pipeline
function takes the 11 numbers of the input struct, then its flow q if it has one, then the
formula code.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_fortran_nozzle_pipeline as nz

ROOT = Path(__file__).resolve().parents[1]
HEADERS = [
    "capi/include/ricemath_fluid_compressible_nozzle_pipeline.h",
    "capi/include/ricemath_fluid_compressible_pipe_flow.h",
]
COUNT = dict(nz.COUNT)
COUNT.update({"isothermal_mass_flux": 3, "adiabatic_mass_flux": 6})
UNITS = {
    "p0": "Pa",
    "p1": "Pa",
    "p2": "Pa",
    "t0": "K",
    "t1": "K",
    "t": "K",
    "temperature": "K",
    "back_pressure": "Pa",
    "area": "m^2",
    "throat_area": "m^2",
    "r": "J/(kg K)",
    "gas_constant": "J/(kg K)",
    "mdot": "kg/s",
    "mass_flow": "kg/s",
    "mass_flux": "kg/(m^2 s)",
    "length": "m",
    "diameter": "m",
    "loss": "1",
    "friction_factor": "1",
    "gamma": "1",
    "t_avg": "K",
    "t_std": "K",
    "p_std": "Pa",
    "viscosity": "Pa s",
    "sg": "1",
    "q": "m^3/s",
    "reference_pressure": "Pa",
    "reference_temperature": "K",
    "work_per_mol": "J/mol",
    "molar_flow": "mol/s",
    "molar_mass": "kg/mol",
    "thrust_coefficient": "1",
    "characteristic_velocity": "m/s",
    "coefficient": "1",
}
FIELDS = nz.FIELDS


def functions() -> list[tuple[str, list[tuple[str, str]], str]]:
    """Return (name, [(type, argument)], out type) of each double function of both headers."""
    found = []
    for header in HEADERS:
        text = (ROOT / header).read_text()
        pattern = (
            "^int32_t rm_comp_(\\w+)\\((.*), (double|float|int32_t) \\*out, "
            "rm_comp_error_detail \\*detail\\);"
        )
        for m in re.finditer(pattern, text, re.MULTILINE):
            if m[1].endswith("_f32"):
                continue
            args = []
            for a in m[2].split(","):
                t, n = a.strip().replace("const ", "").rsplit(" ", 1)
                args.append((t.strip(" *"), n.lstrip("*")))
            found.append((m[1], args, m[3]))
    return found


def shape_of(name: str, args: list[tuple[str, str]], out: str) -> str:
    """Return the shape text of a function."""
    shape = ""
    formula = False
    for t, _a in args:
        if t.startswith("rm_comp_pipeline_input"):
            shape += "B" * 11
        elif t == "int32_t":
            formula = True
        else:
            shape += "B"
    if formula:
        shape += "I"
    if out == "int32_t":
        shape += "N"
    elif COUNT.get(name, 1) > 1:
        shape += f"M{COUNT[name]}"
    return shape


def arg_text(args: list[tuple[str, str]]) -> str:
    """Return the argument list with units for the page."""
    parts = []
    for t, a in args:
        if t.startswith("rm_comp_pipeline_input"):
            parts += [f"{f} ({UNITS.get(f, '1')})" for f in FIELDS]
        elif t != "int32_t":
            parts.append(f"{a} ({UNITS.get(a, '1')})")
    if any(t == "int32_t" and a == "formula" for t, a in args):
        parts.append("formula (1)")
    return ", ".join(parts)


def main() -> None:
    """Run the generator or checker."""
    rows, table = [], []
    for name, args, out in functions():
        shape = shape_of(name, args, out)
        ident = name.upper()
        help_text = (
            name.replace("_", " ").capitalize() + " (see the page for the unit)."
        )
        rows.append(f'UDF({name}, {ident}, {shape}, "{help_text}")')
        table.append(
            f"| `COMPRESSIBLE.{ident}` | {arg_text(args)} | `rm_comp_{name}` |"
        )
    (ROOT / "excel-xll/src/udf_list_nozzle_pipeline.h").write_text(
        "/* Made by tools/gen_xll_nozzle_pipeline.py from the C headers. Do not edit. */\n"
        + "\n".join(rows)
        + "\n"
    )
    page = ROOT / "docs/excel-xll.md"
    text = page.read_text()
    if "COMPRESSIBLE.NOZZLE_MASS_FLOW`" not in text:
        marker = re.search(
            r"^\| `COMPRESSIBLE\.VIBRATIONAL_NORMAL_SHOCK` .*$", text, re.MULTILINE
        )
        assert marker is not None
        text = text[: marker.end()] + "\n" + "\n".join(table) + text[marker.end() :]
        page.write_text(text)


if __name__ == "__main__":
    main()

"""Write nozzle, compression and pipeline documentation for Fortran, COBOL and the XLL.

Write the page sections of the nozzle, compression and pipeline functions for Fortran, COBOL and
the XLL.

Input: capi/include/ricemath_fluid_compressible_nozzle_pipeline.h, ..._pipe_flow.h,
docs/pages/functions.md
and the built C library (target/release). Output: sections in fortran/README.md, cobol/README.md
and
docs/excel-xll.md (a section that exists is not written again). The words come from
functions.md; the example
results are computed by the C library, never typed.

Run from the repository root after cargo build --release -p ricemath-fluid-compressible-capi:
python3 tools/gen_pages_nozzle_pipeline.py   (standard library only)

"""

import ctypes
import functools
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_xll_nozzle_pipeline as xg

ROOT = Path(__file__).resolve().parents[1]
PAGE_INPUT = [
    0.693,
    277.15,
    160000.0,
    0.34,
    9.0e6,
    2.0e6,
    1.0,
    1.0,
    1.0e-5,
    288.7,
    101325.0,
]
# One example input for each function: the numbers of the call, in the order of the C function.
EXAMPLE = {
    "nozzle_mass_flow_parameter": [2.0, 1.4],
    "nozzle_choked_flow_parameter": [1.4],
    "nozzle_mass_flow": [0.001, 1.0, 1.0e6, 300.0, 1.4, 287.05],
    "nozzle_choked_mass_flow": [0.001, 1.0e6, 300.0, 1.4, 287.05],
    "nozzle_throat_area_for_mass_flow": [2.0, 1.0e6, 300.0, 1.4, 287.05],
    "nozzle_critical_pressure_ratio": [1.4],
    "nozzle_thrust_coefficient": [2.0, 0.05, 1.4],
    "nozzle_thrust": [0.001, 1.0e6, 1.5],
    "nozzle_characteristic_velocity": [3000.0, 1.2, 400.0],
    "nozzle_specific_impulse": [1.5, 1689.0],
    "nozzle_discharge_mass_flow": [0.001, 1.0e6, 300.0, 8.0e5, 1.4, 287.05, 0.9],
    "nozzle_pressure_ratios": [2.0, 1.4],
    "nozzle_shock_location": [2.0, 0.6, 1.4],
    "nozzle_regime": [2.0, 0.6, 1.4],
    "isothermal_work_compression": [1.0e5, 1.0e6, 300.0, 1.0],
    "isentropic_work_compression": [300.0, 1.4, 1.0e5, 1.0e6, 1.0, 0.78],
    "isentropic_t_rise_compression": [286.8, 54050.0, 432400.0, 1.4, 0.78],
    "polytropic_exponent": [1.4, 0.78],
    "polytropic_efficiency_from_exponent": [1.4, 1.5],
    "isentropic_efficiency_from_polytropic": [10.0, 1.4, 0.78],
    "polytropic_efficiency_from_isentropic": [10.0, 1.4, 0.7],
    "compression_power": [5000.0, 3.0],
    "compression_power_mass": [5000.0, 0.016, 2.0],
    "isothermal_choke_pressure_ratio": [40.0],
    "isothermal_mass_flux": [5.0e5, 4.5e5, 300.0, 287.05, 0.02, 100.0, 0.05],
    "isothermal_outlet_pressure": [5.0e5, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05],
    "isothermal_inlet_pressure": [4.5e5, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05],
    "adiabatic_mass_flux": [1.4, 3.0e5, 300.0, 2.5e5, 287.05, 0.5],
    "volumetric_flow_at_reference": [1.0, 287.05, 101325.0, 273.15],
}
RUST_NAME = {
    "nozzle_" + n: n
    for n in [
        "mass_flow_parameter",
        "choked_flow_parameter",
        "choked_mass_flow",
        "throat_area_for_mass_flow",
        "critical_pressure_ratio",
        "thrust_coefficient",
        "thrust",
        "characteristic_velocity",
        "specific_impulse",
        "discharge_mass_flow",
        "mass_flow",
    ]
}


class Input(ctypes.Structure):
    """Represent Input."""

    _fields_ = [(f, ctypes.c_double) for f in xg.FIELDS]


def section_of(text: str, name: str) -> str | None:
    """Return the functions.md section of a function."""
    for n in (name, RUST_NAME.get(name, name)):
        m = re.search(rf"^### {n}\n(.*?)(?=^### |\Z)", text, re.MULTILINE | re.DOTALL)
        if m:
            return m[1]
    return None


def field(section: str | None, key: str, default: str) -> str:
    """Return a bold field of a functions.md section."""
    if section:
        m = re.search(
            rf"^\*\*{key}:\*\*\s*(.*?)(?=\n\n)", section, re.MULTILINE | re.DOTALL
        )
        if m:
            return " ".join(m[1].split())
    return default


def evaluate(
    lib: ctypes.CDLL, name: str, args: list, out_type: str, formula: int | None
) -> list[float]:
    """Call the C function and return its results."""
    fn = getattr(lib, f"rm_comp_{name}")
    count = xg.COUNT.get(name, 1)
    out = (
        (ctypes.c_int32 * 1)() if out_type == "int32_t" else (ctypes.c_double * count)()
    )
    types, values = [], []
    pipeline = name.startswith("pipeline_")
    if pipeline:
        inp = Input(*PAGE_INPUT)
        if name != "pipeline_flow_all":
            types.append(ctypes.c_int32)
            values.append(formula)
        types.append(ctypes.POINTER(Input))
        values.append(ctypes.byref(inp))
        if args:
            types.append(ctypes.c_double)
            values.append(args[0])
    else:
        types = [ctypes.c_double] * len(args)
        values = list(args)
    fn.argtypes = [*types, ctypes.c_void_p, ctypes.c_void_p]
    fn.restype = ctypes.c_int32
    status = fn(*values, ctypes.cast(out, ctypes.c_void_p), None)
    assert status == 0, (name, status)
    return list(out)


def num(x: float) -> str:
    """Return num."""
    return f"{x:.12g}"


def body(
    context: tuple[str, str, str, str, str],
    call: str,
    example_block: str,
    lang_note: str,
) -> str:
    """Return one page section."""
    head, inputs, units, result, arrnote = context
    return (
        head
        + f"- **Call:** {call}{lang_note}\n- **Inputs:** {inputs}\n- **Units:** {units}.\n"
        f"- **Result:** {result}{arrnote}\n"
        "- **Errors:** The status is not 0 and the result is not a "
        "number (NaN, or #NUM! in Excel): an input is outside its "
        "allowed range, or no value exists. Correct the input and "
        "call again.\n"
        f"- **Example:**\n\n{example_block}\n\n"
    )


def fortran_block(
    name: str, *, example: list, values: list, numbers: list, shown: str
) -> tuple[str, str]:
    """Return the call shape and the example block of a Fortran section."""
    pipeline = name.startswith("pipeline_")
    if pipeline:
        inp = ", ".join(f"{num(v)}_c_double" for v in PAGE_INPUT)
        lines = ["type(pipeline_input) :: input", f"input = pipeline_input({inp})"]
        extra_arg = f", {num(example[0])}_c_double" if example else ""
        fa = (
            ("" if name == "pipeline_flow_all" else "0_c_int32_t, ")
            + "input"
            + extra_arg
        )
        call_line = f"call {name}({fa}, out, status)"
        return "`call " + call_line[5:] + "`", "```fortran\n" + "\n".join(
            [*lines, call_line]
        ) + f"\n! out = {shown}\n```"
    fa = ", ".join(f"{num(v)}_c_double" for v in values)
    call_line = f"call {name}({fa}, out, status)"
    return "`call " + name + "(" + ", ".join(
        numbers
    ) + ", out, status)`", "```fortran\n" + call_line + f"\n! out = {shown}\n```"


def cobol_block(
    name: str,
    *,
    values: list,
    out_type: str,
    count: int,
    shown: str,
) -> tuple[str, str]:
    """Return the example block and the note of a COBOL section."""
    pipeline = name.startswith("pipeline_")
    example = values[11:] if pipeline else values
    if pipeline:
        by_value = (
            ("" if name == "pipeline_flow_all" else "BY VALUE WS-FORMULA ")
            + "BY REFERENCE PIPE-IN "
            + ("BY VALUE WS-Q " if example else "")
        )
        call_line = (
            'CALL STATIC "rm_comp_'
            f"{name}"
            '" USING '
            f"{by_value}"
            "BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS"
        )
        block = "```cobol\n" + call_line + f"\n*> OUT-D (1..{count}) = {shown}\n```"
        note = (
            ". PIPE-IN is a group of 11 `COMP-2` items in the order of "
            "the C struct `rm_comp_pipeline_input` (passed BY "
            "REFERENCE); the formula code is a `PIC S9(9) COMP-5` item "
            "BY VALUE."
        )
        return block, note
    by_value = " ".join(f"D-{i + 1}" for i in range(len(values)))
    call_line = (
        f'CALL STATIC "rm_comp_{name}" USING BY VALUE {by_value} BY REFERENCE '
        + ("OUT-I" if out_type == "int32_t" else "OUT-TAB")
        + " RM-DETAIL RETURNING WS-STATUS"
    )
    inits = "\n".join(f"MOVE {num(v)} TO D-{i + 1}" for i, v in enumerate(values))
    block = "```cobol\n" + inits + "\n" + call_line + f"\n*> result = {shown}\n```"
    note = (
        (
            ". Each `D-n` is a `COMP-2` item, in the order of the Inputs "
            "table. The single-precision entry point is `rm_comp_"
        )
        + name
        + "_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier)."
    )
    return block, note


def example_of(
    lib: ctypes.CDLL, name: str, args: list, out_type: str
) -> tuple[list, list, list, list]:
    """Return the example input, the results, the input names and the input values."""
    if name.startswith("pipeline_"):
        q = evaluate(lib, "pipeline_flow", [], "double", 0)[0]
        example = (
            [q]
            if name
            in (
                "pipeline_inlet_pressure",
                "pipeline_outlet_pressure",
                "pipeline_length",
                "pipeline_diameter",
            )
            else []
        )
        return (
            example,
            evaluate(lib, name, example, out_type, 0),
            xg.FIELDS + (["q"] if example else []),
            PAGE_INPUT + example,
        )
    example = EXAMPLE[name]
    return (
        example,
        evaluate(lib, name, example, out_type, None),
        [a for t, a in args],
        example,
    )


def sections(
    context: tuple[ctypes.CDLL, str, dict], name: str, args: list, out_type: str
) -> dict[str, str]:
    """Return the new sections of one function, for each page that lacks it."""
    lib, ref, texts = context
    pipeline = name.startswith("pipeline_")
    section = section_of(ref, name)
    words = field(
        section, "In plain words", f"Gives the result of {name.replace('_', ' ')}."
    )
    inputs = field(
        section, "Inputs", "The inputs of the C function, in the order of the table."
    )
    result = field(section, "Result", "The result of the C function.")
    example, results, numbers, values = example_of(lib, name, args, out_type)
    count = len(results)
    units = "; ".join(f"`{n}` {xg.UNITS.get(n, 'no unit')}" for n in numbers)
    if pipeline and name != "pipeline_flow_all":
        units += (
            "; `formula` no unit (0 Weymouth, 1 Panhandle A, 2 Panhandle "
            "B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 "
            "IGT)"
        )
    shown = ", ".join(num(r) for r in results)
    arrnote = (
        f" `out` holds {count} numbers, in the order of the C header."
        if count > 1
        else ""
    )
    if out_type == "int32_t":
        arrnote = (
            " The result is an integer code: 0 subsonic, 1 shock inside, "
            "2 overexpanded, 3 design, 4 underexpanded."
        )
    head = f"### {name}\n\n**In plain words:** {words}\n\n"
    new = {}
    mark = f"### {name}\n"

    make = functools.partial(body, (head, inputs, units, result, arrnote))

    if mark not in texts["fortran"]:
        shape, block = fortran_block(
            name, example=example, values=values, numbers=numbers, shown=shown
        )
        new["fortran"] = make(
            shape,
            block,
            (
                ". Add `use ricemath_fluid_compressible_nozzle_pipeline`. "
                "Give all numbers as `real(c_double)` or all as "
                "`real(c_float)`."
            ),
        )
    if mark not in texts["cobol"]:
        block, note = cobol_block(
            name,
            values=values,
            out_type=out_type,
            count=count,
            shown=shown,
        )
        new["cobol"] = make(
            f'`CALL STATIC "rm_comp_{name}"` (see the example)', block, note
        )
    if mark not in texts["xll"]:
        args_text = ",".join(num(v) for v in values) + (
            ",0" if pipeline and name != "pipeline_flow_all" else ""
        )
        xblock = (
            "```text\n=COMPRESSIBLE."
            f"{name.upper()}"
            "("
            f"{args_text}"
            ")\n"
            f"{('(row of ' + str(count) + ' numbers) ' if count > 1 else '')}"
            "= "
            f"{shown}"
            "\n```"
        )
        order = (
            (
                "the 11 numbers of the pipeline input, "
                + ("then the flow q, " if example else "")
                + (
                    "then the formula code"
                    if name != "pipeline_flow_all"
                    else "and no formula code"
                )
            )
            if pipeline
            else "the inputs in the order of the table above"
        )
        new["xll"] = make(
            f"`=COMPRESSIBLE.{name.upper()}(...)` with {order}", xblock, ""
        )
    return new


def insert(key: str, text: str, add: str) -> str:
    """Return a page text with the new sections inserted."""
    if key == "xll":
        return (
            text.rstrip("\n")
            + "\n\n## Nozzle, compression and pipeline functions\n\n"
            + add
        )
    if key == "cobol":
        text = re.sub(
            r"^The pipe-flow functions \(.*\n\n", "", text, flags=re.MULTILINE
        )
        return text.replace("## Measured calls", add + "## Measured calls", 1)
    m = re.search(r"^Not in this language:", text, re.MULTILINE)
    return text[: m.start()] + add + text[m.start() :]


def main() -> None:
    """Run the generator or checker."""
    lib = ctypes.CDLL(
        str(ROOT / "target/release/libricemath_fluid_compressible_capi.so")
    )
    ref = (ROOT / "docs/pages/functions.md").read_text()
    pages = {
        "fortran": ROOT / "fortran/README.md",
        "cobol": ROOT / "cobol/README.md",
        "xll": ROOT / "docs/excel-xll.md",
    }
    texts = {k: p.read_text() for k, p in pages.items()}
    new = {k: [] for k in pages}
    for name, args, out_type in xg.functions():
        for key, sec in sections((lib, ref, texts), name, args, out_type).items():
            new[key].append(sec)
    for key, path in pages.items():
        add = "".join(new[key])
        if add:
            path.write_text(insert(key, texts[key], add))


if __name__ == "__main__":
    main()

"""Write matlab/generated/ from the C header. Options: --check (diff on stale files), --list."""

import difflib
import importlib.util
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_fluid_compressible.h"
HEADER_X28 = ROOT / "capi" / "include" / "ricemath_fluid_compressible_x28.h"
HEADER_PIPE = ROOT / "capi" / "include" / "ricemath_fluid_compressible_pipe_flow.h"
HEADER_U = ROOT / "capi" / "include" / "ricemath_fluid_compressible_uncertain_calls.h"
HEADER_NOZZLE = ROOT / "capi" / "include" / "ricemath_fluid_compressible_nozzle_pipeline.h"
sys.path.insert(0, str(ROOT / "tools"))
_spec = importlib.util.spec_from_file_location(
    "nozzle_pipeline_docs", ROOT / "tools/nozzle_pipeline_docs.py"
)
assert _spec is not None
assert _spec.loader is not None
_docs = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_docs)
NOZZLE_SPEC = _docs.SPEC

PROPAGATE = re.compile(r"^int32_t rm_comp_(\w+)_propagate\(const double ")
OUT = ROOT / "matlab" / "generated"
PKG = OUT / "+ricemath" / "+fluidcompressible"
CR = "%   Copyright (c) 2026 Kevin J. Rice"
PROTO = re.compile(r"^int32_t rm_comp_(\w+)\((.*), rm_comp_error_detail \*detail\);$")
SECTION = re.compile(r"^/\* (.*)\. \*/$")
ARG = re.compile(r"^(double|float|int32_t) \*?(\w+)$")
PROTO_X28 = re.compile(r"^int32_t rm_comp_(\w+)##S\((.*), P out, rm_comp_error_detail \*detail\);")
SECTION_X28 = "Conical shocks, shock polars, reflected shocks, vibrational gas"
# Values written to out by each X28 function (see the header comment); others write one.
SECTION_PIPE = "Pipe flow with friction"
SECTION_NOZZLE = "Nozzle flow, compressor work and gas pipelines"
PIPE_FIELDS = [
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
NOUT = {
    "nozzle_discharge_mass_flow": 2,
    "nozzle_pressure_ratios": 3,
    "nozzle_shock_location": 4,
    "pipeline_flow_all": 8,
    "isothermal_mass_flux": 3,
    "adiabatic_mass_flux": 6,
    "conical_shock_flow_taylor_maccoll": 3,
    "shock_polar_velocity": 2,
    "shock_polar_pressure": 2,
    "oblique_shock_regular_reflection": 6,
    "vibrational_normal_shock": 3,
}
DOC = {
    "sg": "gas specific gravity (no unit)",
    "t_avg": "average gas temperature (K)",
    "z_avg": "average compressibility factor (no unit)",
    "efficiency": "pipeline efficiency (no unit)",
    "viscosity": "gas viscosity (Pa s)",
    "t_std": "standard temperature (K)",
    "p_std": "standard pressure (Pa)",
    "q": "volume flow at the standard state (m^3/s)",
    "formula": "formula code, scalar: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, "
    "4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT",
    "loss": "friction loss f L / D, Darcy friction factor times length over diameter (no unit)",
    "p1": "inlet pressure (Pa)",
    "p2": "outlet pressure (Pa)",
    "t1": "inlet temperature (K)",
    "gas_constant": "specific gas constant (J/(kg K))",
    "friction_factor": "Darcy friction factor (no unit)",
    "length": "pipe length (m)",
    "diameter": "pipe diameter (m)",
    "mass_flux": "mass flux (kg/(m^2 s))",
    "mass_flow": "mass flow (kg/s)",
    "reference_pressure": "reference pressure (Pa)",
    "reference_temperature": "reference temperature (K)",
    "gamma": "ratio of specific heats (no unit)",
    "mach": "Mach number (no unit)",
    "ratio": "ratio (no unit)",
    "value": "function value (no unit)",
    "nu": "Prandtl-Meyer angle (rad)",
    "mach2": "downstream Mach number (no unit)",
    "beta": "wave angle (rad)",
    "theta": "flow deflection angle (rad)",
    "turn": "turn angle (rad)",
    "regime": "regime code, scalar: 0 subsonic, 1 supersonic",
    "branch": "shock branch code, scalar: 0 weak, 1 strong",
    "theta_v": "vibration temperature (same unit as the temperatures)",
    "temperature": "static temperature (same unit as theta_v)",
    "total_temperature": "total temperature (same unit as theta_v)",
}
ERRORS = "invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error"


def parse() -> list[tuple]:
    """Return (name, section, float names, int name or None) in header order."""
    rows, section = [], ""
    for line in HEADER.read_text().splitlines():
        found = SECTION.match(line)
        section = found.group(1) if found else section
        proto = PROTO.match(line)
        if not proto or proto.group(1).endswith("_f32"):
            continue
        args = [ARG.match(p) for p in proto.group(2).split(", ")]
        args = [(m.group(1), m.group(2)) for m in args if m and m.group(2) != "out"]
        ints = [n for t, n in args if t == "int32_t"]
        floats = [n for t, n in args if t == "double"]
        rows.append((proto.group(1), section, floats, ints[0] if ints else None))
    for line in HEADER_X28.read_text().splitlines():
        proto = PROTO_X28.match(line)
        if proto:
            args = [a.split() for a in proto.group(2).split(", ")]
            ints = [n for t, n in args if t == "int32_t"]
            floats = [n for t, n in args if t == "T"]
            rows.append((proto.group(1), SECTION_X28, floats, ints[0] if ints else None))
    for line in HEADER_PIPE.read_text().splitlines():
        proto = PROTO.match(line)
        if proto and not proto.group(1).endswith("_f32"):
            names = [a.split()[-1].lstrip("*") for a in proto.group(2).split(", ")]
            floats = [n for n in names if n != "out"]
            rows.append((proto.group(1), SECTION_PIPE, floats, None))
    for line in HEADER_NOZZLE.read_text().splitlines():
        proto = PROTO.match(line)
        if not proto or proto.group(1).endswith("_f32"):
            continue
        parts = proto.group(2).split(", ")
        if any("pipeline_input" in p for p in parts):
            floats = PIPE_FIELDS.copy() + (["q"] if any(p.endswith(" q") for p in parts) else [])
            ints = ["formula"] if any("formula" in p for p in parts) else []
        else:
            args = [ARG.match(p) for p in parts]
            args = [(m.group(1), m.group(2)) for m in args if m and m.group(2) != "out"]
            floats = [n for t, n in args if t != "int32_t"]
            ints = []
        rows.append((proto.group(1), SECTION_NOZZLE, floats, ints[0] if ints else None))
    return rows


def adapter(name: str, floats: list[str], int_name: str | None, ctype: str, sfx: str) -> list[str]:
    """Return the C adapter that gives every export the same call shape."""
    pipeline = floats[:11] == PIPE_FIELDS
    args = [f"a[{i}]" for i in range(len(floats))] + (["k"] if int_name else [])
    head = f"static int32_t rmx_{name}{sfx}(const {ctype} *a, int32_t k, {ctype} *out,"
    body = ["    (void)k;"] * (not int_name) + ["    (void)a;"] * (not floats)
    if pipeline:
        struct = "rm_comp_pipeline_input" + sfx
        body = ["    (void)k;"] * (not int_name) + [f"    {struct} in;"]
        body += [f"    in.{f} = a[{i}];" for i, f in enumerate(PIPE_FIELDS)]
        args = (["k"] if int_name else []) + ["&in"] + (["a[11]"] if len(floats) > 11 else [])
    call = ", ".join([*args, "out", "detail"])
    if name == "nozzle_regime":
        return [
            head,
            "    rm_comp_error_detail *detail)",
            "{",
            "    int32_t code = 0;",
            "    (void)k;",
            f"    int32_t status = rm_comp_{name}{sfx}({', '.join([*args, '&code', 'detail'])});",
            f"    if (status == 0) {{ *out = ({ctype})code; }}",
            "    return status;",
            "}",
        ]
    return [
        head,
        "    rm_comp_error_detail *detail)",
        "{",
        *body,
        f"    return rm_comp_{name}{sfx}({call});",
        "}",
    ]


def measured_names() -> set[str]:
    """Return the functions that have a double propagate export in the uncertain header."""
    found = (PROPAGATE.match(line) for line in HEADER_U.read_text().splitlines())
    return {m.group(1) for m in found if m}


def measured_table(rows: list[tuple]) -> list[str]:
    """Return the C text of the measured (propagate) adapters and table."""
    have = measured_names()
    out = [
        "typedef int32_t (*rmx_ucall)(const double *v, const double *s, int32_t k,",
        "    rm_measured_out *out, double *grad, rm_comp_error_detail *detail);",
        (
            "typedef struct rmx_uentry {\n    const char *name;\n    const char *args;\n"
            "    int nfloat;\n    int has_int;\n    rmx_ucall call;\n} rmx_uentry;\n"
        ),
    ]
    used = [r for r in rows if r[0] in have]
    for name, _section, _floats, int_name in used:
        out += [
            f"static int32_t rmxu_{name}(const double *v, const double *s, int32_t k,",
            "    rm_measured_out *out, double *grad, rm_comp_error_detail *detail)",
            "{",
            *(["    (void)k;"] * (not int_name)),
            f"    return rm_comp_{name}_propagate(v, s, NULL, "
            + ("k, " if int_name else "")
            + "out, grad, detail);",
            "}",
        ]
    out += ["", "static const rmx_uentry rmx_utable[] = {"]
    out.extend(
        (
            '    {"'
            f"{name}"
            '", "'
            f"{','.join(floats)}"
            '", '
            f"{len(floats)}"
            ", "
            f"{int(bool(int_name))}"
            ", rmxu_"
            f"{name}"
            "},"
        )
        for (name, _section, floats, int_name) in used
    )
    out += ["};", "", "#define RMX_UCOUNT (sizeof rmx_utable / sizeof rmx_utable[0])"]
    return out


def table(rows: list[tuple]) -> str:
    """Return the text of the gateway table header."""
    top = (
        "/* Generated by tools/matlab/gen_mex.py from the C header. Do not edit. */\n"
        "#ifndef RICEMATH_FLUIDCOMPRESSIBLE_MEX_TABLE_H\n"
        "#define RICEMATH_FLUIDCOMPRESSIBLE_MEX_TABLE_H\n\n"
        "#include <stddef.h>\n#include <stdint.h>\n\n"
        '#include "ricemath_fluid_compressible.h"\n#include "ricemath_fluid_compressible_x28.h"\n'
        '#include "ricemath_fluid_compressible_pipe_flow.h"\n'
        '#include "ricemath_fluid_compressible_nozzle_pipeline.h"\n'
        '#include "ricemath_fluid_compressible_uncertain_calls.h"\n\n'
        f"#define RMX_MAX_ARGS {max(len(r[2]) for r in rows)}\n"
        f"#define RMX_MAX_OUT {max(NOUT.values())}\n"
    )
    out = [top]
    out.extend(
        (
            "typedef int32_t (*rmx_call"
            f"{bits}"
            ")(const "
            f"{ctype}"
            " *a, int32_t k, "
            f"{ctype}"
            " *out,\n    rm_comp_error_detail *detail);"
        )
        for (bits, ctype) in (("64", "double"), ("32", "float"))
    )
    out.append(
        "typedef struct rmx_entry {\n    const char *name;\n    int nfloat;\n"
        "    int has_int;\n    int nout;\n    rmx_call64 call64;\n"
        "    rmx_call32 call32;\n} rmx_entry;\n"
    )
    for name, _section, floats, int_name in rows:
        out += adapter(name, floats, int_name, "double", "")
        out += adapter(name, floats, int_name, "float", "_f32")
    out += ["", "static const rmx_entry rmx_table[] = {"]
    for name, _section, floats, int_name in rows:
        counts = f"{len(floats)}, {int(bool(int_name))}, {NOUT.get(name, 1)}"
        out.append(f'    {{"{name}", {counts}, rmx_{name}, rmx_{name}_f32}},')
    out += ["};", "", "#define RMX_COUNT (sizeof rmx_table / sizeof rmx_table[0])", ""]
    out += measured_table(rows)
    out += ["", "#endif", ""]
    return "\n".join(out)


def outdoc(name: str) -> str:
    """Return the output line of the help text."""
    if NOUT.get(name, 1) > 1:
        return (
            f"%   Output: OUT, a numeric array with one row per input element and {NOUT[name]} "
            "columns (single in, single out); "
            "the columns are the results of the C header order."
        )
    return (
        "%   Output: OUT, the result, with the broadcast shape of the inputs "
        "(single in, single out)."
    )


def pdoc(name: str, param: str) -> str:
    """Return the help text of one input."""
    if name in NOZZLE_SPEC:
        for arg, unit, meaning in NOZZLE_SPEC[name][1]:
            if arg == param:
                return f"{meaning[0].lower() + meaning[1:].rstrip('.')} ({unit})"
    return DOC[param]


def wrapper(name: str, section: str, floats: list[str], int_name: str | None) -> str:
    """Return the text of one wrapper file."""
    params = floats + ([int_name] if int_name else [])
    use = ", ".join(p.upper() for p in params)
    lines = [
        f"function [out, err] = {name}({', '.join(params)})",
        f"%{name.upper()}  {section}: {name.replace('_', ' ')}.",
        f"%   OUT = ricemath.fluidcompressible.{name}({use})",
        "%",
        "%   Inputs (real arrays, broadcast to one size; scalars expand):",
        *[f"%     {p.upper()}: {pdoc(name, p)}" for p in params],
        outdoc(name),
        "%   Errors: ricemath:fluidcompressible:<kind>, one of",
        f"%     {ERRORS}.",
        "%",
        CR,
        "    [out, err] = ricemath_fluidcompressible_call(nargout, "
        + ", ".join([f"'{name}'", str(int(bool(int_name))), *params])
        + ");",
        "end",
        "",
    ]
    return "\n".join(lines)


VERSION = f"""function out = version()
%VERSION  Version of the C library as text.
%   OUT = ricemath.fluidcompressible.version()
%
{CR}
    out = ricemath_fluidcompressible_mex('version');
end
"""


def files() -> dict[Path, str]:
    """Return every generated file as a dict path -> text."""
    rows = parse()
    return {
        OUT / "ricemath_fluidcompressible_mex_table.h": table(rows),
        OUT / "miss_hit.cfg": "enable: false\n",
        PKG / "version.m": VERSION,
        **{PKG / f"{r[0]}.m": wrapper(*r) for r in rows},
    }


def check() -> int:
    """Return 0 when the files on disk equal the generated text, else print a diff, return 1."""
    want, bad = files(), []
    for path, text in sorted(want.items()):
        have = path.read_text() if path.is_file() else ""
        if have != text:
            bad += difflib.unified_diff(
                have.splitlines(),
                text.splitlines(),
                f"{path} (disk)",
                f"{path} (generated)",
                lineterm="",
            )
    bad += [f"stale file: {p}" for p in sorted(OUT.rglob("*")) if p.is_file() and p not in want]
    print("\n".join(bad))
    return int(bool(bad))


def main(argv: list[str]) -> int:
    """Run the command line."""
    if argv == ["--list"]:
        print("\n".join(row[0] for row in parse()))
    elif argv == ["--check"]:
        return check()
    elif argv:
        print("usage: gen_mex.py [--check | --list]", file=sys.stderr)
        return 2
    else:
        for path, text in files().items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

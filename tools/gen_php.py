"""Make the PHP package files from the C headers (standard library; --check compares only)."""

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = [
    "ricemath_fluid_compressible.h",
    "ricemath_fluid_compressible_nozzle_pipeline.h",
    "ricemath_fluid_compressible_pipe_flow.h",
    "ricemath_fluid_compressible_uncertain.h",
    "ricemath_fluid_compressible_uncertain_calls.h",
    "ricemath_fluid_compressible_uncertain_x28.h",
    "ricemath_fluid_compressible_x28.h",
]
MARK_TABLE = ("<!-- BEGIN GENERATED: function table -->", "<!-- END GENERATED: function table -->")
MARK_WORDS = ("<!-- BEGIN GENERATED: functions -->", "<!-- END GENERATED: functions -->")
NOT_PHP = "Not in this language:"
PROTO = re.compile(r"(const char \*|int32_t )\s*(rm_\w+)\(([^)]*)\);")
TYPEDEF = re.compile(r"typedef struct[^{;]*\{[^}]*\}\s*\w+;")
FIELD = re.compile(r"^\s*(?:const\s+)?(\w+)\s*(\**)\s*(\w+)\s*$")
CTYPES = {"double": "double", "float": "float"}
# Number of values that a call writes, when it is not 1.
RECORD = {
    "isothermal_mass_flux": 3,
    "adiabatic_mass_flux": 6,
    "nozzle_discharge_mass_flow": 2,
    "nozzle_pressure_ratios": 3,
    "nozzle_shock_location": 4,
    "pipeline_flow_all": 8,
    "conical_shock_flow_taylor_maccoll": 3,
    "shock_polar_velocity": 2,
    "shock_polar_pressure": 2,
    "oblique_shock_regular_reflection": 6,
    "vibrational_normal_shock": 3,
}
INPUT_UNITS = {
    "gamma": "none",
    "mach": "none",
    "mach2": "none",
    "ratio": "none",
    "value": "none",
    "area_ratio": "none",
    "pressure_ratio": "none",
    "back_pressure_ratio": "none",
    "ambient_pressure_ratio": "none",
    "loss": "none",
    "k": "none",
    "eta": "none",
    "eta_p": "none",
    "eta_s": "none",
    "z": "none",
    "n": "none",
    "friction_factor": "none",
    "thrust_coefficient": "none",
    "discharge_coefficient": "none",
    "coefficient": "none",
    "regime": "code",
    "branch": "code",
    "formula": "code",
    "beta": "rad",
    "theta": "rad",
    "turn": "rad",
    "nu": "rad",
    "angle": "rad",
    "theta_v": "K",
    "temperature": "K",
    "t": "K",
    "t0": "K",
    "t1": "K",
    "total_temperature": "K",
    "reference_temperature": "K",
    "p0": "Pa",
    "p1": "Pa",
    "p2": "Pa",
    "reference_pressure": "Pa",
    "back_pressure": "Pa",
    "r": "J/(kg K)",
    "gas_constant": "J/(kg K)",
    "length": "m",
    "diameter": "m",
    "area": "m^2",
    "throat_area": "m^2",
    "mass_flux": "kg/(m^2 s)",
    "mass_flow": "kg/s",
    "mdot": "kg/s",
    "characteristic_velocity": "m/s",
    "work_per_mol": "J/mol",
    "molar_mass": "kg/mol",
    "molar_flow": "mol/s",
    "q": "flow of the pipeline formula",
    "values": "inputs of the call",
    "std_devs": "same unit as the inputs",
    "correlation": "none",
    "input": "pipeline input",
}
RESULT_UNITS = {
    "nozzle_regime": "code",
    "nozzle_throat_area_for_mass_flow": "m^2",
    "nozzle_mass_flow": "kg/s",
    "nozzle_choked_mass_flow": "kg/s",
    "nozzle_thrust": "N",
    "nozzle_specific_impulse": "s",
    "nozzle_characteristic_velocity": "m/s",
    "nozzle_discharge_mass_flow": "kg/s and a flag",
    "nozzle_pressure_ratios": "3 ratios, no unit",
    "nozzle_shock_location": "Mach, area ratio, Mach, pressure ratio: no unit",
    "isothermal_work_compression": "J/mol",
    "isentropic_work_compression": "J/mol",
    "isentropic_t_rise_compression": "K",
    "compression_power": "W",
    "compression_power_mass": "W",
    "isothermal_mass_flux": "kg/(m^2 s), Pa and a flag",
    "adiabatic_mass_flux": "kg/(m^2 s), Mach, Mach, K, Pa and a flag",
    "isothermal_outlet_pressure": "Pa",
    "isothermal_inlet_pressure": "Pa",
    "volumetric_flow_at_reference": "m^3/s",
    "pipeline_flow": "flow of the formula",
    "pipeline_flow_all": "8 flows of the formulas",
    "pipeline_inlet_pressure": "Pa",
    "pipeline_outlet_pressure": "Pa",
    "pipeline_length": "m",
    "pipeline_diameter": "m",
    "conical_shock_flow_taylor_maccoll": "rad, Mach, ratio",
    "shock_polar_velocity": "2 velocity ratios, no unit",
    "shock_polar_pressure": "rad, ratio",
    "oblique_shock_regular_reflection": "rad, Mach, rad, rad, Mach, ratio",
    "vibrational_normal_shock": "3 ratios, no unit",
    "vibrational_isentropic_mach": "none",
    "vibrational_isentropic_pressure_ratio": "none",
    "nozzle_mass_flow_parameter": "see the functions page",
    "nozzle_choked_flow_parameter": "see the functions page",
}
NO_UNIT_WORDS = ("ratio", "mach", "friction_parameter", "efficiency", "exponent", "gamma")
ANGLE_WORDS = ("angle", "deflection")


@dataclass
class Param:
    """One C parameter."""

    ctype: str
    stars: int
    name: str
    const: bool


@dataclass
class Proto:
    """One C function."""

    ret: str
    symbol: str
    params: list[Param]


def clean(text: str) -> str:
    """Remove comments, preprocessor lines and macro bodies from a header."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    text = re.sub(r"\\\n", " \\\n", text)
    lines = []
    for line in text.splitlines():
        if line.lstrip().startswith("#") or line.rstrip().endswith("\\") or "##" in line:
            continue
        lines.append(line)
    return "\n".join(lines)


def parse_param(text: str) -> Param | None:
    """Parse one C parameter; return None for void."""
    text = text.strip()
    if text == "void":
        return None
    const = text.startswith("const ")
    text = text.removeprefix("const ").strip()
    stars = text.count("*")
    parts = text.replace("*", " ").split()
    return Param(" ".join(parts[:-1]), stars, parts[-1], const)


def read_headers(include: Path) -> tuple[list[str], list[Proto]]:
    """Return the struct typedefs and the prototypes of all headers, each one time."""
    typedefs: list[str] = []
    protos: dict[str, Proto] = {}
    for name in HEADERS:
        text = clean((include / name).read_text())
        for found in TYPEDEF.findall(text):
            one = " ".join(found.split())
            if one not in typedefs:
                typedefs.append(one)
        for m in PROTO.finditer(text):
            params = [parse_param(p) for p in m.group(3).split(",")]
            real = [p for p in params if p is not None]
            protos.setdefault(m.group(2), Proto(m.group(1).strip(), m.group(2), real))
    return typedefs, list(protos.values())


def declarations(typedefs: list[str], protos: list[Proto]) -> str:
    """Return the text of declarations.h."""
    out = ["/* DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h */"]
    out += [re.sub(r"\s+", " ", t) for t in typedefs if "rm_comp_error_detail" not in t]
    out.append(
        "typedef struct rm_comp_error_detail { int32_t code; uint32_t set; uint64_t expected; "
        "uint64_t found; uint64_t index; double expected_value; double found_value; "
        "char field[32]; char reason[128]; } rm_comp_error_detail;",
    )
    for p in protos:
        args = ", ".join(c_param(a) for a in p.params) or "void"
        out.append(f"{p.ret} {p.symbol}({args});")
    return "\n".join(out) + "\n"


def c_param(p: Param) -> str:
    """Return the C text of a parameter."""
    prefix = "const " if p.const else ""
    star = " " + "*" * p.stars if p.stars else ""
    return f"{prefix}{p.ctype}{star} {p.name}".replace("  ", " ")


def camel(name: str) -> str:
    """Return lowerCamelCase for a snake_case name."""
    first, *rest = name.split("_")
    return first + "".join(w[:1].upper() + w[1:] for w in rest)


def method_name(symbol: str) -> str:
    """Return the PHP method name of a C symbol."""
    base = symbol.removeprefix("rm_comp_").removeprefix("rm_fluid_compressible_")
    return camel(base)


def base_name(symbol: str) -> str:
    """Return the plain function name of a C symbol."""
    base = symbol.removeprefix("rm_comp_")
    base = re.sub(r"(_propagate|_u)$", "", base)
    return re.sub(r"_f32$", "", base)


def php_var(name: str) -> str:
    """Return the PHP variable name of a C parameter."""
    return "$" + camel(name)


def out_count(p: Proto) -> int:
    """Return how many values the call writes."""
    return RECORD.get(base_name(p.symbol), 1)


def kind_of(p: Proto) -> str:
    """Return plain, u, propagate or util."""
    names = [a.name for a in p.params]
    if "detail" not in names:
        return "util"
    if "values" in names:
        return "propagate"
    return "u" if p.symbol.endswith("_u") else "plain"


def php_param(a: Param) -> tuple[str, str]:
    """Return the PHP type and the variable of an input parameter."""
    if a.ctype.startswith("rm_measured"):
        return "Measured", php_var(a.name)
    if a.ctype.startswith("rm_comp_pipeline_input"):
        return "PipelineInput", php_var(a.name)
    if a.ctype == "int32_t":
        return "int", php_var(a.name)
    return "float", php_var(a.name)


def inputs(p: Proto) -> list[Param]:
    """Return the input parameters, without outputs and the detail."""
    skip = {"out", "out_grad", "out_cov", "detail"}
    return [a for a in p.params if a.name not in skip]


def real_count(p: Proto) -> int:
    """Return the number of real inputs of a call."""
    return REAL_COUNTS.get(base_name(p.symbol), 0)


REAL_COUNTS: dict[str, int] = {}


def ret_type(p: Proto) -> str:
    """Return the PHP return type."""
    kind = kind_of(p)
    if p.symbol == "rm_comp_error_kind":
        return "ErrorKind"
    if kind == "util":
        return "string" if p.ret.startswith("const") else "int"
    if kind == "propagate":
        return "PropagateResult"
    out = next(a for a in p.params if a.name == "out")
    if kind == "u":
        return "MeasuredResult" if out_count(p) == 1 else "array"
    if out.ctype == "int32_t":
        return "int"
    return "float" if out_count(p) == 1 else "array"


def sig(p: Proto) -> str:
    """Return the PHP parameter list."""
    parts = []
    for a in inputs(p):
        if a.stars and not a.ctype.startswith("rm_comp_pipeline_input"):
            optional = a.name == "correlation"
            parts.append(("?array " if optional else "array ") + php_var(a.name))
        else:
            parts.append(" ".join(php_param(a)))
    if parts and parts[-1].startswith("?array "):
        parts[-1] += " = null"
    return ", ".join(parts)


def util_body(p: Proto) -> list[str]:
    """Return the body lines of a utility function."""
    args = ", ".join(php_var(a.name) for a in p.params)
    call = f"Native::ffi()->{p.symbol}({args})"
    if p.symbol == "rm_comp_error_kind":
        return [f"return ErrorKind::fromNumber({call});"]
    return [f"return {call};"]


def conv_lines(p: Proto) -> tuple[list[str], list[str]]:
    """Return the set-up lines and the call arguments of the inputs."""
    pre: list[str] = []
    args: list[str] = []
    n = real_count(p)
    single = "_f32" in p.symbol
    ctype = "float" if single else "double"
    for a in inputs(p):
        var = php_var(a.name)
        if a.ctype.startswith("rm_measured"):
            pre.append(f"$m{len(args)} = Native::measured({var}, '{a.ctype}');")
            args.append(f"$m{len(args)}")
        elif a.ctype.startswith("rm_comp_pipeline_input"):
            pre.append(f"$pi = Native::pipelineInput({var}, '{a.ctype}');")
            args.append("$pi")
        elif a.stars and a.name == "correlation":
            pre.append(
                f"$cc = {var} === null ? null : "
                f"Native::vector('{ctype}', {var}, {n * n}, 'correlation');",
            )
            args.append("$cc")
        elif a.stars:
            short = "cv" if a.name == "values" else "cs"
            pre.append(f"${short} = Native::vector('{ctype}', {var}, {n}, '{a.name}');")
            args.append(f"${short}")
        else:
            args.append(var)
    return pre, args


def out_buffers(p: Proto) -> tuple[list[str], list[str]]:
    """Return the buffer set-up lines and the output call arguments."""
    k = out_count(p)
    n = real_count(p)
    pre: list[str] = []
    args: list[str] = []
    out = next(a for a in p.params if a.name == "out")
    pre.append(f"$out = $ffi->new('{out.ctype}[{k}]');")
    args.append("$out")
    for a in p.params:
        if a.name in {"out_grad", "out_cov"}:
            size = k * n if a.name == "out_grad" else k * k
            pre.append(f"${a.name[4:]} = $ffi->new('{a.ctype}[{size}]');")
            args.append(f"${a.name[4:]}")
    return pre, args


def result_expr(p: Proto) -> list[str]:
    """Return the lines that build the result of a call."""
    kind = kind_of(p)
    k = out_count(p)
    if kind == "propagate":
        cov = f"Native::floats($cov, {k * k})" if has_param(p, "out_cov") else "null"
        return [
            "return new PropagateResult(",
            f"    Native::measuredList($out, {k}),",
            f"    Native::floats($grad, {k * real_count(p)}),",
            f"    {cov},",
            ");",
        ]
    if kind == "u":
        if k == 1:
            return ["return Native::measuredResult($out[0]);"]
        return [f"return Native::measuredList($out, {k});"]
    if k > 1:
        return [f"return Native::floats($out, {k});"]
    return ["return $out[0];"]


def has_param(p: Proto, name: str) -> bool:
    """Return true when the prototype has a parameter of this name."""
    return any(a.name == name for a in p.params)


def method_lines(p: Proto) -> list[str]:
    """Return the PHP source lines of one method."""
    name = method_name(p.symbol)
    head = f"    public static function {name}({sig(p)}): {ret_type(p)}"
    lines = [f"    /** Call `{p.symbol}`. */", head, "    {"]
    if kind_of(p) == "util":
        body = util_body(p)
    else:
        pre, args = conv_lines(p)
        opre, oargs = out_buffers(p)
        call_args = [*args, *oargs]
        body = ["$ffi = Native::ffi();", *pre, *opre]
        body.append("$detail = $ffi->new('rm_comp_error_detail[1]');")
        body.append(f"$code = $ffi->{p.symbol}({', '.join([*call_args, '$detail'])});")
        body += ["if ($code !== 0) {", "    throw Native::error($code, $detail[0]);", "}"]
        body += result_expr(p)
    lines.extend(("        " + line) if line else "" for line in body)
    lines.append("    }")
    return lines


def generate_class(protos: list[Proto]) -> str:
    """Return the text of Functions.php."""
    lines = [
        "<?php",
        "// DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h",
        "// The function table of the page is made by the same tool.",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\FluidCompressible;",
        "",
        "/** Static methods for every function of the C library. */",
        "final class FluidCompressible",
        "{",
    ]
    for p in protos:
        lines += method_lines(p)
        lines.append("")
    lines.pop()
    lines += ["}", ""]
    return "\n".join(lines)


def result_unit(p: Proto) -> str:
    """Return the unit of the result of a plain function."""
    base = base_name(p.symbol)
    if base in RESULT_UNITS:
        return RESULT_UNITS[base]
    if any(w in base for w in ANGLE_WORDS):
        return "rad"
    if any(w in base for w in NO_UNIT_WORDS):
        return "none"
    return "see the functions page"


def table_rows(protos: list[Proto]) -> str:
    """Return the Markdown table of the functions, one line for each plain function."""
    forms: dict[str, list[Proto]] = {}
    for p in protos:
        forms.setdefault(base_name(p.symbol), []).append(p)
    rows = ["| Method | Inputs (unit) | Result (unit) | Other forms |", "|---|---|---|---|"]
    for base, group in forms.items():
        main = next((p for p in group if p.symbol == f"rm_comp_{base}"), group[0])
        if kind_of(main) == "util":
            ins = ", ".join(f"`{a.name}`" for a in main.params) or "none"
            res = "text" if main.ret.startswith("const") else "number"
            rows.append(f"| `{method_name(main.symbol)}` | {ins} | {res} | none |")
            continue
        ins = ", ".join(
            f"`{a.name}` ({INPUT_UNITS.get(a.name, 'see the functions page')})"
            for a in inputs(main)
        )
        others = ", ".join(f"`{method_name(o.symbol)}`" for o in group if o is not main)
        rows.append(
            f"| `{method_name(main.symbol)}` | {ins} | {result_unit(main)} | {others or 'none'} |",
        )
    return "\n".join(rows)


def crate_functions(lib_text: str) -> list[str]:
    """Return the public function names that the crate root re-exports."""
    names: list[str] = []
    for m in re.finditer(r"pub use \w+::(\{[^}]*\}|\w+);", lib_text):
        found = re.findall(r"\w+", m.group(1))
        names += [n for n in found if re.fullmatch(r"[a-z][a-z0-9_]*", n)]
    return names


def plain_words(text: str) -> dict[str, str]:
    """Map a name without case and underscores to its In plain words line."""
    out: dict[str, str] = {}
    cur = None
    for line in text.splitlines():
        h = re.match(r"#{2,6}\s+`?([A-Za-z_][A-Za-z0-9_]*)", line)
        if h:
            cur = h.group(1)
        elif cur and line.startswith("**In plain words:**"):
            out[cur.lower().replace("_", "")] = line.strip()
            cur = None
    return out


def function_sections(protos: list[Proto], funcs: list[str], words: dict[str, str]) -> str:
    """Return the sections with the plain words of each function, and the missing line."""
    symbols = {p.symbol for p in protos}
    blocks: list[str] = []
    missing: list[str] = []
    for fn in funcs:
        if f"rm_comp_{fn}" not in symbols:
            missing.append(fn)
            continue
        name = camel(fn)
        f32 = camel(fn + "_f32") if not fn.endswith(("_u", "_propagate")) else None
        if fn.endswith(("_u", "_propagate")):
            stem, _, tail = fn.rpartition("_")
            f32 = camel(f"{stem}_f32_{tail}")
        extra = f" The `float` form is `{f32}`." if f32 else ""
        key = fn.replace("_", "")
        blocks.append(f"### {name}\n\n{words[key]}\n\nPHP method: `{name}`.{extra}")
    blocks.append(f"{NOT_PHP} {', '.join(missing)}")
    return "\n\n".join(blocks)


def replace_region(text: str, marks: tuple[str, str], body: str) -> str:
    """Replace the text between two marker lines, or return the text with the region added."""
    start, end = marks
    block = f"{start}\n\n{body}\n\n{end}"
    if start in text and end in text:
        head, rest = text.split(start, 1)
        return head + block + rest.split(end, 1)[1]
    return text


def count_real_inputs(protos: list[Proto]) -> None:
    """Fill the table of real input counts from the plain functions."""
    for p in protos:
        if kind_of(p) == "plain":
            real = [a for a in inputs(p) if a.ctype in CTYPES and not a.stars]
            REAL_COUNTS[base_name(p.symbol)] = len(real)


def planned_files(root: Path) -> dict[Path, str]:
    """Return each generated file with its new text."""
    typedefs, protos = read_headers(root / "capi/include")
    count_real_inputs(protos)
    files = {
        root / "php/src/declarations.h": declarations(typedefs, protos),
        root / "php/src/FluidCompressible.php": generate_class(protos),
    }
    page = root / "php/README.md"
    text = page.read_text()
    text = replace_region(text, MARK_TABLE, table_rows(protos))
    lib = (root / "src/lib.rs").read_text()
    words = plain_words((root / "docs/pages/functions.md").read_text())
    text = replace_region(text, MARK_WORDS, function_sections(protos, crate_functions(lib), words))
    files[page] = text
    return files


def main() -> int:
    """Write the generated files, or with --check compare them."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare, write nothing")
    args = parser.parse_args()
    bad = 0
    for path, text in planned_files(ROOT).items():
        old = path.read_text() if path.exists() else None
        if old == text:
            continue
        if args.check:
            sys.stderr.write(f"gen_php: {path.relative_to(ROOT)} is not up to date\n")
            bad = 1
        else:
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main())

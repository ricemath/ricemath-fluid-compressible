"""Write the Kotlin wrapper, the list of C functions without a wrapper and the page table.

The Kotlin package is a thin layer over the Java classes. This tool reads the Java source of
`FluidCompressible`, the C headers and `docs/pages/functions.md`. It writes
`kotlin/src/main/kotlin/com/ricemath/fluidcompressible/kotlin/Compressible.kt`,
`kotlin/src/main/kotlin/com/ricemath/fluidcompressible/kotlin/WrappedFunctions.kt`,
`kotlin/not-in-this-package.tsv` and the function table of `kotlin/README.md` between two
marker comments. With `--check` it writes nothing and exits 1 when a file differs.
Standard library only.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/fluidcompressible/FluidCompressible.java"
HEADERS = ROOT / "capi/include"
PAGES_REF = ROOT / "docs/pages/functions.md"
LIB_RS = ROOT / "src/lib.rs"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/fluidcompressible/kotlin"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
BEGIN = "<!-- BEGIN FUNCTION TABLE: written by tools/gen_kotlin.py, do not edit -->"
END = "<!-- END FUNCTION TABLE -->"
HEAD = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
PACKAGE = "package com.ricemath.fluidcompressible.kotlin\n"
REASON = "the Java package has no call for this C function"

PKG = "com.ricemath.fluidcompressible."
KOTLIN_TYPES = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "String": "String",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "double[][]": "Array<DoubleArray>?",
    "Measured": "Measured",
    "Uncertain": "Uncertain",
    "Uncertain[]": "Array<Uncertain>",
    "PipelineInput": "PipelineInput",
    "PipelineInputF32": "PipelineInputF32",
    "FluidCompressibleException.Kind": PKG + "FluidCompressibleException.Kind",
}

# Names of the numbers in an array result, in the order of the Java array.
FIELDS = {
    "conicalShockFlowTaylorMaccoll": ["coneAngle", "surfaceMach", "surfacePressureRatio"],
    "shockPolarVelocity": ["u", "v"],
    "shockPolarPressure": ["deflection", "pressureRatio"],
    "obliqueShockRegularReflection": [
        "deflection",
        "intermediateMach",
        "reflectedWaveAngle",
        "wallAngle",
        "downstreamMach",
        "pressureRatio",
    ],
    "vibrationalNormalShock": ["pressureRatio", "densityRatio", "temperatureRatio"],
    "isothermalMassFlux": ["massFlux", "outletPressure", "choked"],
    "adiabaticMassFlux": [
        "massFlux",
        "mach1",
        "mach2",
        "outletTemperature",
        "outletPressure",
        "choked",
    ],
    "nozzleDischargeMassFlow": ["massFlow", "choked"],
    "nozzlePressureRatios": ["r1", "r2", "r3"],
    "nozzleShockLocation": ["shockMach", "shockAreaRatio", "exitMach", "totalPressureRatio"],
    "pipelineFlowAll": [
        "weymouth",
        "panhandleA",
        "panhandleB",
        "spitzglassHighPressure",
        "oliphant",
        "fritzsche",
        "muller",
        "igt",
    ],
}
KEYWORDS = {"in", "is", "as", "do", "if", "for", "fun", "val", "var", "when", "while", "object"}


@dataclass
class Method:
    """One public static method of the Java class, with its Javadoc."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    summary: str
    param_docs: dict[str, str] = field(default_factory=dict)
    ret_doc: str = ""
    throws_doc: str = ""


def camel(name: str) -> str:
    """Turn a snake_case word into camelCase."""
    head, *rest = name.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in rest)


def kname(name: str) -> str:
    """Return a Kotlin identifier for a Java parameter name."""
    word = camel(name)
    return f"`{word}`" if word in KEYWORDS else word


def snake(name: str) -> str:
    """Turn a camelCase name into snake_case."""
    return re.sub(r"(?<=[a-z0-9])([A-Z])", lambda m: "_" + m.group(1).lower(), name).lower()


def clean_doc(text: str) -> str:
    """Remove the star margin and the inline tags of a Javadoc comment."""
    lines = [re.sub(r"^\s*\*? ?", "", line) for line in text.strip().splitlines()]
    body = "\n".join(lines)
    body = re.sub(r"\{@link ([^}]+)\}", r"[\1]", body)
    return re.sub(r"\{@code ([^}]+)\}", r"`\1`", body)


def parse_doc(method: Method, doc: str) -> None:
    """Fill the summary and the tag texts of a method from its Javadoc."""
    parts = re.split(r"\n(?=@)", clean_doc(doc))
    method.summary = " ".join(parts[0].split())
    for part in parts[1:]:
        tag, _, rest = part.partition(" ")
        text = " ".join(rest.split())
        if tag == "@param":
            word, _, detail = text.partition(" ")
            method.param_docs[word] = detail
        elif tag == "@return":
            method.ret_doc = text
        elif tag == "@throws":
            method.throws_doc = text


def parse_params(text: str) -> list[tuple[str, str]]:
    """Return the (type, name) pairs of a Java parameter list."""
    pairs = []
    for item in text.split(","):
        words = item.split()
        if words:
            pairs.append((words[0], words[1]))
    return pairs


def parse_java(text: str) -> list[Method]:
    """Return the documented public static methods of the Java class."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*)\*/\s*public static ([\w.\[\]]+) (\w+)\(([^)]*)\)\s*\{",
        re.DOTALL,
    )
    methods = []
    for found in pattern.finditer(text):
        doc, ret, name, params = found.groups()
        method = Method(name, ret, parse_params(" ".join(params.split())), "")
        parse_doc(method, doc)
        methods.append(method)
    return methods


def parse_constants(text: str) -> list[tuple[str, str, str]]:
    """Return (name, value, doc) of the int constants of the Java class."""
    pattern = re.compile(r"/\*\* (.*?) \*/\s*public static final int (\w+) = (\d+);")
    return [(m.group(2), m.group(3), m.group(1)) for m in pattern.finditer(text)]


def kotlin_type(java_type: str) -> str:
    """Map a Java type name to its Kotlin type."""
    if java_type not in KOTLIN_TYPES:
        message = f"no Kotlin type for the Java type {java_type}"
        raise SystemExit(message)
    return KOTLIN_TYPES[java_type]


def result_class(method: Method) -> str | None:
    """Return the name of the result class of an array method, or None."""
    if method.ret in ("double[]", "float[]", "Uncertain[]"):
        base = method.name.removesuffix("Propagate")
        if base not in FIELDS:
            message = f"no field names for {base}"
            raise SystemExit(message)
        return base[:1].upper() + base[1:] + "Result"
    return None


def default_for(method: Method, java_type: str, name: str) -> str:
    """Return the default argument text of a parameter, with a leading ' = ', or ''."""
    if name == "gamma" and java_type == "double":
        return " = 1.4"
    if name == "gamma" and java_type == "float":
        return " = 1.4f"
    if name == "correlation":
        return " = null"
    if java_type == "double[]" and name == "stdDevs" and method.name.endswith("Propagate"):
        return ""
    return ""


def kdoc(method: Method, extra: str = "") -> str:
    """Write the KDoc of a wrapper function."""
    lines = ["/**", f" * {method.summary}{extra}"]
    for _, name in method.params:
        text = method.param_docs.get(name, "input value")
        lines.append(f" * @param {camel(name)} {text}")
    if method.ret_doc:
        lines.append(f" * @return {method.ret_doc}")
    if method.throws_doc:
        lines.append(f" * @throws FluidCompressibleException {method.throws_doc.split(' ', 1)[-1]}")
    lines.append(" */")
    return "\n".join(lines)


def render_function(method: Method) -> str:
    """Write one wrapper function."""
    cls = result_class(method)
    args = ", ".join(
        f"{kname(n)}: {kotlin_type(t)}{default_for(method, t, camel(n))}" for t, n in method.params
    )
    call = f"J.{method.name}({', '.join(kname(n) for _, n in method.params)})"
    if cls is None:
        body = f"    return {call}"
        ret = kotlin_type(method.ret)
    else:
        elem = {"double[]": "Double", "float[]": "Float", "Uncertain[]": "Uncertain"}[method.ret]
        count = len(FIELDS[method.name.removesuffix("Propagate")])
        items = ", ".join(f"r[{i}]" for i in range(count))
        body = f"    val r = {call}\n    return {cls}<{elem}>({items})"
        ret = f"{cls}<{elem}>"
    return f"{kdoc(method)}\nfun {method.name}({args}): {ret} {{\n{body}\n}}\n"


def render_result_class(base: str) -> str:
    """Write the data class of an array result."""
    names = FIELDS[base]
    cls = base[:1].upper() + base[1:] + "Result"
    lines = ["/**", f" * The {len(names)} results of [{base}], each with its own field name."]
    lines += [f" * @property {n} result number {i + 1}" for i, n in enumerate(names)]
    lines += [" * @param T the number type: Double, Float or Uncertain", " */"]
    fields = ", ".join(f"val {n}: T" for n in names)
    lines.append(f"data class {cls}<T>({fields})")
    return "\n".join(lines) + "\n"


def pipeline_input_text() -> str:
    """Write the two functions that make a pipeline input with default arguments."""
    out = []
    for kind, suffix, one, std, viscosity, tstd, pstd in (
        ("Double", "", "1.0", "1.0e-5", "1.0e-5", "288.7", "101325.0"),
        ("Float", "F32", "1.0f", "1.0e-5f", "1.0e-5f", "288.7f", "101325.0f"),
    ):
        del std
        out.append(
            f"/**\n * Make a pipeline input in {kind.lower()} precision, in SI units.\n"
            " * @param sg gas specific gravity (no unit)\n"
            " * @param tAvg average gas temperature (K)\n"
            " * @param length pipe length (m)\n"
            " * @param diameter pipe inner diameter (m)\n"
            " * @param p1 inlet pressure (Pa, absolute)\n"
            " * @param p2 outlet pressure (Pa, absolute)\n"
            " * @param zAvg average compressibility factor (no unit), default 1\n"
            " * @param efficiency pipeline efficiency (no unit), default 1\n"
            " * @param viscosity gas viscosity (Pa s), default 1e-5\n"
            " * @param tStd standard temperature (K), default 288.7\n"
            " * @param pStd standard pressure (Pa), default 101325\n"
            " * @return the input record\n */\n"
            f"fun pipelineInput{suffix}(\n"
            f"    sg: {kind}, tAvg: {kind}, length: {kind}, diameter: {kind},\n"
            f"    p1: {kind}, p2: {kind}, zAvg: {kind} = {one}, efficiency: {kind} = {one},\n"
            f"    viscosity: {kind} = {viscosity},\n"
            f"    tStd: {kind} = {tstd}, pStd: {kind} = {pstd},\n"
            f"): PipelineInput{suffix} =\n"
            f"    PipelineInput{suffix}(\n"
            "        sg, tAvg, length, diameter, p1, p2, zAvg, efficiency, viscosity, tStd, pStd,\n"
            "    )\n"
        )
    return "\n".join(out)


def render_main(methods: list[Method], constants: list[tuple[str, str, str]]) -> str:
    """Write the file Compressible.kt."""
    head = [
        HEAD + '@file:JvmName("Compressible")\n',
        PACKAGE,
        "import com.ricemath.fluidcompressible.FluidCompressible as J\n",
        "import com.ricemath.fluidcompressible.FluidCompressibleException as JException\n",
        "import com.ricemath.fluidcompressible.Measured as JMeasured\n",
        "import com.ricemath.fluidcompressible.PipelineInput as JPipelineInput\n",
        "import com.ricemath.fluidcompressible.PipelineInputF32 as JPipelineInputF32\n",
        "import com.ricemath.fluidcompressible.Uncertain as JUncertain\n",
        "import com.ricemath.fluidcompressible.Warning as JWarning\n",
        "/** A measured number: a value and its standard deviation. */",
        "typealias Measured = JMeasured\n",
        "/** A result with its standard deviation, gradient and warnings. */",
        "typealias Uncertain = JUncertain\n",
        "/** A note on a result that is still complete. */",
        "typealias Warning = JWarning\n",
        "/** The error of a call that fails. */",
        "typealias FluidCompressibleException = JException\n",
        "/** The pipeline input in double precision. */",
        "typealias PipelineInput = JPipelineInput\n",
        "/** The pipeline input in float precision. */",
        "typealias PipelineInputF32 = JPipelineInputF32\n",
    ]
    for name, value, doc in constants:
        head.append(f"/** {doc} */\nconst val {name}: Int = {value}\n")
    classes = sorted({result_class(m) for m in methods if result_class(m)})
    bases = sorted({m.name.removesuffix("Propagate") for m in methods if result_class(m)})
    del classes
    parts = head + [render_result_class(b) for b in bases] + [pipeline_input_text()]
    parts += [render_function(m) for m in methods]
    return "\n".join(parts)


def c_names(headers: Path) -> list[str]:
    """Return the sorted names of the C functions of all headers."""
    names: set[str] = set()
    for path in sorted(headers.glob("*.h")):
        names |= set(re.findall(r"\b(rm_[a-z0-9_]+)\(", path.read_text()))
    return sorted(names)


def java_names(text: str) -> list[str]:
    """Return the sorted C names that the Java class binds."""
    return sorted(set(re.findall(r'"(rm_[a-z0-9_]+)"', text)))


def render_wrapped(names: list[str]) -> str:
    """Write the file WrappedFunctions.kt with the C names that the wrapper calls."""
    rows = ",\n".join(f'    "{n}"' for n in names)
    return (
        f"{HEAD}{PACKAGE}\n"
        "/** The C functions that the Java classes, and so this package, call. */\n"
        f"val WRAPPED_C_FUNCTIONS: List<String> = listOf(\n{rows},\n)\n"
    )


def render_tsv(c_list: list[str], wrapped: list[str]) -> str:
    """Write the file of the C functions with no call in this package."""
    have = set(wrapped)
    return "".join(f"{n}\t{REASON}\n" for n in c_list if n not in have)


def plain_words(text: str) -> dict[str, str]:
    """Map the normalised function name to its In plain words paragraph."""
    out: dict[str, str] = {}
    current = None
    for line in text.splitlines():
        header = re.match(r"#{2,6}\s+`?([A-Za-z_][A-Za-z0-9_]*)", line)
        if header:
            current = header.group(1)
        elif current and line.startswith("**In plain words:**"):
            out[current.lower().replace("_", "")] = line.strip()
            current = None
    return out


def crate_functions(text: str) -> list[str]:
    """Return the public function names that the crate root re-exports."""
    names: list[str] = []
    for found in re.finditer(r"pub use \w+::(\{[^}]*\}|\w+);", text):
        words = re.findall(r"\w+", found.group(1))
        names += [w for w in words if re.fullmatch(r"[a-z][a-z0-9_]*", w)]
    return names


def unit_of(text: str) -> str:
    """Return the unit in the last parentheses of a doc text, or an empty text."""
    found = re.search(r"\(([^()]*)\)\s*$", text.strip())
    if found:
        return found.group(1)
    for word in ("radian", "code"):
        if word in text:
            return word
    return "no unit stated"


def table_rows(methods: list[Method]) -> list[str]:
    """Write one table line for each function name."""
    by_name: dict[str, list[Method]] = {}
    for m in methods:
        by_name.setdefault(m.name, []).append(m)
    rows = ["| Function | Inputs | Result | Forms |", "| --- | --- | --- | --- |"]
    for name, group in by_name.items():
        if name.endswith("Propagate") and name.removesuffix("Propagate") in by_name:
            continue
        plain = next((m for m in group if "double" in m.ret or m.ret == "int"), group[0])
        kinds = {t for m in group for t, _ in m.params} | {m.ret for m in group}
        forms = ["`Double`"]
        if "float" in kinds or "float[]" in kinds or "PipelineInputF32" in kinds:
            forms.append("`Float`")
        if "Measured" in kinds or "Uncertain" in kinds or "Uncertain[]" in kinds:
            forms.append("`Measured`")
        ins = ", ".join(
            f"`{camel(n)}`" + (f" ({u})" if (u := unit_of(plain.param_docs.get(n, ""))) else "")
            for _, n in plain.params
        )
        res = plain.ret_doc or "see the function"
        cls = result_class(plain)
        text = f"fields of `{cls}`: {', '.join(FIELDS[name])}" if cls else res
        rows.append(f"| `{name}` | {ins or 'none'} | {text} | {', '.join(forms)} |")
        if name + "Propagate" in by_name:
            rows[-1] = rows[-1][:-1] + "and `Propagate` |"
    return rows


def sections(methods: list[Method]) -> str:
    """Write one section for each function that the page documents; also the skip line."""
    ref = plain_words(PAGES_REF.read_text())
    funcs = crate_functions(LIB_RS.read_text())
    have = {m.name.lower() for m in methods}
    out: list[str] = []
    skipped: list[str] = []
    done: set[str] = set()
    for fn in funcs:
        key = fn.replace("_", "")
        if key in have and key in ref and key not in done:
            done.add(key)
            real = next(m.name for m in methods if m.name.lower() == key)
            out.append(f"### {real}\n\n{ref[key]}\n")
        elif key not in done:
            skipped.append(fn)
    skip = "Not in this language: " + ", ".join(skipped) if skipped else ""
    return "\n".join(out) + ("\n" + skip + "\n" if skip else "")


def render_page_region(methods: list[Method]) -> str:
    """Write the text between the two marker comments of the page."""
    table = "\n".join(table_rows(methods))
    return f"{BEGIN}\n\n{table}\n\n## Function details\n\n{sections(methods)}\n{END}"


def replace_region(page: str, region: str) -> str:
    """Put the region between the markers of the page; add it at the marker line when new."""
    if BEGIN in page and END in page:
        start = page.index(BEGIN)
        stop = page.index(END) + len(END)
        return page[:start] + region + page[stop:]
    message = "kotlin/README.md has no function table markers"
    raise SystemExit(message)


def outputs() -> dict[Path, str]:
    """Return every generated file with its text."""
    java_text = JAVA.read_text()
    methods = parse_java(java_text)
    constants = parse_constants(java_text)
    wrapped = java_names(java_text)
    files = {
        OUT / "Compressible.kt": render_main(methods, constants),
        OUT / "WrappedFunctions.kt": render_wrapped(wrapped),
        TSV: render_tsv(c_names(HEADERS), wrapped),
    }
    files[PAGE] = replace_region(PAGE.read_text(), render_page_region(methods))
    return files


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    files = outputs()
    if argv == ["--check"]:
        stale = [
            str(p.relative_to(ROOT))
            for p, t in files.items()
            if not p.is_file() or p.read_text() != t
        ]
        for name in stale:
            sys.stderr.write(f"gen_kotlin: {name} differs; run tools/gen_kotlin.py\n")
        return 1 if stale else 0
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

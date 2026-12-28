"""Write the Java and C# bindings of the nozzle, compressor-work and pipeline functions.

Reads capi/include/ricemath_fluid_compressible_nozzle_pipeline.h (the pipe flow header holds
the functions that the bindings already have). Writes, never by hand:
  csharp/src/Native.NozzlePipeline.cs, csharp/src/Compressible.NozzlePipeline.cs,
  the block between the two GENERATED markers in java/.../FluidCompressible.java,
  and the function sections of java/README.md and csharp/README.md.
The "In plain words" paragraph is copied from docs/pages/functions.md when it has one.
Run from the repository root: python3 -I tools/capi/gen_nozzle_pipeline_bindings.py
Standard library only.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from gen_kotlin import camel
from gen_vb_page import pascal

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_fluid_compressible_nozzle_pipeline.h"
JAVA = ROOT / "java/src/main/java/com/ricemath/fluidcompressible/FluidCompressible.java"
JAVA_README = ROOT / "java/README.md"
CS_README = ROOT / "csharp/README.md"
CS_NATIVE = ROOT / "csharp/src/Native.NozzlePipeline.cs"
CS_API = ROOT / "csharp/src/Compressible.NozzlePipeline.cs"
FUNCTIONS = ROOT / "docs/pages/functions.md"
BEGIN = "    // BEGIN GENERATED nozzle-pipeline (tools/capi/gen_nozzle_pipeline_bindings.py)"
END = "    // END GENERATED nozzle-pipeline"

# Input name: (meaning, unit)
PARAMS = {
    "mach": (
        "the flow speed divided by the speed of sound; finite and at least 0",
        "no unit",
    ),
    "k": (
        "the ratio of specific heats of the gas; finite and greater than 1",
        "no unit",
    ),
    "r": ("the specific gas constant", "J/(kg K)"),
    "area": ("the flow area", "m^2"),
    "p0": ("the stagnation pressure", "Pa"),
    "t0": ("the stagnation temperature", "K"),
    "throat_area": ("the throat area", "m^2"),
    "mdot": ("the mass flow", "kg/s"),
    "area_ratio": ("the exit area over the throat area", "no unit"),
    "ambient_pressure_ratio": (
        "the ambient pressure over the stagnation pressure",
        "no unit",
    ),
    "coefficient": ("the thrust coefficient", "no unit"),
    "thrust_coefficient": ("the thrust coefficient", "no unit"),
    "characteristic_velocity": ("the characteristic velocity", "m/s"),
    "back_pressure": ("the pressure outside the exit plane", "Pa"),
    "discharge_coefficient": ("the discharge coefficient", "no unit"),
    "back_pressure_ratio": (
        "the back pressure over the stagnation pressure",
        "no unit",
    ),
    "p1": ("the inlet pressure", "Pa"),
    "p2": ("the outlet pressure", "Pa"),
    "t": ("the gas temperature", "K"),
    "t1": ("the inlet temperature", "K"),
    "z": ("the compressibility factor", "no unit"),
    "eta": ("the isentropic efficiency", "no unit"),
    "eta_p": ("the polytropic efficiency", "no unit"),
    "eta_s": ("the isentropic efficiency", "no unit"),
    "n": ("the polytropic exponent", "no unit"),
    "pressure_ratio": ("the pressure ratio p2/p1", "no unit"),
    "work_per_mol": ("the work per mole of gas", "J/mol"),
    "molar_flow": ("the molar flow", "mol/s"),
    "molar_mass": ("the molar mass", "kg/mol"),
    "mass_flow": ("the mass flow", "kg/s"),
    "q": ("the volume flow at the standard state", "m^3/s"),
    "formula": (
        (
            "the formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, "
            "3 Spitzglass high pressure, 4 Oliphant, 5 Fritzsche, 6 "
            "Muller, 7 IGT"
        ),
        "code",
    ),
    "input": (
        "the pipeline input record with the gas, the pipe and the standard state",
        "see the record",
    ),
}

# Function: (result words, doc words of the returned numbers when it returns many, plain words
# if none in functions.md)
RESULTS = {
    "nozzle_mass_flow_parameter": "The mass flow parameter at the Mach number (no unit).",
    "nozzle_choked_flow_parameter": "The mass flow parameter at Mach 1 (no unit).",
    "nozzle_mass_flow": "The mass flow (kg/s).",
    "nozzle_choked_mass_flow": "The mass flow of the choked throat (kg/s).",
    "nozzle_throat_area_for_mass_flow": (
        "The throat area that passes the mass flow when choked (m^2)."
    ),
    "nozzle_critical_pressure_ratio": (
        "The critical pressure ratio, the throat pressure over the "
        "stagnation pressure at which the throat chokes (no unit)."
    ),
    "nozzle_thrust_coefficient": "The thrust coefficient (no unit).",
    "nozzle_thrust": "The thrust (N).",
    "nozzle_characteristic_velocity": "The characteristic velocity (m/s).",
    "nozzle_specific_impulse": "The specific impulse (s).",
    "nozzle_discharge_mass_flow": (
        "2 numbers in this order: mass flow (kg/s), choked flag (1.0 or 0.0)."
    ),
    "nozzle_pressure_ratios": (
        "3 numbers in this order: r1, r2, r3, the exit pressure ratios p/p0 (no unit)."
    ),
    "nozzle_shock_location": (
        "4 numbers in this order: shock Mach number, shock area "
        "ratio, exit Mach number, total pressure ratio."
    ),
    "nozzle_regime": (
        "An int code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded."
    ),
    "isothermal_work_compression": "The isothermal work per mole (J/mol).",
    "isentropic_work_compression": "The isentropic work per mole (J/mol).",
    "isentropic_t_rise_compression": "The temperature rise (K).",
    "polytropic_exponent": "The polytropic exponent (no unit).",
    "polytropic_efficiency_from_exponent": "The polytropic efficiency (no unit).",
    "isentropic_efficiency_from_polytropic": "The isentropic efficiency (no unit).",
    "polytropic_efficiency_from_isentropic": "The polytropic efficiency (no unit).",
    "compression_power": "The power (W).",
    "compression_power_mass": "The power (W).",
    "pipeline_flow": "The volume flow at the standard state (m^3/s).",
    "pipeline_flow_all": "8 flows (m^3/s) in the order of the formula codes 0 to 7.",
    "pipeline_inlet_pressure": "The inlet pressure (Pa).",
    "pipeline_outlet_pressure": "The outlet pressure (Pa).",
    "pipeline_length": "The pipe length (m).",
    "pipeline_diameter": "The pipe inner diameter (m).",
}
COUNTS = {
    "nozzle_discharge_mass_flow": 2,
    "nozzle_pressure_ratios": 3,
    "nozzle_shock_location": 4,
    "pipeline_flow_all": 8,
}

PLAIN = {
    "nozzle_mass_flow_parameter": (
        "Gives the mass flow parameter of a nozzle at a Mach number. "
        "You need it to find the mass flow from the tank state."
    ),
    "nozzle_choked_flow_parameter": (
        "Gives the mass flow parameter of a nozzle at Mach 1. It is "
        "the largest value that the throat can pass."
    ),
    "nozzle_mass_flow": (
        "Gives the mass flow through a nozzle section from its area, Mach number and tank state."
    ),
    "nozzle_choked_mass_flow": (
        "Gives the mass flow of a choked throat from its area and the tank state."
    ),
    "nozzle_throat_area_for_mass_flow": (
        "Gives the throat area that passes a wanted mass flow when the throat is choked."
    ),
    "nozzle_critical_pressure_ratio": (
        "Gives the pressure ratio at which the throat of a nozzle chokes."
    ),
    "nozzle_thrust_coefficient": (
        "Gives the thrust coefficient of a nozzle from its area "
        "ratio, the ambient pressure ratio and the gas."
    ),
    "nozzle_thrust": (
        "Gives the thrust of a nozzle from the throat area, the tank "
        "pressure and the thrust coefficient."
    ),
    "nozzle_characteristic_velocity": (
        "Gives the characteristic velocity of a rocket nozzle from "
        "the tank temperature and the gas."
    ),
    "nozzle_specific_impulse": (
        "Gives the specific impulse of a rocket nozzle from the "
        "thrust coefficient and the characteristic velocity."
    ),
    "nozzle_discharge_mass_flow": (
        "Gives the mass flow through a nozzle for a back pressure, "
        "with a discharge coefficient, and tells if the throat is "
        "choked."
    ),
}

FIELDS = [
    "Sg",
    "TAvg",
    "Length",
    "Diameter",
    "P1",
    "P2",
    "ZAvg",
    "Efficiency",
    "Viscosity",
    "TStd",
    "PStd",
]
DOC_PLAIN = re.compile(r"^#{2,6}\s+`?([A-Za-z_][A-Za-z0-9_]*)")


def parse(text: str) -> dict[str, list[tuple[str, str]]]:
    """Parse function names and parameter declarations from the C header."""
    funcs = {}
    for m in re.finditer(r"int32_t rm_comp_(\w+)\(([^;]*)\);", text):
        name, raw = m.group(1), m.group(2)
        params = []
        for raw_part in raw.split(", "):
            part = raw_part.strip()
            decl, ident = part.rsplit(" ", 1)
            params.append(
                (
                    decl.replace("const ", "").strip()
                    + (" *" if ident.startswith("*") else ""),
                    ident.lstrip("*"),
                )
            )
        funcs[name] = params
    return funcs


def plain_words() -> dict[str, str]:
    """Collect the plain-language descriptions from the function reference."""
    out, cur = {}, None
    for line in FUNCTIONS.read_text().splitlines():
        h = DOC_PLAIN.match(line)
        if h:
            cur = h.group(1)
        elif cur and line.startswith("**In plain words:**"):
            out[cur] = line.strip()
            cur = None
    return out


def split(params: list[tuple[str, str]]) -> tuple[list[tuple[str, str]], str]:
    """Return (scalar inputs, out kind) for a header function."""
    ins = [p for p in params if p[1] not in ("out", "detail")]
    out = next(p for p in params if p[1] == "out")
    return ins, out[0]


def build(funcs: dict[str, list[tuple[str, str]]]) -> dict[str, list[tuple[str, str]]]:
    """Select the double-precision declarations as the base function set."""
    return {n: p for n, p in funcs.items() if not n.endswith("_f32")}


def java_params(ins: list[tuple[str, str]], *, single: bool) -> str:
    """Render the Java parameter declarations."""
    parts = []
    for decl, ident in ins:
        if decl.startswith("rm_comp_pipeline_input"):
            parts.append(
                ("PipelineInputF32 " if single else "PipelineInput ") + "input"
            )
        elif decl == "int32_t":
            parts.append("int " + camel(ident))
        else:
            parts.append(("float " if single else "double ") + camel(ident))
    return ", ".join(parts)


def doc_lines(
    _name: str, ins: list[tuple[str, str]], *, single: bool, indent: str
) -> list[str]:
    """Render the Java parameter documentation."""
    out = []
    for _decl, ident in ins:
        if single:
            out.append(
                f"{indent}@param {camel(ident)} input value, as in the double form"
            )
        else:
            meaning, unit = PARAMS[ident]
            out.append(f"{indent}@param {camel(ident)} {meaning} ({unit})")
    return out


def java_ret(name: str, _out_kind: str, *, single: bool) -> str:
    """Choose the Java return type for the scalar or array output."""
    if name == "nozzle_regime":
        return "int"
    kind = "float" if single else "double"
    return kind + ("[]" if name in COUNTS else "")


JAVA_PRELUDE = [
    (
        "    private static MethodHandle pipelineHandle(String "
        "symbol, boolean single, boolean hasFormula, boolean hasQ) {"
    ),
    (
        "        java.lang.foreign.MemoryLayout number = single ? "
        "ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;"
    ),
    "        List<java.lang.foreign.MemoryLayout> layouts = new ArrayList<>();",
    "        if (hasFormula) layouts.add(ValueLayout.JAVA_INT);",
    "        layouts.add(ValueLayout.ADDRESS);",
    "        if (hasQ) layouts.add(number);",
    "        layouts.add(ValueLayout.ADDRESS);",
    "        layouts.add(ValueLayout.ADDRESS);",
    (
        "        return NativeLibrary.bind(symbol, "
        "FunctionDescriptor.of(ValueLayout.JAVA_INT, "
        "layouts.toArray(new java.lang.foreign.MemoryLayout[0])));"
    ),
    "    }",
    "",
    (
        "    private static Object pipelineCall(MethodHandle handle, "
        "boolean single, int count, Integer formula,"
    ),
    "            double[] fields, Double q) {",
    "        try (Arena arena = Arena.ofConfined()) {",
    "            long width = single ? 4L : 8L;",
    "            MemorySegment input = arena.allocate(width * fields.length, 8);",
    "            for (int i = 0; i < fields.length; i++) {",
    "                if (single) input.setAtIndex(ValueLayout.JAVA_FLOAT, i, (float) fields[i]);",
    "                else input.setAtIndex(ValueLayout.JAVA_DOUBLE, i, fields[i]);",
    "            }",
    "            MemorySegment out = arena.allocate(width * count, 8);",
    "            MemorySegment detail = arena.allocate(208, 8);",
    "            List<Object> args = new ArrayList<>();",
    "            if (formula != null) args.add(formula);",
    "            args.add(input);",
    "            if (q != null) args.add(single ? (Object) (float) q.doubleValue() : (Object) q);",
    "            args.add(out);",
    "            args.add(detail);",
    "            int status = (int) NativeLibrary.invoke(handle, args.toArray());",
    "            if (status != 0) throw new FluidCompressibleException(status, detail);",
    (
        "            return single ? "
        "out.toArray(ValueLayout.JAVA_FLOAT) : "
        "out.toArray(ValueLayout.JAVA_DOUBLE);"
    ),
    "        }",
    "    }",
    "",
    "    private static int computeInt(MethodHandle handle, Object... inputs) {",
    "        try (Arena arena = Arena.ofConfined()) {",
    "            MemorySegment out = arena.allocate(ValueLayout.JAVA_INT);",
    "            MemorySegment detail = arena.allocate(208, 8);",
    "            List<Object> args = new ArrayList<>(List.of(inputs));",
    "            args.add(out);",
    "            args.add(detail);",
    "            int status = (int) NativeLibrary.invoke(handle, args.toArray());",
    "            if (status != 0) throw new FluidCompressibleException(status, detail);",
    "            return out.get(ValueLayout.JAVA_INT, 0);",
    "        }",
    "    }",
    "",
]


def java_body(
    name: str, ins: list[tuple[str, str]], *, single: bool, const: str, count: int
) -> str:
    """Render the Java native invocation and result conversion."""
    num = "float" if single else "double"
    args = ", ".join(
        camel(i) for d, i in ins if not d.startswith("rm_comp_pipeline_input")
    )
    if any(d.startswith("rm_comp_pipeline_input") for d, _ in ins):
        q = "Double.valueOf(q)" if any(i == "q" for _, i in ins) else "null"
        formula = (
            "Integer.valueOf(formula)"
            if any(i == "formula" for _, i in ins)
            else "null"
        )
        call = (
            f"pipelineCall({const}, {str(single).lower()}, {count}, "
            f"{formula}, input.fields(), {q})"
        )
        return (
            f"        return (({num}[]) {call})[0];"
            if count == 1
            else f"        return ({num}[]) {call};"
        )
    if name == "nozzle_regime":
        return f"        return computeInt({const}, {args});"
    if count > 1:
        return (
            "        return "
            f"{('computeMany32' if single else 'computeMany')}"
            "("
            f"{const}"
            ", "
            f"{count}"
            ", "
            f"{args}"
            ");"
        )
    return (
        f"        return compute({const}, {str(single).lower()}, {args}).{num}Value();"
    )


def java_function(name: str, params: list[tuple[str, str]]) -> list[str]:
    """Render both Java precision variants of one function."""
    lines = []
    ins, out_kind = split(params)
    pipeline = any(d.startswith("rm_comp_pipeline_input") for d, _ in ins)
    count = COUNTS.get(name, 1)
    title = name.replace("_", " ")
    for single in (False, True):
        suffix = "_f32" if single else ""
        sym = f"rm_comp_{name}{suffix}"
        const = f"H_{name.upper()}{suffix.upper()}"
        if pipeline:
            has_q = any(i == "q" for _, i in ins)
            has_f = any(i == "formula" for _, i in ins)
            lines.append(
                "    private static final MethodHandle "
                f"{const}"
                ' = pipelineHandle("'
                f"{sym}"
                '", '
                f"{str(single).lower()}"
                ", "
                f"{str(has_f).lower()}"
                ", "
                f"{str(has_q).lower()}"
                ");"
            )
        else:
            lines.append(
                "    private static final MethodHandle "
                f"{const}"
                ' = NativeLibrary.bindCompute("'
                f"{sym}"
                '", '
                f"{str(single).lower()}"
                ", "
                f"{len(ins)}"
                ", false);"
            )
        lines.extend(
            (
                "    /**",
                f"     * Computes {title} in {'float' if single else 'double'} precision."
                + (" See the double form for the units." if single else ""),
            )
        )
        lines += doc_lines(name, ins, single=single, indent="     * ")
        result = RESULTS[name].rstrip(".")
        lines.append(
            f"     * @return {result[:1].lower() + result[1:]}"
            if not single
            else "     * @return computed value" + ("s" if name in COUNTS else "")
        )
        if not single:
            lines.append(
                "     * @throws FluidCompressibleException if the native "
                "call rejects the inputs or cannot produce a value"
            )
        lines.append("     */")
        ret = java_ret(name, out_kind, single=single)
        lines.extend(
            (
                f"    public static {ret} {camel(name)}({java_params(ins, single=single)}) {{",
                java_body(name, ins, single=single, const=const, count=count),
                "    }",
            )
        )
    return lines


def java_block(base: dict[str, list[tuple[str, str]]]) -> str:
    """Join the generated Java helpers and function declarations."""
    lines = [BEGIN, "", *JAVA_PRELUDE]
    for name, params in base.items():
        lines += java_function(name, params)
    lines += ["", END]
    return "\n".join(lines) + "\n"


def cs_type(decl: str, *, single: bool) -> str:
    """Map a C declaration to its managed C# type."""
    if decl.startswith("rm_comp_pipeline_input"):
        return "PipelineInputF32" if single else "PipelineInput"
    if decl == "int32_t":
        return "int"
    return "float" if single else "double"


def cs_native(base: dict[str, list[tuple[str, str]]]) -> str:
    """Render the C# native function declarations."""
    out = [
        "using System.Runtime.InteropServices;",
        "",
        "namespace RiceMath.FluidCompressible;",
        "",
    ]
    out += [
        "[StructLayout(LayoutKind.Sequential)]",
        "internal struct NativePipelineInput",
        "{",
    ]
    fields = FIELDS
    out += [f"    public double {f};" for f in fields]
    out += [
        "}",
        "",
        "[StructLayout(LayoutKind.Sequential)]",
        "internal struct NativePipelineInputF32",
        "{",
    ]
    out += [f"    public float {f};" for f in fields]
    out += ["}", "", "internal static partial class Native", "{"]
    entries = []
    for name, params in base.items():
        ins, _ = split(params)
        for single in (False, True):
            args = []
            for d, i in ins:
                if d.startswith("rm_comp_pipeline_input"):
                    args.append(
                        "in NativePipelineInputF32 input"
                        if single
                        else "in NativePipelineInput input"
                    )
                else:
                    args.append(f"{cs_type(d, single=single)} {camel(i)}")
            if name == "nozzle_regime":
                res = "out int result"
            elif name in COUNTS:
                res = f"ref {'float' if single else 'double'} result"
            else:
                res = f"out {'float' if single else 'double'} result"
            sig = ", ".join([*args, res, "ref NativeDetail detail"])
            entries.append(
                "    [LibraryImport(Library), UnmanagedCallConv(CallConvs = "
                "[typeof(System.Runtime.CompilerServices.CallConvCdecl)])]\n"
                f"    internal static partial int rm_comp_{name}{'_f32' if single else ''}({sig});"
            )
    out.append("\n".join(entries))
    out += ["}", ""]
    return "\n".join(out)


def cs_api(base: dict[str, list[tuple[str, str]]]) -> str:
    """Render the C# public wrapper methods."""
    out = [
        "namespace RiceMath.FluidCompressible;",
        "",
        (
            "/// <summary>The pipeline input of the double functions: "
            "gas, pipe and standard state, in SI units.</summary>"
        ),
        (
            "public readonly record struct PipelineInput(double Sg, "
            "double TAvg, double Length, double Diameter, double P1, "
            "double P2, double ZAvg, double Efficiency, double "
            "Viscosity, double TStd, double PStd)"
        ),
        "{",
        (
            "    /// <summary>Makes an input with the defaults: Z 1, "
            "efficiency 1, viscosity 1e-5 Pa s, standard state 288.7 K "
            "and 101325 Pa.</summary>"
        ),
        (
            "    public static PipelineInput Create(double sg, double "
            "tAvg, double length, double diameter, double p1, double p2) "
            "=>"
        ),
        "        new(sg, tAvg, length, diameter, p1, p2, 1.0, 1.0, 1.0e-5, 288.7, 101325.0);",
        "    internal NativePipelineInput ToNative() => new() { "
        + ", ".join(f"{f} = {f}" for f in FIELDS)
        + " };",
        "}",
        "",
        (
            "/// <summary>The pipeline input of the float functions: "
            "gas, pipe and standard state, in SI units.</summary>"
        ),
        (
            "public readonly record struct PipelineInputF32(float Sg, "
            "float TAvg, float Length, float Diameter, float P1, float "
            "P2, float ZAvg, float Efficiency, float Viscosity, float "
            "TStd, float PStd)"
        ),
        "{",
        (
            "    /// <summary>Makes an input with the defaults: Z 1, "
            "efficiency 1, viscosity 1e-5 Pa s, standard state 288.7 K "
            "and 101325 Pa.</summary>"
        ),
        (
            "    public static PipelineInputF32 Create(float sg, float "
            "tAvg, float length, float diameter, float p1, float p2) =>"
        ),
        "        new(sg, tAvg, length, diameter, p1, p2, 1.0f, 1.0f, 1.0e-5f, 288.7f, 101325.0f);",
        "    internal NativePipelineInputF32 ToNative() => new() { "
        + ", ".join(f"{f} = {f}" for f in FIELDS)
        + " };",
        "}",
        "",
        "public static partial class Compressible",
        "{",
    ]
    for name, params in base.items():
        ins, _ = split(params)
        pipeline = any(d.startswith("rm_comp_pipeline_input") for d, _ in ins)
        count = COUNTS.get(name, 1)
        for single in (False, True):
            num = "float" if single else "double"
            ret = (
                "int"
                if name == "nozzle_regime"
                else num + ("[]" if name in COUNTS else "")
            )
            sig = ", ".join(f"{cs_type(d, single=single)} {camel(i)}" for d, i in ins)
            call_args = [
                "in native" if d.startswith("rm_comp_pipeline_input") else camel(i)
                for d, i in ins
            ]
            sym = f"rm_comp_{name}{'_f32' if single else ''}"
            result = RESULTS[name].rstrip(".")
            out.extend(
                (
                    ("    /// <summary>Calls <c>"
                    f"{sym}"
                    '</c>; throws <see cref="FluidCompressibleException"/> on an error. '
                    f"{result}"
                    ".</summary>"),
                    f"    public static {ret} {pascal(name)}({sig})",
                    "    {",
                    "        var detail = default(NativeDetail);",
                )
            )
            if pipeline:
                out.append("        var native = input.ToNative();")
            if name in COUNTS:
                out.append(f"        var result = new {num}[{count}];")
                call_args.append("ref result[0]")
            elif name == "nozzle_regime":
                call_args.append("out int result")
            else:
                call_args.append(f"out {num} result")
            call_args.append("ref detail")
            out.extend(
                (
                    f"        Check(Native.{sym}({', '.join(call_args)}), in detail);",
                    "        return result;",
                    "    }",
                )
            )
    out += ["}", ""]
    return "\n".join(out)


def section(
    name: str, params: list[tuple[str, str]], plain: str, lang: str
) -> tuple[list[str], str]:
    """Build the documentation lines and heading for one function."""
    ins, _ = split(params)
    java = lang == "java"
    fn = camel(name) if java else pascal(name)
    count = COUNTS.get(name, 1)

    def sig(*, single: bool) -> str:
        """Return sig."""
        if java:
            return java_params(ins, single=single)
        return ", ".join(f"{cs_type(d, single=single)} {camel(i)}" for d, i in ins)

    def ret(*, single: bool) -> str:
        """Return ret."""
        num = "float" if single else "double"
        if name == "nozzle_regime":
            return "int"
        return num + ("[]" if count > 1 else "")

    lines = [
        f"### {fn}",
        "",
        (
            "`"
            f"{fn}"
            "("
            f"{sig(single=False)}"
            ")` → `"
            f"{ret(single=False)}"
            "`; the `float` form `"
            f"{fn}"
            "("
            f"{sig(single=True)}"
            ")` → `"
            f"{ret(single=True)}"
            "`."
        ),
        "",
    ]
    lines += [plain, "", "**Inputs:**"]
    for _d, i in ins:
        meaning, unit = PARAMS[i]
        lines.append(f"- `{camel(i)}` ({unit}): {meaning}.")
    lines += ["", f"**Result:** {RESULTS[name]}", ""]
    return lines, fn


EXAMPLE_ARGS = {
    "mach": "1.0",
    "k": "1.4",
    "r": "287.05",
    "area": "1.0e-3",
    "p0": "1.0e6",
    "t0": "300.0",
    "throat_area": "1.0e-3",
    "mdot": "2.0",
    "area_ratio": "2.0",
    "ambient_pressure_ratio": "0.1",
    "coefficient": "1.5",
    "thrust_coefficient": "1.5",
    "characteristic_velocity": "1000.0",
    "back_pressure": "6.0e5",
    "discharge_coefficient": "0.9",
    "back_pressure_ratio": "0.5",
    "p1": "1.0e5",
    "p2": "1.0e6",
    "t": "300.0",
    "t1": "300.0",
    "z": "1.0",
    "eta": "0.78",
    "eta_p": "0.78",
    "eta_s": "0.75",
    "n": "1.5",
    "pressure_ratio": "10.0",
    "work_per_mol": "5000.0",
    "molar_flow": "10.0",
    "molar_mass": "0.029",
    "mass_flow": "1.0",
    "q": "30.0",
    "formula": "0",
}


def example(name: str, params: list[tuple[str, str]], lang: str) -> list[str]:
    """Render the example call for the selected language."""
    ins, _ = split(params)
    args = []
    for d, i in ins:
        if d.startswith("rm_comp_pipeline_input"):
            args.append("input")
        else:
            args.append(EXAMPLE_ARGS[i])
    pipe = any(d.startswith("rm_comp_pipeline_input") for d, _ in ins)
    count = COUNTS.get(name, 1)
    if lang == "java":
        pre = (
            "PipelineInput input = PipelineInput.of(0.693, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6);\n"
            if pipe
            else ""
        )
        ret = (
            "int" if name == "nozzle_regime" else "double" + ("[]" if count > 1 else "")
        )
        return [
            "**Example:**",
            "```java",
            (
                pre
                + f"{ret} result = FluidCompressible.{camel(name)}({', '.join(args)});"
            ).rstrip(),
            "```",
            "",
        ]
    pre = (
        "var input = PipelineInput.Create(0.693, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6);\n"
        if pipe
        else ""
    )
    return [
        "**Example:**",
        "```csharp",
        (
            pre + f"var result = Compressible.{pascal(name)}({', '.join(args)});"
        ).rstrip(),
        "```",
        "",
    ]


def readme_sections(
    base: dict[str, list[tuple[str, str]]], words: dict[str, str], lang: str
) -> str:
    """Join the generated function documentation sections."""
    out = []
    for name, params in base.items():
        plain = words.get(name) or "**In plain words:** " + PLAIN[name]
        lines, _ = section(name, params, plain, lang)
        lines += example(name, params, lang)
        out += lines
    return "\n".join(out)


def update_readme(
    path: Path,
    base: dict[str, list[tuple[str, str]]],
    words: dict[str, str],
    lang: str,
    anchor: str,
) -> None:
    """Return update readme."""
    text = path.read_text()
    # drop old sections of these functions, then insert the new ones before the anchor
    names = [camel(n) if lang == "java" else pascal(n) for n in base]
    for fn in names:
        text = re.sub(rf"(?ms)^### {fn}\n.*?(?=^#{{2,3}} )", "", text)
    new = readme_sections(base, words, lang) + "\n"
    at = text.index(anchor)
    text = text[:at] + new + text[at:]

    def fix(m: re.Match[str]) -> str:
        """Return fix."""
        raw = m.group(1).strip()
        end = "." if raw.endswith(".") else ""
        items = [x.strip() for x in raw.rstrip(".").split(",")]
        keep = [x for x in items if x not in base]
        return "Not in this language: " + ", ".join(keep) + end

    text = re.sub(r"(?m)^Not in this language:\s*(.+)$", fix, text)
    path.write_text(text)


def main() -> None:
    """Run the generator or checker."""
    funcs = parse(HEADER.read_text())
    base = build(funcs)
    words = plain_words()
    # Java
    jt = JAVA.read_text()
    block = java_block(base)
    if BEGIN in jt:
        head = jt[: jt.index(BEGIN)]
        tail = jt[jt.index(END) + len(END) :].lstrip("\n")
        jt = head + block + "\n" + tail if tail.strip() else head + block + "}\n"
    else:
        last = jt.rstrip().rfind("}")
        jt = jt[:last].rstrip("\n") + "\n\n" + block + "}\n"
    JAVA.write_text(jt)
    CS_NATIVE.write_text(cs_native(base))
    CS_API.write_text(cs_api(base))
    update_readme(JAVA_README, base, words, "java", "## Native utility methods")
    cs_text = CS_README.read_text()
    at = cs_text.index("### ErrorKindName")
    anchor_at = cs_text.rfind("\n## ", 0, at) + 1
    update_readme(
        CS_README,
        base,
        words,
        "csharp",
        cs_text[anchor_at : cs_text.index("\n", anchor_at)],
    )
    print(f"wrote {len(base)} functions")


if __name__ == "__main__":
    main()

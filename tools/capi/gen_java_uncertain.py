"""Generate the Java uncertain overloads and Propagate methods of FluidCompressible.

Reads capi/include/ricemath_fluid_compressible_uncertain_calls.h (the _u declarations give the
input names and the branch code) and rewrites the block between the BEGIN and END markers in
java/src/main/java/com/ricemath/fluidcompressible/FluidCompressible.java. Run it from the
repository root: python3 tools/capi/gen_java_uncertain.py
"""

import re
import sys
from pathlib import Path

HEADER = Path("capi/include/ricemath_fluid_compressible_uncertain_calls.h")
HEADER_X28 = Path("capi/include/ricemath_fluid_compressible_uncertain_x28.h")
# Record functions: K outputs in the order of the plain result (ricemath_fluid_compressible_x28.h).
RECORDS = {
    "rm_comp_conical_shock_flow_taylor_maccoll": [
        "cone_angle",
        "surface_mach",
        "surface_pressure_ratio",
    ],
    "rm_comp_shock_polar_velocity": ["u", "v"],
    "rm_comp_shock_polar_pressure": ["deflection", "pressure_ratio"],
    "rm_comp_oblique_shock_regular_reflection": [
        "deflection",
        "intermediate_mach",
        "reflected_wave_angle",
        "wall_angle",
        "downstream_mach",
        "pressure_ratio",
    ],
    "rm_comp_vibrational_normal_shock": [
        "pressure_ratio",
        "density_ratio",
        "temperature_ratio",
    ],
}
TARGET = Path(
    "java/src/main/java/com/ricemath/fluidcompressible/FluidCompressible.java"
)
BEGIN = "    // BEGIN GENERATED UNCERTAIN (tools/capi/gen_java_uncertain.py; do not edit by hand)"
END = "    // END GENERATED UNCERTAIN"

HELPER = (
    "\n    private static final MethodHandle[] NO_HANDLES = "
    "new MethodHandle[0];\n\n    private static "
    "FluidCompressibleException bad(int status, String "
    "field, String reason) {\n        return new "
    "FluidCompressibleException(status, field, reason);\n    "
    "}\n\n    private static Uncertain[] "
    "propagateRecord(MethodHandle handle, String[] outputs, "
    "String[] inputs,\n            double[] values, double[] "
    "stdDevs, double[][] correlation, boolean branch, int "
    "code) {\n        int n = inputs.length;\n        int k = "
    "outputs.length;\n        if (values == null || stdDevs "
    "== null) {\n            throw bad(4, values == null ? "
    '"values" : "std_devs", "the array is null");\n        '
    "}\n        if (values.length != n) {\n            throw "
    'bad(1, "values", "expected " + n + " values, found " + '
    "values.length);\n        }\n        if (stdDevs.length "
    '!= n) {\n            throw bad(1, "std_devs", "expected '
    '" + n + " standard deviations, found " + '
    "stdDevs.length);\n        }\n        double[] flat = "
    "null;\n        if (correlation != null) {\n            "
    "flat = new double[n * n];\n            if "
    "(correlation.length != n) {\n                throw "
    'bad(8, "correlation", "expected " + n + " rows, found '
    '" + correlation.length);\n            }\n            for '
    "(int i = 0; i < n; i++) {\n                if "
    "(correlation[i] == null || correlation[i].length != n) "
    '{\n                    throw bad(8, "correlation", "row '
    '" + i + " must have " + n + " numbers");\n              '
    "  }\n                System.arraycopy(correlation[i], "
    "0, flat, i * n, n);\n            }\n        }\n        "
    "try (Arena arena = Arena.ofConfined()) {\n            "
    "MemorySegment v = "
    "arena.allocateFrom(ValueLayout.JAVA_DOUBLE, values);\n  "
    "          MemorySegment s = "
    "arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDevs);\n "
    "           MemorySegment r = flat == null ? "
    "MemorySegment.NULL\n                    : "
    "arena.allocateFrom(ValueLayout.JAVA_DOUBLE, flat);\n    "
    "        MemorySegment out = arena.allocate(24L * k, "
    "8);\n            MemorySegment grad = arena.allocate(8L "
    "* k * n, 8);\n            MemorySegment cov = "
    "arena.allocate(8L * k * k, 8);\n            "
    "MemorySegment detail = arena.allocate(208, 8);\n        "
    "    List<Object> args = new ArrayList<>(List.of(v, s, "
    "r));\n            if (branch) args.add(code);\n          "
    "  args.add(out);\n            args.add(grad);\n          "
    "  args.add(cov);\n            args.add(detail);\n        "
    "    int status = (int) NativeLibrary.invoke(handle, "
    "args.toArray());\n            if (status != 0) throw "
    "new FluidCompressibleException(status, detail);\n       "
    "     double[] g = "
    "grad.toArray(ValueLayout.JAVA_DOUBLE);\n            "
    "Uncertain[] result = new Uncertain[k];\n            for "
    "(int a = 0; a < k; a++) {\n                long base = "
    "24L * a;\n                result[a] = "
    "UncertainSupport.decode(outputs[a],\n                   "
    "     out.get(ValueLayout.JAVA_DOUBLE, base), "
    "out.get(ValueLayout.JAVA_DOUBLE, base + 8),\n           "
    "             out.get(ValueLayout.JAVA_INT, base + 16), "
    "inputs,\n                        "
    "java.util.Arrays.copyOfRange(g, a * n, (a + 1) * n));\n "
    "           }\n            return result;\n        }\n    "
    "}\n\n    private static Uncertain propagate(MethodHandle "
    "handle, String output, String[] inputs,\n            "
    "double[] values, double[] stdDevs, double[][] "
    "correlation, boolean branch, int code) {\n        int n "
    "= inputs.length;\n        if (values == null || stdDevs "
    "== null) {\n            throw bad(4, values == null ? "
    '"values" : "std_devs", "the array is null");\n        '
    "}\n        if (values.length != n) {\n            throw "
    'bad(1, "values", "expected " + n + " values, found " + '
    "values.length);\n        }\n        if (stdDevs.length "
    '!= n) {\n            throw bad(1, "std_devs", "expected '
    '" + n + " standard deviations, found " + '
    "stdDevs.length);\n        }\n        double[] flat = "
    "null;\n        if (correlation != null) {\n            "
    "flat = new double[n * n];\n            if "
    "(correlation.length != n) {\n                throw "
    'bad(8, "correlation", "expected " + n + " rows, found '
    '" + correlation.length);\n            }\n            for '
    "(int i = 0; i < n; i++) {\n                if "
    "(correlation[i] == null || correlation[i].length != n) "
    '{\n                    throw bad(8, "correlation", "row '
    '" + i + " must have " + n + " numbers");\n              '
    "  }\n                System.arraycopy(correlation[i], "
    "0, flat, i * n, n);\n            }\n        }\n        "
    "try (Arena arena = Arena.ofConfined()) {\n            "
    "MemorySegment v = "
    "arena.allocateFrom(ValueLayout.JAVA_DOUBLE, values);\n  "
    "          MemorySegment s = "
    "arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDevs);\n "
    "           MemorySegment r = flat == null ? "
    "MemorySegment.NULL\n                    : "
    "arena.allocateFrom(ValueLayout.JAVA_DOUBLE, flat);\n    "
    "        MemorySegment out = arena.allocate(24, 8);\n    "
    "        MemorySegment grad = arena.allocate(8L * n, "
    "8);\n            MemorySegment detail = "
    "arena.allocate(208, 8);\n            List<Object> args "
    "= new ArrayList<>(List.of(v, s, r));\n            if "
    "(branch) args.add(code);\n            args.add(out);\n   "
    "         args.add(grad);\n            "
    "args.add(detail);\n            int status = (int) "
    "NativeLibrary.invoke(handle, args.toArray());\n         "
    "   if (status != 0) throw new "
    "FluidCompressibleException(status, detail);\n           "
    " Uncertain result = UncertainSupport.decode(output,\n   "
    "                 out.get(ValueLayout.JAVA_DOUBLE, 0), "
    "out.get(ValueLayout.JAVA_DOUBLE, 8),\n                  "
    "  out.get(ValueLayout.JAVA_INT, 16), inputs, "
    "grad.toArray(ValueLayout.JAVA_DOUBLE));\n            if "
    "(!result.isAvailable()) throw bad(9, output, "
    "result.reason());\n            return result;\n        "
    "}\n    }\n"
)


def camel(c_name: str) -> str:
    """Return camel."""
    parts = c_name[len("rm_comp_") :].split("_")
    return parts[0] + "".join(p.capitalize() for p in parts[1:])


def emit_record(
    c_name: str, name: str, reals: list[str], code: str, output: tuple[str, list[str]]
) -> str:
    """Return emit record."""
    const, outs = output
    names = ", ".join('"' + r + '"' for r in reals)
    onames = ", ".join('"' + o + '"' for o in outs)
    b = "true" if code else "false"
    sig = ", ".join(f"Measured {r}" for r in reals) + (f", int {code}" if code else "")
    vals = ", ".join(f"{r}.value()" for r in reals)
    sds = ", ".join(f"{r}.stdDev()" for r in reals)
    pdoc = "\n".join(
        f"     * @param {r} measured input, same position as in the plain call"
        for r in reals
    )
    cdoc = (
        (
            "\n     * @param "
            f"{code}"
            " explicit branch or regime code, as in the plain call "
            "(never uncertain)"
        )
        if code
        else ""
    )
    cpar = f", {code}" if code else ""
    cpar_decl = f", int {code}" if code else ""
    cpass = f", {code}" if code else ", 0"
    return (
        "    private static final MethodHandle "
        f"{const}"
        ' = NativeLibrary.bindPropagateRecord("'
        f"{c_name}"
        '_propagate", '
        f"{b}"
        ");\n    private static final String[] "
        f"{const}"
        "_INPUTS = {"
        f"{names}"
        "};\n    private static final String[] "
        f"{const}"
        "_OUTPUTS = {"
        f"{onames}"
        "};\n\n    /**\n     * Computes "
        f"{name}"
        " from measured inputs with native uncertainty "
        "propagation; independent inputs.\n"
        f"{pdoc}"
        f"{cdoc}"
        "\n     * @return "
        f"{len(outs)}"
        " values in the order of the plain result ("
        f"{', '.join(outs)}"
        "), each with standard deviation, gradient and "
        "warnings\n     * @throws FluidCompressibleException if "
        "the native call fails\n     */\n    public static "
        "Uncertain[] "
        f"{name}"
        "("
        f"{sig}"
        ") {\n        return "
        f"{name}"
        "Propagate(new double[] {"
        f"{vals}"
        "}, new double[] {"
        f"{sds}"
        "}, null"
        f"{cpar}"
        ");\n    }\n\n    /**\n     * Computes "
        f"{name}"
        " from arrays with native uncertainty propagation.\n     "
        "* @param values nominal inputs in plain-call order\n    "
        " * @param stdDevs standard deviations of the inputs, "
        "same order\n     * @param correlation row-major "
        "correlation matrix of the inputs as rows, or null for "
        "the identity"
        f"{cdoc}"
        "\n     * @return "
        f"{len(outs)}"
        " values in the order of the plain result, each with "
        "standard deviation, gradient and warnings\n     * "
        "@throws FluidCompressibleException if an array is "
        "invalid or the native call fails\n     */\n    public "
        "static Uncertain[] "
        f"{name}"
        "Propagate(double[] values, double[] stdDevs, "
        "double[][] correlation"
        f"{cpar_decl}"
        ") {\n        return propagateRecord("
        f"{const}"
        ", "
        f"{const}"
        "_OUTPUTS, "
        f"{const}"
        "_INPUTS, values, stdDevs, correlation, "
        f"{b}"
        f"{cpass}"
        ");\n    }\n"
    )


def main() -> None:
    """Run the generator or checker."""
    text = HEADER.read_text() + "\n" + HEADER_X28.read_text()
    pattern = re.compile(
        "int32_t (rm_comp_\\w+?)_u\\(([^;]*?), rm_measured_out \\*out, "
        "rm_comp_error_detail \\*detail\\);"
    )
    blocks = []
    for m in pattern.finditer(text):
        c_name = m.group(1)
        if c_name.endswith("_f32"):
            continue
        reals, code = [], None
        for p in m.group(2).split(", "):
            kind, name = p.rsplit(" ", 1)
            if kind == "rm_measured":
                reals.append(name)
            elif kind == "int32_t":
                code = name
            else:
                sys.exit("unknown parameter " + p)
        if f"{c_name}_propagate(" not in text:
            sys.exit("no propagate for " + c_name)
        blocks.append((c_name, camel(c_name), reals, code))
    out = [BEGIN, HELPER]
    for c_name, name, reals, code in blocks:
        const = "HP_" + c_name[len("rm_comp_") :].upper()
        if c_name in RECORDS:
            outs = RECORDS[c_name]
            out.append(emit_record(c_name, name, reals, code, (const, outs)))
            continue
        names = ", ".join('"' + r + '"' for r in reals)
        out.extend(
            (
                "    private static final MethodHandle "
                f"{const}"
                ' = NativeLibrary.bindPropagate("'
                f"{c_name}"
                '_propagate", '
                f"{('true' if code else 'false')}"
                ");",
                f"    private static final String[] {const}_INPUTS = {{{names}}};\n",
            )
        )
        sig = ", ".join(f"Measured {r}" for r in reals) + (
            f", int {code}" if code else ""
        )
        vals = ", ".join(f"{r}.value()" for r in reals)
        sds = ", ".join(f"{r}.stdDev()" for r in reals)
        pdoc = "\n".join(
            f"     * @param {r} measured input, same position as in the plain call"
            for r in reals
        )
        cdoc = (
            (
                "\n     * @param "
                f"{code}"
                " explicit branch or regime code, as in the plain call "
                "(never uncertain)"
            )
            if code
            else ""
        )
        cpar = f", {code}" if code else ""
        cpar_decl = f", int {code}" if code else ""
        cpass = f", {code}" if code else ", 0"
        out.append(
            "    /**\n     * Computes "
            f"{name}"
            " from measured inputs with native uncertainty "
            "propagation; independent inputs.\n"
            f"{pdoc}"
            f"{cdoc}"
            "\n     * @return value, standard deviation, gradient in "
            "input order and warnings\n     * @throws "
            "FluidCompressibleException if the native call fails or "
            "the output has no correct standard deviation\n     */\n  "
            "  public static Uncertain "
            f"{name}"
            "("
            f"{sig}"
            ") {\n        return "
            f"{name}"
            "Propagate(new double[] {"
            f"{vals}"
            "}, new double[] {"
            f"{sds}"
            "}, null"
            f"{cpar}"
            ");\n    }\n\n    /**\n     * Computes "
            f"{name}"
            " from arrays with native uncertainty propagation.\n     "
            "* @param values nominal inputs in plain-call order\n    "
            " * @param stdDevs standard deviations of the inputs, "
            "same order\n     * @param correlation row-major "
            "correlation matrix of the inputs as rows, or null for "
            "the identity"
            f"{cdoc}"
            "\n     * @return value, standard deviation, gradient in "
            "input order and warnings\n     * @throws "
            "FluidCompressibleException if an array is invalid or "
            "the native call fails\n     */\n    public static "
            "Uncertain "
            f"{name}"
            "Propagate(double[] values, double[] stdDevs, "
            "double[][] correlation"
            f"{cpar_decl}"
            ") {\n        return propagate("
            f"{const}"
            ', "'
            f"{name}"
            '", '
            f"{const}"
            "_INPUTS, values, stdDevs, correlation, "
            f"{('true' if code else 'false')}"
            f"{cpass}"
            ");\n    }\n"
        )
    out.append(END)
    block = "\n".join(out) + "\n"
    src = TARGET.read_text()
    if BEGIN in src:
        head, rest = src.split(BEGIN, 1)
        tail = rest.split(END, 1)[1].lstrip("\n")
        src = head + block + tail
    else:
        idx = src.rstrip().rfind("}")
        src = src[:idx] + "\n" + block + "}\n"
    src = src.replace(
        "\n    private static final MethodHandle[] NO_HANDLES = new MethodHandle[0];\n",
        "",
    )
    TARGET.write_text(src)
    print(f"{len(blocks)} functions")


main()

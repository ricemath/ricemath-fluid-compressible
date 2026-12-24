#!/usr/bin/env python3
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
TARGET = Path("java/src/main/java/com/ricemath/fluidcompressible/FluidCompressible.java")
BEGIN = "    // BEGIN GENERATED UNCERTAIN (tools/capi/gen_java_uncertain.py; do not edit by hand)"
END = "    // END GENERATED UNCERTAIN"

HELPER = '''
    private static final MethodHandle[] NO_HANDLES = new MethodHandle[0];

    private static FluidCompressibleException bad(int status, String field, String reason) {
        return new FluidCompressibleException(status, field, reason);
    }

    private static Uncertain propagate(MethodHandle handle, String output, String[] inputs,
            double[] values, double[] stdDevs, double[][] correlation, boolean branch, int code) {
        int n = inputs.length;
        if (values == null || stdDevs == null) {
            throw bad(4, values == null ? "values" : "std_devs", "the array is null");
        }
        if (values.length != n) {
            throw bad(1, "values", "expected " + n + " values, found " + values.length);
        }
        if (stdDevs.length != n) {
            throw bad(1, "std_devs", "expected " + n + " standard deviations, found " + stdDevs.length);
        }
        double[] flat = null;
        if (correlation != null) {
            flat = new double[n * n];
            if (correlation.length != n) {
                throw bad(8, "correlation", "expected " + n + " rows, found " + correlation.length);
            }
            for (int i = 0; i < n; i++) {
                if (correlation[i] == null || correlation[i].length != n) {
                    throw bad(8, "correlation", "row " + i + " must have " + n + " numbers");
                }
                System.arraycopy(correlation[i], 0, flat, i * n, n);
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, values);
            MemorySegment s = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDevs);
            MemorySegment r = flat == null ? MemorySegment.NULL
                    : arena.allocateFrom(ValueLayout.JAVA_DOUBLE, flat);
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment grad = arena.allocate(8L * n, 8);
            MemorySegment detail = arena.allocate(208, 8);
            List<Object> args = new ArrayList<>(List.of(v, s, r));
            if (branch) args.add(code);
            args.add(out);
            args.add(grad);
            args.add(detail);
            int status = (int) NativeLibrary.invoke(handle, args.toArray());
            if (status != 0) throw new FluidCompressibleException(status, detail);
            Uncertain result = UncertainSupport.decode(output,
                    out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8),
                    out.get(ValueLayout.JAVA_INT, 16), inputs, grad.toArray(ValueLayout.JAVA_DOUBLE));
            if (!result.isAvailable()) throw bad(9, output, result.reason());
            return result;
        }
    }
'''


def camel(c_name):
    parts = c_name[len("rm_comp_"):].split("_")
    return parts[0] + "".join(p.capitalize() for p in parts[1:])


def main():
    text = HEADER.read_text()
    pattern = re.compile(r"int32_t (rm_comp_\w+?)_u\(([^;]*?), rm_measured_out \*out, rm_comp_error_detail \*detail\);")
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
        const = "HP_" + c_name[len("rm_comp_"):].upper()
        names = ", ".join('"' + r + '"' for r in reals)
        out.append(f'    private static final MethodHandle {const} = NativeLibrary.bindPropagate("{c_name}_propagate", {"true" if code else "false"});')
        out.append(f'    private static final String[] {const}_INPUTS = {{{names}}};\n')
        sig = ", ".join(f"Measured {r}" for r in reals) + (f", int {code}" if code else "")
        vals = ", ".join(f"{r}.value()" for r in reals)
        sds = ", ".join(f"{r}.stdDev()" for r in reals)
        pdoc = "\n".join(f"     * @param {r} measured input, same position as in the plain call" for r in reals)
        cdoc = f"\n     * @param {code} explicit branch or regime code, as in the plain call (never uncertain)" if code else ""
        cpar = f", {code}" if code else ""
        cpar_decl = f", int {code}" if code else ""
        cpass = f", {code}" if code else ", 0"
        out.append(f'''    /**
     * Computes {name} from measured inputs with native uncertainty propagation; independent inputs.
{pdoc}{cdoc}
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain {name}({sig}) {{
        return {name}Propagate(new double[] {{{vals}}}, new double[] {{{sds}}}, null{cpar});
    }}

    /**
     * Computes {name} from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity{cdoc}
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain {name}Propagate(double[] values, double[] stdDevs, double[][] correlation{cpar_decl}) {{
        return propagate({const}, "{name}", {const}_INPUTS, values, stdDevs, correlation, {"true" if code else "false"}{cpass});
    }}
''')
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
    src = src.replace("\n    private static final MethodHandle[] NO_HANDLES = new MethodHandle[0];\n", "")
    TARGET.write_text(src)
    print(f"{len(blocks)} functions")


main()

"""Generate the C# uncertain forms of the X28 functions.

Reads capi/include/ricemath_fluid_compressible_uncertain_x28.h (the _u declarations give the input
names and the branch code) and writes csharp/src/Native.UncertainX28.cs and
csharp/src/Compressible.UncertainX28.cs. Run it from the repository root:
python3 tools/capi/gen_csharp_uncertain_x28.py
"""

import re
import sys
from pathlib import Path

HEADER = Path("capi/include/ricemath_fluid_compressible_uncertain_x28.h")
# Record functions: outputs in the order of the plain result array.
RECORDS = {
    "conical_shock_flow_taylor_maccoll": [
        "cone_angle",
        "surface_mach",
        "surface_pressure_ratio",
    ],
    "shock_polar_velocity": ["u", "v"],
    "shock_polar_pressure": ["deflection", "pressure_ratio"],
    "oblique_shock_regular_reflection": [
        "deflection",
        "intermediate_mach",
        "reflected_wave_angle",
        "wall_angle",
        "downstream_mach",
        "pressure_ratio",
    ],
    "vibrational_normal_shock": [
        "pressure_ratio",
        "density_ratio",
        "temperature_ratio",
    ],
}


def pascal(name: str) -> str:
    """Return pascal."""
    return "".join(p.capitalize() for p in name.split("_"))


def camel(name: str) -> str:
    """Return camel."""
    p = pascal(name)
    return p[0].lower() + p[1:]


def main() -> None:
    """Run the generator or checker."""
    text = HEADER.read_text()
    pattern = re.compile(
        "int32_t rm_comp_(\\w+?)_u\\(([^;]*?), rm_measured_out \\*out, "
        "rm_comp_error_detail \\*detail\\);"
    )
    native = [
        "using System.Runtime.InteropServices;",
        "",
        "namespace RiceMath.FluidCompressible;",
        "",
        "internal static partial class Native",
        "{",
    ]
    pub = [
        "namespace RiceMath.FluidCompressible;",
        "",
        "public static partial class Compressible",
        "{",
    ]
    count = 0
    for m in pattern.finditer(text):
        name = m.group(1)
        if name.endswith("_f32"):
            continue
        reals, code = [], None
        for p in m.group(2).split(", "):
            kind, arg = p.rsplit(" ", 1)
            if kind == "rm_measured":
                reals.append(arg)
            elif kind == "int32_t":
                code = arg
            else:
                sys.exit("unknown parameter " + p)
        if f"rm_comp_{name}_propagate(" not in text:
            sys.exit("no propagate for " + name)
        outs = RECORDS.get(name)
        rec = outs is not None
        count += 1
        branch_decl = "int branch, " if code else ""
        cov = "ref double cov, " if rec else ""
        out_type = "NativeMeasuredOut"
        native += [
            "    [LibraryImport(Library)]",
            (
                "    [UnmanagedCallConv(CallConvs = "
                "[typeof(System.Runtime.CompilerServices.CallConvCdecl)])]"
            ),
            (
                "    internal static partial int rm_comp_"
                f"{name}"
                "_propagate(ref double values, ref double stdDevs, ref "
                "double correlation, "
                f"{branch_decl}"
                "ref "
                f"{out_type}"
                " result, ref double gradient, "
                f"{cov}"
                "ref NativeDetail detail);"
            ),
            "",
        ]
        pas = pascal(name)
        names = ", ".join(f'"{r}"' for r in reals)
        sig = ", ".join(f"Measured {camel(r)}" for r in reals) + (", int branch" if code else "")
        vals = ", ".join(f"{camel(r)}.Value" for r in reals)
        sds = ", ".join(f"{camel(r)}.StdDev" for r in reals)
        ret = "Uncertain[]" if rec else "Uncertain"
        k = len(outs) if rec else 1
        onames = ", ".join(f'"{o}"' for o in outs) if rec else f'"{camel(name)}"'
        bpass = ", branch" if code else ""
        bdecl = ", int branch" if code else ""
        pub += [
            f"    private static readonly string[] {pas}Inputs = [{names}];",
            f"    private static readonly string[] {pas}Outputs = [{onames}];",
            "",
            f'    /// <summary>Calls <c>rm_comp_{
                name
            }_propagate</c> with independent measured inputs. The {
                ("results are in the order of the plain result array")
                if rec
                else ("result has a value, a standard deviation, a gradient and warnings")
            }; throws <see cref="FluidCompressibleException"/> on an error.</summary>',
            f"    public static {ret} {pas}({sig})",
            "    {",
            f"        return {pas}Propagate([{vals}], [{sds}], null{bpass});",
            "    }",
            "",
            (
                "    /// <summary>Calls <c>rm_comp_"
                f"{name}"
                "_propagate</c> with arrays. <paramref "
                'name="correlation"/> is a square matrix of the inputs, '
                "or null for the identity.</summary>"
            ),
            (
                "    public static "
                f"{ret}"
                " "
                f"{pas}"
                "Propagate(double[] values, double[] stdDevs, "
                "double[,]? correlation"
                f"{bdecl}"
                ")"
            ),
            "    {",
            f"        int n = {len(reals)};",
            "        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);",
            "        var detail = default(NativeDetail);",
            f"        var raw = new NativeMeasuredOut[{k}];",
            f"        var gradient = new double[{k} * n];",
        ]
        if rec:
            pub += [
                f"        var cov = new double[{k * k}];",
                (
                    "        int status = Native.rm_comp_"
                    f"{name}"
                    "_propagate(ref values[0], ref stdDevs[0], ref "
                    "matrix[0], "
                    f"{('branch, ' if code else '')}"
                    "ref raw[0], ref gradient[0], ref cov[0], ref detail);"
                ),
            ]
        else:
            pub += [
                (
                    "        int status = Native.rm_comp_"
                    f"{name}"
                    "_propagate(ref values[0], ref stdDevs[0], ref "
                    "matrix[0], "
                    f"{('branch, ' if code else '')}"
                    "ref raw[0], ref gradient[0], ref detail);"
                )
            ]
        pub += [
            "        Check(status, in detail);",
            (
                "        return DecodeUncertain(raw, gradient, "
                f"{pas}"
                "Inputs, "
                f"{pas}"
                "Outputs)"
                f"{('' if rec else '[0]')}"
                ";"
            ),
            "    }",
            "",
        ]
    native.append("}")
    pub.append("}")
    Path("csharp/src/Native.UncertainX28.cs").write_text("\n".join(native) + "\n")
    Path("csharp/src/Compressible.UncertainX28.cs").write_text("\n".join(pub) + "\n")
    print(count, "functions")


main()

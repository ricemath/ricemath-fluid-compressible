using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.FluidCompressible.Tests;

/// <summary>The pipe flow and X28 functions: header coverage, replay of the reference data, invalid input.</summary>
internal static class PipeFlowX28Tests
{
    private static readonly Type Api = typeof(Compressible);

    internal static void Run(string root)
    {
        Coverage(root);
        PipeFlow(root);
        X28(root);
        Errors();
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static double[] Call(string name, params object[] args)
    {
        Type[] types = args.Select(a => a.GetType()).ToArray();
        MethodInfo method = Api.GetMethod(Pascal(name), types) ?? throw new InvalidOperationException("no method: " + name);
        try
        {
            return method.Invoke(null, args) switch
            {
                double[] many => many,
                float[] many => many.Select(v => (double)v).ToArray(),
                double one => [one],
                float one => [one],
                _ => throw new InvalidOperationException("unexpected result of " + name),
            };
        }
        catch (TargetInvocationException wrapped) when (wrapped.InnerException != null)
        {
            throw wrapped.InnerException;
        }
    }

    private static void Near(double got, double want, double tolerance, string what) =>
        Check(Math.Abs(got - want) <= tolerance * Math.Abs(want), $"{what}: got {got}, want {want}");

    // Given the C headers, when the class is read, then each function has a method for double and float.
    private static void Coverage(string root)
    {
        string page = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        int count = 0;
        foreach (string file in new[] { "ricemath_fluid_compressible_x28.h", "ricemath_fluid_compressible_pipe_flow.h" })
        {
            string header = File.ReadAllText(Path.Combine(root, "capi/include", file));
            foreach (Match m in Regex.Matches(header, @"int32_t (rm_comp_\w+)\(([^;]*), (?:double|float) \*out, rm_comp_error_detail \*detail\);"))
            {
                string symbol = m.Groups[1].Value;
                if (symbol.EndsWith("_propagate", StringComparison.Ordinal) || symbol.EndsWith("_u", StringComparison.Ordinal) || symbol.Contains("_u_", StringComparison.Ordinal))
                {
                    continue;
                }

                bool single = symbol.EndsWith("_f32", StringComparison.Ordinal);
                string name = Pascal(Regex.Replace(symbol[8..], "_f32$", string.Empty));
                Type[] types = m.Groups[2].Value.Split(',').Select(a => a.Trim().StartsWith("int32_t", StringComparison.Ordinal) ? typeof(int) : single ? typeof(float) : typeof(double)).ToArray();
                MethodInfo? method = Api.GetMethod(name, types);
                Check(method != null, "no C# method for " + symbol);
                Check(page.Contains("`" + name + "(", StringComparison.Ordinal), "undocumented: " + symbol);
                count++;
            }
        }

        Check(count == 34, "unexpected header coverage: " + count);
        Console.WriteLine($"coverage: {count} pipe flow and X28 C functions");
    }

    private static List<double[]> Block(string[] lines, string tag)
    {
        var rows = new List<double[]>();
        bool inside = false;
        foreach (string line in lines)
        {
            if (line.Contains("const " + tag + ":", StringComparison.Ordinal))
            {
                inside = true;
                continue;
            }

            if (!inside)
            {
                continue;
            }

            if (line.StartsWith("];", StringComparison.Ordinal))
            {
                break;
            }

            string list = Regex.Replace(line.Trim(), @"[\[\]_ ]", string.Empty).TrimEnd(',');
            rows.Add(list.Split(',').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray());
        }

        return rows;
    }

    // Given the reference rows of tests/pipe_flow/refs.rs, when each function runs, then it is inside the Rust test tolerance.
    private static void PipeFlow(string root)
    {
        string[] lines = File.ReadAllLines(Path.Combine(root, "tests/pipe_flow/refs.rs"));
        List<double[]> iso = Block(lines, "ISO");
        List<double[]> adi = Block(lines, "ADI");
        Check(iso.Count == 5 && adi.Count == 6, "reference rows");
        foreach (double[] r in iso)
        {
            double[] flow = Call("isothermal_mass_flux", r[0], r[7], r[2], r[3], r[4], r[5], r[6]);
            Check(flow.Length == 3 && flow[2] == 0.0, "isothermal flow is not choked");
            Near(flow[0], r[1], 1e-9, "isothermal_mass_flux");
            Near(Call("isothermal_outlet_pressure", r[0], r[1], r[2], r[3], r[4], r[5], r[6])[0], r[7], 1e-9, "outlet");
            Near(Call("isothermal_inlet_pressure", r[7], r[1], r[2], r[3], r[4], r[5], r[6])[0], r[0], 1e-9, "inlet");
            double[] single = Call("isothermal_mass_flux", (float)r[0], (float)r[7], (float)r[2], (float)r[3], (float)r[4], (float)r[5], (float)r[6]);
            Near(single[0], r[1], 1e-3, "isothermal_mass_flux f32");
        }

        double ratio = Call("isothermal_choke_pressure_ratio", 40.0)[0];
        Check(Call("isothermal_choke_pressure_ratio", 0.0)[0] == 1.0, "no loss gives 1");
        Near((ratio * ratio) - 1 - (2 * Math.Log(ratio)), 40.0, 1e-9, "choke ratio equation");
        double[] choked = Call("isothermal_mass_flux", 5e5, 1e3, 300.0, 287.05, 0.02, 100.0, 0.05);
        Check(choked[2] == 1.0, "a low outlet pressure chokes the flow");
        Near(choked[1], 5e5 / ratio, 1e-9, "choked outlet pressure");
        const double GasConstant = 287.05;
        const double T1 = 300;
        const double P1 = 3e5;
        foreach (double[] r in adi)
        {
            double[] flow = Call("adiabatic_mass_flux", r[0], P1, T1, P1 * r[4], GasConstant, r[2]);
            Check(flow.Length == 6 && flow[5] == 0.0, "adiabatic flow is not choked");
            Near(flow[1], r[1], 1e-8, "mach 1");
            Near(flow[2], r[3], 1e-8, "mach 2");
            Near(flow[3], T1 * r[5], 1e-9, "outlet temperature");
            Near(flow[0], P1 * r[1] * Math.Sqrt(r[0] / (GasConstant * T1)), 1e-8, "adiabatic mass flux");
        }

        double[] stop = Call("adiabatic_mass_flux", 1.4, 3e5, 300.0, 1e3, 287.05, 32.0);
        Check(stop[2] == 1.0 && stop[5] == 1.0, "the adiabatic flow chokes at Mach 1");
        Near(Call("volumetric_flow_at_reference", 2.0, 287.05, 101325.0, 273.15)[0], 2 * 287.05 * 273.15 / 101325.0, 1e-14, "volumetric flow");
        Console.WriteLine("pipe flow: reference rows passed");
    }

    // Given tests/data/plain_api.txt, when each X28 function runs at the pinned points, then the result bits are equal.
    private static void X28(string root)
    {
        var bits = new Dictionary<string, string[]>();
        foreach (string line in File.ReadLines(Path.Combine(root, "tests/data/plain_api.txt")))
        {
            if (line.StartsWith("bits:", StringComparison.Ordinal))
            {
                string[] f = line.Split('\t');
                bits[f[0]] = f[1].Split(',');
            }
        }

        double[][] three = [[1.3, 2.0, 0.7], [1.4, 2.5, 0.8], [1.6, 3.0, 0.9]];
        double[][] two = [[1.3, 2.0], [1.4, 2.5], [1.6, 3.0]];
        double[][] four = [[1.3, 3055, 2000, 500], [1.4, 3055, 2000, 800], [1.6, 3055, 2000, 1000]];
        string[] weakStrong = ["weak", "strong", "weak"];
        var points = new Dictionary<string, (double[][] Values, string[]? Branch)>
        {
            ["conical_shock_flow_taylor_maccoll"] = (three, null),
            ["shock_polar_velocity"] = (three, null),
            ["shock_polar_pressure"] = (three, null),
            ["end_wall_reflected_shock_pressure_ratio"] = (two, null),
            ["conical_shock_max_cone_angle_taylor_maccoll"] = (two, null),
            ["conical_shock_wave_angle_taylor_maccoll"] = ([[1.3, 2.0, 0.15], [1.4, 2.5, 0.2], [1.6, 3.0, 0.25]], weakStrong),
            ["oblique_shock_regular_reflection"] = ([[1.3, 2.0, 0.6], [1.4, 2.5, 0.55], [1.6, 3.0, 0.5]], weakStrong),
            ["vibrational_gamma"] = ([[1.3, 3055, 500], [1.4, 3055, 800], [1.6, 3055, 1000]], null),
            ["vibrational_isentropic_mach"] = (four, null),
            ["vibrational_isentropic_pressure_ratio"] = (four, null),
            ["vibrational_normal_shock"] = ([[1.3, 3055, 2.0, 500], [1.4, 3055, 2.5, 800], [1.6, 3055, 3.0, 1000]], null),
        };
        Check(points.Count == 11, "eleven X28 functions");
        foreach ((string name, (double[][] values, string[]? branch)) in points)
        {
            for (int i = 0; i < 3; i++)
            {
                foreach (bool single in new[] { false, true })
                {
                    string[] want = bits[$"bits:{name}:{(single ? "f32" : "f64")}:{i}"];
                    var args = new List<object>();
                    foreach (double v in values[i])
                    {
                        args.Add(single ? (object)(float)v : v);
                    }

                    if (branch != null)
                    {
                        args.Add(branch[i] == "strong" ? 1 : 0);
                    }

                    double[] got = Call(name, args.ToArray());
                    Check(got.Length == want.Length, name + " result count");
                    for (int k = 0; k < want.Length; k++)
                    {
                        bool same = single
                            ? BitConverter.SingleToUInt32Bits((float)got[k]) == uint.Parse(want[k], CultureInfo.InvariantCulture)
                            : BitConverter.DoubleToUInt64Bits(got[k]) == ulong.Parse(want[k], CultureInfo.InvariantCulture);
                        Check(same, $"{name} point {i} {(single ? "f32" : "f64")} bits");
                    }
                }
            }
        }

        Console.WriteLine("x28: bit replay of 11 functions passed");
    }

    // Given an invalid input, when a new function runs, then it throws FluidCompressibleException with the input name.
    private static void Errors()
    {
        (string Name, string Field, object[] Args)[] cases =
        [
            ("isothermal_mass_flux", "p1", [0.0, 4e5, 300.0, 287.05, 0.02, 100.0, 0.05]),
            ("isothermal_mass_flux", "p2", [5e5, 6e5, 300.0, 287.05, 0.02, 100.0, 0.05]),
            ("isothermal_choke_pressure_ratio", "loss", [-1.0]),
            ("isothermal_outlet_pressure", "diameter", [5e5, 100.0, 300.0, 287.05, 0.02, 100.0, 0.0]),
            ("isothermal_inlet_pressure", "length", [4e5, 100.0, 300.0, 287.05, 0.02, -1.0, 0.05]),
            ("adiabatic_mass_flux", "gamma", [0.5, 3e5, 300.0, 2e5, 287.05, 5.0]),
            ("volumetric_flow_at_reference", "reference_pressure", [1.0, 287.05, 0.0, 300.0]),
            ("shock_polar_pressure", "gamma", [0.5, 2.0, 0.7]),
            ("end_wall_reflected_shock_pressure_ratio", "mach", [1.4, 0.5]),
            ("vibrational_normal_shock", "value", [1.4, -1.0, 2.0, 500.0]),
        ];
        foreach ((string name, string field, object[] args) in cases)
        {
            try
            {
                Call(name, args);
            }
            catch (FluidCompressibleException error)
            {
                Check(error.Kind == ErrorKind.InvalidInput, name + " kind");
                Check(error.Field == field, $"{name} field {error.Field}");
                continue;
            }

            throw new InvalidOperationException(name + " accepted an invalid input");
        }

        Console.WriteLine("errors: invalid input of the new functions passed");
    }
}

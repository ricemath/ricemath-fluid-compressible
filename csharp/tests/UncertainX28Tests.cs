using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.FluidCompressible.Tests;

/// <summary>The uncertain forms of the X28 functions: header coverage, replay of the reference data, invalid input.</summary>
internal static class UncertainX28Tests
{
    private static readonly Type Api = typeof(Compressible);

    private static readonly Dictionary<string, string[]> Records = new()
    {
        ["conical_shock_flow_taylor_maccoll"] = ["cone_angle", "surface_mach", "surface_pressure_ratio"],
        ["shock_polar_velocity"] = ["u", "v"],
        ["shock_polar_pressure"] = ["deflection", "pressure_ratio"],
        ["oblique_shock_regular_reflection"] = ["deflection", "intermediate_mach", "reflected_wave_angle", "wall_angle", "downstream_mach", "pressure_ratio"],
        ["vibrational_normal_shock"] = ["pressure_ratio", "density_ratio", "temperature_ratio"],
    };

    internal static void Run(string root)
    {
        Coverage(root);
        Replay(root);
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

    private static bool Close(double a, double b) => Math.Abs(a - b) <= (1e-5 * Math.Abs(b)) + 1e-9;

    private static MethodInfo? Propagate(string name) => Api.GetMethod(Pascal(name) + "Propagate");

    private static object Call(MethodInfo method, double[] values, double[] stdDevs, int code)
    {
        object?[] args = method.GetParameters().Length == 4 ? [values, stdDevs, null, code] : [values, stdDevs, null];
        try
        {
            return method.Invoke(null, args) ?? throw new InvalidOperationException("null result");
        }
        catch (TargetInvocationException wrapped) when (wrapped.InnerException != null)
        {
            throw wrapped.InnerException;
        }
    }

    // Scenario: every uncertain X28 function of the C header has a C# Propagate method.
    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_fluid_compressible_uncertain_x28.h"));
        int count = 0;
        foreach (Match m in Regex.Matches(header, @"rm_comp_(\w+?)_propagate\("))
        {
            string name = m.Groups[1].Value;
            if (name.EndsWith("_f32", StringComparison.Ordinal))
            {
                continue;
            }

            Check(Propagate(name) != null, "no C# method for " + name);
            count++;
        }

        Check(count == 11, "unexpected header coverage: " + count);
    }

    // Scenario: C# results match the uncertainty reference for the X28 functions.
    private static void Replay(string root)
    {
        int rows = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests/data/uncertain_reference.tsv")))
        {
            if (line.StartsWith('#') || line.Length == 0)
            {
                continue;
            }

            string[] c = line.Split('\t');
            string baseName = c[0].Contains(':', StringComparison.Ordinal) ? c[0][..c[0].IndexOf(':', StringComparison.Ordinal)] : c[0];
            MethodInfo? method = Propagate(baseName);
            if (method == null || c.Length == 10 || (!Records.ContainsKey(baseName) && !IsX28Scalar(baseName)))
            {
                continue;
            }

            int index = 0;
            if (Records.TryGetValue(baseName, out string[]? outs))
            {
                string want = baseName == "conical_shock_flow_taylor_maccoll" ? c[1] : c[0][(c[0].IndexOf(':', StringComparison.Ordinal) + 1)..];
                index = Array.IndexOf(outs, want);
                Check(index >= 0, "unknown output " + c[0] + " " + c[1]);
            }

            int valueAt = c.Length == 7 ? 4 : c.Length == 9 ? 5 : 6;
            double[] input = c.Skip(2).Take(valueAt - 2).Where(s => s.Length > 0).Select(s => double.Parse(s, CultureInfo.InvariantCulture)).ToArray();
            double value = double.Parse(c[valueAt], CultureInfo.InvariantCulture);
            int code = c[1] is "strong" or "super" ? 1 : 0;
            object result = Call(method, input, new double[input.Length], code);
            Uncertain r = result is Uncertain[] many ? many[index] : (Uncertain)result;
            Check(Close(r.Value, value), line);
            Check(r.Gradient.Count == input.Length, line);
            for (int i = 0; i < input.Length; i++)
            {
                Check(Close(r.Gradient[i], double.Parse(c[valueAt + 1 + i], CultureInfo.InvariantCulture)), line);
            }

            rows++;
        }

        Check(rows >= 20, "too few reference rows: " + rows);
    }

    private static bool IsX28Scalar(string name) =>
        name is "conical_shock_max_cone_angle_taylor_maccoll" or "conical_shock_wave_angle_taylor_maccoll"
            or "end_wall_reflected_shock_pressure_ratio" or "vibrational_gamma" or "vibrational_isentropic_mach"
            or "vibrational_isentropic_pressure_ratio";

    // Scenario: an invalid input gives FluidCompressibleException; a wrong array length gives ArgumentException.
    private static void Errors()
    {
        bool thrown = false;
        try
        {
            Compressible.ShockPolarVelocity(new Measured(0.5, 0.0), new Measured(2.0, 0.0), new Measured(0.7, 0.0));
        }
        catch (FluidCompressibleException)
        {
            thrown = true;
        }

        Check(thrown, "gamma 0.5 was accepted");

        thrown = false;
        try
        {
            Compressible.EndWallReflectedShockPressureRatioPropagate([1.4], [0.0], null);
        }
        catch (ArgumentException)
        {
            thrown = true;
        }

        Check(thrown, "a short array was accepted");
        Check(Compressible.EndWallReflectedShockPressureRatio(new Measured(1.4, 0.01), Measured.Exact(2.0)).Gradient.Count == 2, "gradient size");
    }
}

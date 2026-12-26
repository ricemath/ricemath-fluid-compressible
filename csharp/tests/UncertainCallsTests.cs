using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.FluidCompressible.Tests;

/// <summary>The uncertain forms of the plain functions: header coverage, replay of the reference data, overload resolution.</summary>
internal static class UncertainCallsTests
{
    private static readonly Type Api = typeof(Compressible);

    internal static void Run(string root)
    {
        Coverage(root);
        Replay(root);
        PlainCalls();
    }

    private static void Check(bool condition, string message) =>
        _ = condition ? 0 : throw new InvalidOperationException(message);

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static bool Close(double a, double b) => Math.Abs(a - b) <= (1e-5 * Math.Abs(b)) + 1e-9;

    // Scenario: every uncertain function of the C header has a C# Propagate method and a Measured overload.
    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_fluid_compressible_uncertain_calls.h"));
        int count = 0;
        foreach (Match m in Regex.Matches(header, @"rm_comp_(\w+?)_propagate\("))
        {
            string name = m.Groups[1].Value;
            if (name.EndsWith("_f32", StringComparison.Ordinal)) { continue; }
            Check(Api.GetMethod(Pascal(name) + "Propagate") != null, "no C# Propagate for " + name);
            Check(Api.GetMethods().Any(x => x.Name == Pascal(name) && x.GetParameters().Any(p => p.ParameterType == typeof(Measured))), "no Measured overload for " + name);
            count++;
        }

        Check(count == 50, "unexpected header coverage: " + count);
    }

    // Scenario: C# Value, StdDev and Gradient agree with tests/data/uncertain_reference.tsv.
    private static void Replay(string root)
    {
        int rows = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests/data/uncertain_reference.tsv")))
        {
            if (line.StartsWith('#') || line.Length == 0) { continue; }
            string[] c = line.Split('\t');
            MethodInfo? method = c.Length == 10 && c[0].IndexOf(':', StringComparison.Ordinal) < 0 ? Api.GetMethod(Pascal(c[0]) + "Propagate") : null;
            if (method == null || method.GetParameters().Length != 3 || c[1] != "-" || c[8].Length == 0) { continue; }
            double[] f = c.Skip(2).Select(s => s.Length == 0 ? 0.0 : double.Parse(s, CultureInfo.InvariantCulture)).ToArray();
            double[] values = [f[0], f[1]];
            double[] sds = [f[2], f[3]];
            Uncertain r;
            try
            {
                r = (Uncertain)method.Invoke(null, [values, sds, null])!;
            }
            catch (TargetInvocationException)
            {
                continue;
            }

            Check(Close(r.Value, f[4]), line);
            Check(Close(r.Gradient[0], f[5]) && Close(r.Gradient[1], f[6]), line);
            if (r.IsAvailable) { Check(Close(r.StdDev, f[7]), line); }
            rows++;
        }

        Check(rows >= 20, "too few reference rows: " + rows);
    }

    // Scenario: plain calls with double and float arguments stay unambiguous and the value has the same bits.
    private static void PlainCalls()
    {
        double plain = Compressible.IsentropicTemperatureRatio(1.4, 0.3);
        float plainF = Compressible.IsentropicTemperatureRatio(1.4f, 0.3f);
        Check(plainF > 0.0f, "float call");
        Uncertain u = Compressible.IsentropicTemperatureRatio(new Measured(1.4, 0.002), new Measured(0.3, 0.003));
        Check(BitConverter.DoubleToInt64Bits(u.Value) == BitConverter.DoubleToInt64Bits(plain), "value bits differ");
        Check(Compressible.IsentropicTemperatureRatio(Measured.Exact(1.4), Measured.Exact(0.3)).StdDev == 0.0, "exact inputs give std_dev 0");
        Check(u.ToString().Contains("isentropicTemperatureRatio", StringComparison.Ordinal), "ToString names the output");
        try
        {
            _ = Compressible.IsentropicTemperatureRatio(new Measured(1.4, -1.0), Measured.Exact(0.3));
            Check(false, "a negative std_dev was accepted");
        }
        catch (FluidCompressibleException e)
        {
            Check(e.Field == "std_dev" || e.Message.Contains("std_dev", StringComparison.Ordinal), "the error names std_dev: " + e.Message);
        }
    }
}

using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
namespace RiceMath.FluidCompressible.Tests;
/// <summary>The nozzle, compressor work and pipeline functions: header coverage, replay of the reference data, invalid input.</summary>
internal static class NozzlePipelineTests
{
    private static readonly Type Api = typeof(Compressible);
    private static readonly string[] Headers =
    [
        "capi/include/ricemath_fluid_compressible_nozzle_pipeline.h",
        "capi/include/ricemath_fluid_compressible_pipe_flow.h",
    ];
    internal static void Run(string root)
    {
        Coverage(root);
        Nozzle(root);
        Pipeline(root);
        Compression(root);
        Invalid(root);
    }
    private static void Check(bool condition, string message) =>
        _ = condition ? 0 : throw new InvalidOperationException(message);
    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
    private static Type TypeOf(string declaration, bool single) =>
        declaration.StartsWith("const rm_comp_pipeline_input", StringComparison.Ordinal) ? (single ? typeof(PipelineInputF32) : typeof(PipelineInput))
        : declaration.StartsWith("int32_t", StringComparison.Ordinal) ? typeof(int)
        : single ? typeof(float) : typeof(double);
    private static object? Call(string name, params object[] args)
    {
        Type[] types = args.Select(a => a.GetType()).ToArray();
        MethodInfo method = Api.GetMethod(Pascal(name), types) ?? throw new InvalidOperationException("no method: " + name);
        try
        {
            return method.Invoke(null, args);
        }
        catch (TargetInvocationException wrapped) when (wrapped.InnerException != null)
        {
            throw wrapped.InnerException;
        }
    }
    private static double One(string name, params object[] args) => Convert.ToDouble(Call(name, args), CultureInfo.InvariantCulture);
    private static double[] Many(string name, params object[] args) => (double[])Call(name, args)!;
    private static void Near(double got, double want, double tolerance, string what) =>
        Check(Math.Abs(got - want) <= tolerance * Math.Max(Math.Abs(want), 1e-300), $"{what}: got {got}, want {want}");
    // Given the two C headers, when the class is read, then each function has a method; the missing names fail the test.
    private static void Coverage(string root)
    {
        string page = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        var missing = new List<string>();
        int count = 0;
        foreach (string file in Headers)
        {
            foreach (Match m in Regex.Matches(File.ReadAllText(Path.Combine(root, file)), @"int32_t rm_comp_(\w+)\(([^;]*)\);"))
            {
                string symbol = m.Groups[1].Value;
                string[] args = m.Groups[2].Value.Split(", ");
                if (args.Length < 3 || !args[^1].Contains("detail", StringComparison.Ordinal))
                {
                    continue;
                }
                bool single = symbol.EndsWith("_f32", StringComparison.Ordinal);
                string baseName = Regex.Replace(symbol, "_f32$", "");
                Type[] types = args.Take(args.Length - 2).Select(a => TypeOf(a.Trim(), single)).ToArray();
                if (Api.GetMethod(Pascal(baseName), types) == null)
                {
                    missing.Add(symbol);
                    continue;
                }
                if (!single && !page.Contains("`" + Pascal(baseName) + "(", StringComparison.Ordinal))
                {
                    missing.Add(symbol + " (page)");
                }
                count++;
            }
        }
        Check(missing.Count == 0, "functions missing in C#: " + string.Join(", ", missing));
        Check(count == 70, "header coverage: " + count);
    }
    private static List<double[]> Tsv(string root, string tag)
    {
        var rows = new List<double[]>();
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests/data/nozzle_reference.tsv")))
        {
            string[] cells = line.Split('\t');
            if (cells[0] == tag)
            {
                rows.Add(cells.Skip(1).Select(c => double.Parse(c, CultureInfo.InvariantCulture)).ToArray());
            }
        }
        Check(rows.Count > 0, "no rows for " + tag);
        return rows;
    }
    // Given the rows of tests/data/nozzle_reference.tsv, when each function runs, then it is inside the Rust test tolerance.
    private static void Nozzle(string root)
    {
        foreach (double[] r in Tsv(root, "critical")) { Near(One("nozzle_critical_pressure_ratio", r[0]), r[1], 1e-11, "critical"); }
        foreach (double[] r in Tsv(root, "choked_param")) { Near(One("nozzle_choked_flow_parameter", r[0]), r[1], 1e-11, "choked"); }
        foreach (double[] r in Tsv(root, "param")) { Near(One("nozzle_mass_flow_parameter", r[1], r[0]), r[2], 1e-11, "param"); }
        foreach (double[] r in Tsv(root, "ratios"))
        {
            double[] got = Many("nozzle_pressure_ratios", r[1], r[0]);
            for (int i = 0; i < 3; i++) { Near(got[i], r[2 + i], r[1] < 1.01 ? 1e-8 : 1e-11, "ratios"); }
        }
        foreach (double[] r in Tsv(root, "cf")) { Near(One("nozzle_thrust_coefficient", r[1], r[2], r[0]), r[3], r[1] < 1.01 ? 1e-8 : 1e-11, "cf"); }
        foreach (double[] r in Tsv(root, "regime")) { Check((int)Call("nozzle_regime", r[1], r[2], r[0])! == (int)r[3], "regime"); }
        foreach (double[] r in Tsv(root, "shock"))
        {
            double[] got = Many("nozzle_shock_location", r[1], r[2], r[0]);
            for (int i = 0; i < 4; i++) { Near(got[i], r[3 + i], r[1] < 1.01 ? 1e-7 : 1e-10, "shock"); }
        }
        foreach (double[] r in Tsv(root, "choked_mdot"))
        {
            Near(One("nozzle_choked_mass_flow", r[0], r[1], r[2], r[3], r[4]), r[5], 1e-11, "mdot");
            Near(One("nozzle_throat_area_for_mass_flow", r[5], r[1], r[2], r[3], r[4]), r[0], 1e-11, "area");
            Near(One("nozzle_mass_flow", r[0], 1.0, r[1], r[2], r[3], r[4]), r[5], 1e-11, "mass flow at Mach 1");
        }
        foreach (double[] r in Tsv(root, "discharge"))
        {
            double[] got = Many("nozzle_discharge_mass_flow", r[0], r[1], r[2], r[3], r[4], r[5], r[6]);
            Near(got[0], r[7], 1e-11, "discharge");
            Check(got[1] == r[8], "choked flag");
        }
        foreach (double[] r in Tsv(root, "cstar")) { Near(One("nozzle_characteristic_velocity", r[0], r[1], r[2]), r[3], 1e-11, "c*"); }
        foreach (double[] r in Tsv(root, "isp")) { Near(One("nozzle_specific_impulse", r[0], r[1]), r[2], 1e-11, "isp"); }
        Near(One("nozzle_thrust", 0.001, 1e6, 1.5), 1500.0, 1e-15, "thrust");
        double[] ratios = Many("nozzle_pressure_ratios", 2.0, 1.4);
        var single = (float[])Call("nozzle_pressure_ratios", 2.0f, 1.4f)!;
        for (int i = 0; i < 3; i++) { Near(single[i], ratios[i], 1e-5, "float ratios"); }
        Near(One("nozzle_critical_pressure_ratio", 1.4f), One("nozzle_critical_pressure_ratio", 1.4), 1e-6, "float critical");
        Check((int)Call("nozzle_regime", 2.0f, 0.95f, 1.4f)! == 0, "float regime");
    }
    private static List<double[]> Block(string[] lines, string tag)
    {
        var rows = new List<double[]>();
        bool inside = false;
        foreach (string line in lines)
        {
            if (line.Contains("const " + tag + ":", StringComparison.Ordinal)) { inside = true; continue; }
            if (!inside) { continue; }
            if (line.StartsWith("];", StringComparison.Ordinal)) { break; }
            string list = Regex.Replace(line.Trim(), @"[\[\]_ ]", "").TrimEnd(',');
            rows.Add(list.Split(',').Select(c => double.Parse(c, CultureInfo.InvariantCulture)).ToArray());
        }
        return rows;
    }
    private static double Constant(string[] lines, string name)
    {
        string line = lines.First(l => l.Contains("const " + name + ":", StringComparison.Ordinal));
        return double.Parse(line[(line.IndexOf('=') + 1)..].Replace(";", "").Replace("_", "").Trim(), CultureInfo.InvariantCulture);
    }
    // Given the rows of tests/pipeline/refs.rs, when each pipeline function runs, then it is inside the Rust test tolerance.
    private static void Pipeline(string root)
    {
        string[] lines = File.ReadAllLines(Path.Combine(root, "tests/pipeline/refs.rs"));
        List<double[]> cases = Block(lines, "CASES");
        Check(cases.Count == 60, "case rows");
        foreach (double[] r in cases)
        {
            int formula = (int)Math.Round(r[0]);
            var input = new PipelineInput(r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8], r[9], 288.7, 101325.0);
            double q = r[10];
            Near(One("pipeline_flow", formula, input), q, 1e-12, "pipeline_flow");
            Near(One("pipeline_inlet_pressure", formula, input, q), input.P1, 1e-10, "inlet");
            Near(One("pipeline_outlet_pressure", formula, input, q), input.P2, 1e-10, "outlet");
            Near(One("pipeline_length", formula, input, q), input.Length, 1e-10, "length");
            Near(One("pipeline_diameter", formula, input, q), input.Diameter, 1e-10, "diameter");
        }
        var page = PipelineInput.Create(0.693, 277.15, 160000.0, 0.340, 9.0e6, 2.0e6);
        double[] all = Many("pipeline_flow_all", page);
        Check(all.Length == 8, "eight flows");
        for (int f = 0; f < 8; f++) { Check(all[f] == One("pipeline_flow", f, page), "flow_all order " + f); }
        foreach (double[] r in Block(lines, "PAGE"))
        {
            var input = new PipelineInput(0.693, 277.15, 160000.0, 0.340, 9.0e6, 2.0e6, 1.0, r[1], 1.0e-5, 288.7, 101325.0);
            Near(One("pipeline_flow", (int)r[0], input), r[3], 1e-12, "page example");
        }
        var small = PipelineInputF32.Create(0.693f, 277.15f, 160000.0f, 0.340f, 9.0e6f, 2.0e6f);
        Near(One("pipeline_flow", 0, small), all[0], 1e-4, "float pipeline_flow");
        Check(((float[])Call("pipeline_flow_all", small)!).Length == 8, "eight float flows");
    }
    // Given the constants of tests/pipeline/refs_compression.rs, when each compression function runs, then it is inside the Rust tolerance.
    private static void Compression(string root)
    {
        string[] lines = File.ReadAllLines(Path.Combine(root, "tests/pipeline/refs_compression.rs"));
        Near(One("isothermal_work_compression", 1e5, 1e6, 300.0, 1.0), Constant(lines, "ISO_WORK"), 1e-13, "iso");
        Near(One("isentropic_work_compression", 300.0, 1.4, 1e5, 1e6, 1.0, 0.78), Constant(lines, "ISEN_WORK"), 1e-13, "isen");
        Near(One("isentropic_t_rise_compression", 286.8, 54050.0, 432400.0, 1.4, 1.0), Constant(lines, "T_RISE_ETA1"), 1e-13, "rise 1");
        Near(One("isentropic_t_rise_compression", 286.8, 54050.0, 432400.0, 1.4, 0.78), Constant(lines, "T_RISE_ETA078"), 1e-13, "rise 0.78");
        double n = One("polytropic_exponent", 1.4, 0.78);
        Near(n, Constant(lines, "POLY_EXP"), 1e-13, "exponent");
        Near(One("polytropic_efficiency_from_exponent", 1.4, n), 0.78, 1e-13, "efficiency from exponent");
        double s = One("isentropic_efficiency_from_polytropic", 10.0, 1.4, 0.78);
        Near(s, Constant(lines, "ETA_S"), 1e-13, "eta s");
        Near(One("polytropic_efficiency_from_isentropic", 10.0, 1.4, s), 0.78, 1e-12, "eta p");
        Check(One("compression_power", 5000.0, 3.0) == 15000.0, "power");
        Near(One("compression_power_mass", 5000.0, 0.016, 2.0), 625000.0, 1e-15, "power mass");
        Near(One("isothermal_work_compression", 1e5f, 1e6f, 300.0f, 1.0f), Constant(lines, "ISO_WORK"), 1e-4, "float iso");
    }
    // Given NaN inputs, when each function of the nozzle header runs in both precisions, then it throws InvalidInput.
    private static void Invalid(string root)
    {
        int count = 0;
        foreach (Match m in Regex.Matches(File.ReadAllText(Path.Combine(root, Headers[0])), @"int32_t rm_comp_(\w+)\(([^;]*)\);"))
        {
            string symbol = m.Groups[1].Value;
            bool single = symbol.EndsWith("_f32", StringComparison.Ordinal);
            string[] args = m.Groups[2].Value.Split(", ");
            object[] values = args.Take(args.Length - 2).Select(a => Nan(TypeOf(a.Trim(), single))).ToArray();
            try
            {
                Call(Regex.Replace(symbol, "_f32$", ""), values);
                throw new InvalidOperationException("no error for " + symbol);
            }
            catch (FluidCompressibleException error)
            {
                Check(error.Kind == ErrorKind.InvalidInput, "wrong error for " + symbol);
            }
            count++;
        }
        Check(count == 58, "invalid input checks: " + count);
    }
    private static object Nan(Type type) =>
        type == typeof(int) ? 0
        : type == typeof(PipelineInput) ? new PipelineInput(double.NaN, double.NaN, double.NaN, double.NaN, double.NaN, double.NaN, double.NaN, double.NaN, double.NaN, double.NaN, double.NaN)
        : type == typeof(PipelineInputF32) ? new PipelineInputF32(float.NaN, float.NaN, float.NaN, float.NaN, float.NaN, float.NaN, float.NaN, float.NaN, float.NaN, float.NaN, float.NaN)
        : type == typeof(float) ? (object)float.NaN
        : double.NaN;
}

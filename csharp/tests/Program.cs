using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.FluidCompressible.Tests;

internal static class Program
{
    private static readonly Type Api = typeof(Compressible);

    private static int Main(string[] args)
    {
        try
        {
            if (args.Length > 0 && args[0] == "loader-failure")
            {
                LoaderFailure();
                return 0;
            }

            string root = FindRoot();
            Coverage(root);
            Replay(root, single: false);
            Replay(root, single: true);
            Errors();
            PipeFlowX28Tests.Run(root);
            NozzlePipelineTests.Run(root);
            UncertainX28Tests.Run(root);
            UncertainCallsTests.Run(root);
            Threads();
#if !PACKAGE_REPLAY
            LoaderFailureInChild();
#endif
            Console.WriteLine("ALL C# TESTS PASSED");
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine("FAIL: " + error);
            return 1;
        }
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string FindRoot()
    {
        string? dir = Directory.GetCurrentDirectory();
        while (dir != null && !File.Exists(Path.Combine(dir, "capi/include/ricemath_fluid_compressible.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("run the tests inside the repository");
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static double Number(string text) => text switch
    {
        "nan" => double.NaN,
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(text, CultureInfo.InvariantCulture),
    };

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_fluid_compressible.h"));
        string page = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        int count = 0;
        foreach (Match m in Regex.Matches(header, @"(?:int32_t|const char \*)\s*(rm_comp_\w+)\(([^;]*)\);"))
        {
            string symbol = m.Groups[1].Value;
            bool single = symbol.EndsWith("_f32", StringComparison.Ordinal);
            string name = Pascal(Regex.Replace(symbol[8..], "_f32$", string.Empty));
            var types = new List<Type>();
            foreach (string raw in m.Groups[2].Value.Split(','))
            {
                string arg = raw.Trim();
                if (arg.Contains('*', StringComparison.Ordinal) || arg == "void")
                {
                    continue;
                }

                types.Add(arg.StartsWith("int32_t", StringComparison.Ordinal) ? typeof(int) : single ? typeof(float) : typeof(double));
            }

            MethodInfo? method = Api.GetMethod(name, types.ToArray());
            bool reason = page.Contains("`" + symbol + "`: no C# method because", StringComparison.Ordinal);
            Check(method != null || reason, "no method and no named reason: " + symbol);
            Check(page.Contains("`" + name + "(", StringComparison.Ordinal), "undocumented: " + symbol);
            count++;
        }

        Check(count == 104, "unexpected header function count: " + count);
        Console.WriteLine($"coverage: {count} C functions");
    }

    private static void Replay(string root, bool single)
    {
        string path = Path.Combine(root, "tests/fixtures", single ? "values_f32.tsv" : "values.tsv");
        var seen = new HashSet<string>();
        int count = 0;
        foreach (string line in File.ReadLines(path))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal) || string.IsNullOrWhiteSpace(line))
            {
                continue;
            }

            string[] f = line.Split('\t');
            var types = new List<Type>();
            var values = new List<object>();
            foreach (int i in new[] { 1, 3, 4 })
            {
                if (f[i] == "-")
                {
                    continue;
                }

                types.Add(single ? typeof(float) : typeof(double));
                values.Add(single ? (object)(float)Number(f[i]) : Number(f[i]));
            }

            if (f[2] != "-")
            {
                types.Add(typeof(int));
                values.Add(f[2] is "supersonic" or "strong" ? 1 : 0);
            }

            MethodInfo method = Api.GetMethod(Pascal(f[0]), types.ToArray()) ?? throw new InvalidOperationException("no method: " + f[0]);
            try
            {
                double got = Convert.ToDouble(method.Invoke(null, values.ToArray()), CultureInfo.InvariantCulture);
                Check(f[5] == "-", "missing error: " + line);
                double oracle = Number(f[6]);
                double bound = Number(f[9]) * Math.ScaleB(1.0, single ? -23 : -52) * Number(f[8]);
                Check(double.IsFinite(got) && Math.Abs(got - oracle) <= bound, $"oracle mismatch: {line} got {got} bound {bound}");
                if (f[10] != "-")
                {
                    double cross = Number(f[10]);
                    Check(Math.Abs(got - cross) <= bound + Math.Abs(cross - oracle), "cross mismatch: " + line);
                }
            }
            catch (TargetInvocationException wrapped) when (wrapped.InnerException is FluidCompressibleException error)
            {
                Check(f[5] != "-", $"unexpected error: {line}: {error.Message}");
                ErrorKind expected = f[5].StartsWith("InvalidInput:", StringComparison.Ordinal) ? ErrorKind.InvalidInput : ErrorKind.NoValue;
                Check(error.Kind == expected, "wrong kind: " + line);
                if (expected == ErrorKind.InvalidInput)
                {
                    Check(error.Field == f[5][13..], "wrong field: " + line);
                }
            }

            seen.Add(f[0]);
            count++;
        }

        Check(seen.Count == 50 && count > 6000, "incomplete replay");
        Console.WriteLine($"replay {(single ? "f32" : "f64")}: {count} rows, 50 functions");
    }

    private static void Errors()
    {
        try
        {
            Compressible.IsentropicTemperatureRatio(1.0, 2.0);
            throw new InvalidOperationException("invalid gamma accepted");
        }
        catch (FluidCompressibleException error)
        {
            Check(error.Kind == ErrorKind.InvalidInput, "kind");
            Check(error.Position == 0 && error.Field == "gamma", "argument detail");
            Check(error.Reason.Length > 0 && error.Message.Contains("InvalidInput", StringComparison.Ordinal), "message");
        }

        try
        {
            Compressible.IsentropicMachFromAreaRatio(1.4, 2.0, -1);
            throw new InvalidOperationException("invalid regime accepted");
        }
        catch (FluidCompressibleException error)
        {
            Check(error.Position == 2 && error.Field == "regime", "regime detail");
        }

        Check(Compressible.IsentropicTemperatureRatio(1.4, 0.0) == 1.0, "process recovers after an error");
        Check(Compressible.ErrorKind(257) == ErrorKind.InvalidInput, "decoder");
        Check(Compressible.ErrorKindName(257).Length > 0 && Compressible.StatusName(257).Length > 0 && Compressible.Version().Length > 0, "strings");
        Console.WriteLine("errors: typed details, decoding and recovery passed");
    }

    private static void Threads()
    {
        double expected = Compressible.IsentropicPressureRatio(1.4, 2.0);
        var failures = new System.Collections.Concurrent.ConcurrentBag<string>();
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            for (int i = 0; i < 2000; i++)
            {
                if (Compressible.IsentropicPressureRatio(1.4, 2.0) != expected)
                {
                    failures.Add("wrong value on thread " + t);
                }

                try
                {
                    Compressible.IsentropicPressureRatio(0.5, 2.0);
                    failures.Add("no error on thread " + t);
                }
                catch (FluidCompressibleException error) when (error.Field == "gamma")
                {
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check(failures.IsEmpty, "thread failure: " + string.Join(", ", failures.Take(3)));
        Console.WriteLine("threads: 4 threads passed");
    }

    private static void LoaderFailure()
    {
        try
        {
            Compressible.Version();
            throw new InvalidOperationException("load did not fail");
        }
        catch (DllNotFoundException error)
        {
            Check(error.Message.Contains("RICEMATH_FLUID_COMPRESSIBLE_LIB", StringComparison.Ordinal), "message names the variable");
            Check(error.Message.Contains("ricemath_fluid_compressible_capi", StringComparison.Ordinal), "message names the file");
        }
    }

    private static void LoaderFailureInChild()
    {
        var info = new ProcessStartInfo(Environment.ProcessPath!)
        {
            RedirectStandardError = true,
            RedirectStandardOutput = true,
        };
        info.ArgumentList.Add(Assembly.GetExecutingAssembly().Location);
        info.ArgumentList.Add("loader-failure");
        info.Environment["RICEMATH_FLUID_COMPRESSIBLE_LIB"] = "/nonexistent/none.so";
        info.Environment.Remove("LD_LIBRARY_PATH");
        info.Environment.Remove("DYLD_LIBRARY_PATH");
        using Process child = Process.Start(info)!;
        string output = child.StandardOutput.ReadToEnd() + child.StandardError.ReadToEnd();
        child.WaitForExit();
        Check(child.ExitCode == 0, "loader failure test: " + output);
        Console.WriteLine("loader: failure message names the variable and the file");
    }
}

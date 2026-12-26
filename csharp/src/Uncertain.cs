using System.Runtime.InteropServices;

namespace RiceMath.FluidCompressible;

/// <summary>A measured input: a value and its standard deviation.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation; 0 for an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Makes an input with no uncertainty.</summary>
    /// <param name="value">The nominal value.</param>
    /// <returns>The input with standard deviation 0.</returns>
    public static Measured Exact(double value) => new(value, 0.0);
}

/// <summary>The result of an uncertain call: a value, its standard deviation, the gradient and the warnings.</summary>
public sealed class Uncertain
{
    private readonly double stdDev;

    internal Uncertain(string output, double value, double stdDev, double[] gradient, string[] warnings, bool available)
    {
        Output = output;
        Value = value;
        this.stdDev = stdDev;
        Gradient = gradient;
        Warnings = warnings;
        IsAvailable = available;
    }

    /// <summary>Gets the name of the output.</summary>
    public string Output { get; }

    /// <summary>Gets the nominal value; the same bits as the plain call.</summary>
    public double Value { get; }

    /// <summary>Gets the standard deviation; throws <see cref="FluidCompressibleException"/> when <see cref="IsAvailable"/> is false.</summary>
    public double StdDev => IsAvailable ? stdDev : throw FluidCompressibleException.UnavailableOutput(Output);

    /// <summary>Gets the gradient of the output for each input, in the order of the plain call.</summary>
    public IReadOnlyList<double> Gradient { get; }

    /// <summary>Gets the warnings, for example <c>near_limit: gamma</c>.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets a value that is false when the output has no correct standard deviation.</summary>
    public bool IsAvailable { get; }

    /// <inheritdoc/>
    public override string ToString()
    {
        string text = IsAvailable
            ? string.Create(System.Globalization.CultureInfo.InvariantCulture, $"{Output} = {Value:R} +/- {stdDev:R}")
            : string.Create(System.Globalization.CultureInfo.InvariantCulture, $"{Output} = {Value:R} (std_dev unavailable)");
        return Warnings.Count == 0 ? text : text + " [" + string.Join("; ", Warnings) + "]";
    }
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeMeasuredOut
{
    public double Value;
    public double StdDev;
    public int Note;
}

public static partial class Compressible
{
    private static double[] PrepareUncertain(double[] values, double[] stdDevs, double[,]? correlation, int n)
    {
        ArgumentNullException.ThrowIfNull(values);
        ArgumentNullException.ThrowIfNull(stdDevs);
        if (values.Length != n)
        {
            throw new ArgumentException($"expected {n} values, found {values.Length}", nameof(values));
        }

        if (stdDevs.Length != n)
        {
            throw new ArgumentException($"expected {n} standard deviations, found {stdDevs.Length}", nameof(stdDevs));
        }

        var matrix = new double[n * n];
        if (correlation is null)
        {
            for (int i = 0; i < n; i++)
            {
                matrix[(i * n) + i] = 1.0;
            }
        }
        else
        {
            if (correlation.GetLength(0) != n || correlation.GetLength(1) != n)
            {
                throw new ArgumentException($"the correlation matrix must be {n} by {n}", nameof(correlation));
            }

            for (int i = 0; i < n; i++)
            {
                for (int j = 0; j < n; j++)
                {
                    matrix[(i * n) + j] = correlation[i, j];
                }
            }
        }

        return matrix;
    }

    private static Uncertain[] DecodeUncertain(NativeMeasuredOut[] raw, double[] gradient, string[] inputs, string[] outputs)
    {
        int n = inputs.Length;
        var result = new Uncertain[raw.Length];
        for (int k = 0; k < raw.Length; k++)
        {
            int kind = raw[k].Note & 255;
            int position = (raw[k].Note >> 8) - 1;
            var warnings = new List<string>();
            if (kind == 1)
            {
                warnings.Add("near_limit: " + (position >= 0 && position < n ? inputs[position] : string.Empty));
            }

            bool available = kind != 2;
            result[k] = new Uncertain(
                outputs[k],
                raw[k].Value,
                available ? raw[k].StdDev : double.NaN,
                gradient.Skip(k * n).Take(n).ToArray(),
                warnings.ToArray(),
                available);
        }

        return result;
    }
}

using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.FluidCompressible;

/// <summary>Thrown when the C library rejects a call. It copies every field of the C error detail.</summary>
public sealed class FluidCompressibleException : Exception
{
    private FluidCompressibleException(string message, ErrorKind kind, int code, uint set, ulong expected, ulong found, ulong index, double expectedValue, double foundValue, string field, string reason)
        : base(message)
    {
        Kind = kind;
        Code = code;
        Set = set;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
        Field = field;
        Reason = reason;
        Position = (code >> 8) - 1;
    }

    /// <summary>Gets the error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the encoded C code, for diagnostics.</summary>
    public int Code { get; }

    /// <summary>Gets the validity mask: 1 expected, 2 found, 4 index, 8 expected value, 16 found value.</summary>
    public uint Set { get; }

    /// <summary>Gets the expected count; valid when bit 1 of <see cref="Set"/> is set.</summary>
    public ulong Expected { get; }

    /// <summary>Gets the found count; valid when bit 2 of <see cref="Set"/> is set.</summary>
    public ulong Found { get; }

    /// <summary>Gets the index; valid when bit 4 of <see cref="Set"/> is set.</summary>
    public ulong Index { get; }

    /// <summary>Gets the expected value; valid when bit 8 of <see cref="Set"/> is set.</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets the found value; valid when bit 16 of <see cref="Set"/> is set.</summary>
    public double FoundValue { get; }

    /// <summary>Gets the name of the input that caused the error.</summary>
    public string Field { get; }

    /// <summary>Gets the reason text of the C library.</summary>
    public string Reason { get; }

    /// <summary>Gets the zero-based position of the C argument, or -1 when there is none.</summary>
    public int Position { get; }

    internal static FluidCompressibleException UnavailableOutput(string output)
    {
        const string reason = "the formula changes near the nominal point, so the standard deviation is not reliable";
        return new FluidCompressibleException($"output {output} is unavailable: {reason}", ErrorKind.Unavailable, 0, 0, 0, 0, 0, 0.0, 0.0, output, reason);
    }

    internal static FluidCompressibleException FromNative(int status, in NativeDetail detail)
    {
        var kind = (ErrorKind)Native.rm_comp_error_kind(status);
        string field = Text(detail.Field);
        string reason = Text(detail.Reason);
        string message = $"{kind}: {reason} (field '{field}', code {status})";
        return new FluidCompressibleException(message, kind, status, detail.Set, detail.Expected, detail.Found, detail.Index, detail.ExpectedValue, detail.FoundValue, field, reason);
    }

    private static string Text(ReadOnlySpan<byte> buffer)
    {
        int end = buffer.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? buffer : buffer[..end]);
    }
}

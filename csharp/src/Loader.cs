using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.FluidCompressible;

internal static class Loader
{
    internal const string Variable = "RICEMATH_FLUID_COMPRESSIBLE_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_fluid_compressible_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_fluid_compressible_capi.dylib"
        : "libricemath_fluid_compressible_capi.so";

    [ModuleInitializer]
    internal static void Register() =>
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return IntPtr.Zero;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file) && NativeLibrary.TryLoad(file, out IntPtr handle))
        {
            return handle;
        }

        string rid = RuntimeInformation.RuntimeIdentifier;
        string[] folders =
        [
            Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native"),
            Path.GetDirectoryName(assembly.Location) ?? AppContext.BaseDirectory,
            AppContext.BaseDirectory,
        ];
        foreach (string folder in folders)
        {
            if (NativeLibrary.TryLoad(Path.Combine(folder, FileName), out handle))
            {
                return handle;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out handle))
        {
            return handle;
        }

        throw new DllNotFoundException(
            $"Cannot load the ricemath C library. Set the environment variable {Variable} to the full path of {FileName}, or put {FileName} where the system finds it.");
    }
}

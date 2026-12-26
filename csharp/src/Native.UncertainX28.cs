using System.Runtime.InteropServices;

namespace RiceMath.FluidCompressible;

internal static partial class Native
{
    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_conical_shock_flow_taylor_maccoll_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref double cov, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_conical_shock_max_cone_angle_taylor_maccoll_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_conical_shock_wave_angle_taylor_maccoll_propagate(ref double values, ref double stdDevs, ref double correlation, int branch, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_shock_polar_velocity_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref double cov, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_shock_polar_pressure_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref double cov, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_regular_reflection_propagate(ref double values, ref double stdDevs, ref double correlation, int branch, ref NativeMeasuredOut result, ref double gradient, ref double cov, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_end_wall_reflected_shock_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_vibrational_gamma_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_vibrational_isentropic_mach_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_vibrational_isentropic_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_vibrational_normal_shock_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref double cov, ref NativeDetail detail);

}

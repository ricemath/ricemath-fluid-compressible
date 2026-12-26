using System.Runtime.InteropServices;

namespace RiceMath.FluidCompressible;

internal static partial class Native
{
    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_temperature_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_density_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_area_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_mach_from_temperature_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_mach_from_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_mach_from_density_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_mach_from_area_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, int regime, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_density_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_temperature_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_total_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_pitot_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_deflection_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_downstream_mach_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_max_deflection_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_max_deflection_wave_angle_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_sonic_wave_angle_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_sonic_deflection_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_prandtl_meyer_angle_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_prandtl_meyer_max_angle_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_prandtl_meyer_mach_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_expansion_fan_mach_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_mach_angle_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_temperature_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_density_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_velocity_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_total_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_friction_parameter_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_temperature_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_density_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_velocity_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_total_temperature_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_total_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_density_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_temperature_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_total_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_downstream_mach_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_mach_from_temperature_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_mach_from_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_mach_from_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_mach_from_friction_parameter_propagate(ref double values, ref double stdDevs, ref double correlation, int regime, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_mach_from_total_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, int regime, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_mach_from_total_temperature_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, int regime, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_mach_from_total_pressure_ratio_propagate(ref double values, ref double stdDevs, ref double correlation, int regime, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_wave_angle_propagate(ref double values, ref double stdDevs, ref double correlation, int branch, ref NativeMeasuredOut result, ref double gradient, ref NativeDetail detail);

}

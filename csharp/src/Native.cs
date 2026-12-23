using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.FluidCompressible;

[InlineArray(32)]
internal struct FieldBuffer
{
    private byte element0;
}

[InlineArray(128)]
internal struct ReasonBuffer
{
    private byte element0;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public FieldBuffer Field;
    public ReasonBuffer Reason;
}

internal static partial class Native
{
    internal const string Library = "ricemath_fluid_compressible_capi";

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_temperature_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_temperature_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_pressure_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_pressure_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_density_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_density_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_area_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_area_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_mach_from_temperature_ratio(double gamma, double ratio, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_mach_from_temperature_ratio_f32(float gamma, float ratio, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_mach_from_pressure_ratio(double gamma, double ratio, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_mach_from_pressure_ratio_f32(float gamma, float ratio, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_mach_from_density_ratio(double gamma, double ratio, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_mach_from_density_ratio_f32(float gamma, float ratio, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_mach_from_area_ratio(double gamma, double ratio, int regime, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_mach_from_area_ratio_f32(float gamma, float ratio, int regime, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_pressure_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_pressure_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_density_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_density_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_temperature_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_temperature_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_total_pressure_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_total_pressure_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_pitot_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_pitot_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_deflection(double gamma, double mach, double beta, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_deflection_f32(float gamma, float mach, float beta, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_downstream_mach(double gamma, double mach, double beta, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_downstream_mach_f32(float gamma, float mach, float beta, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_max_deflection(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_max_deflection_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_max_deflection_wave_angle(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_max_deflection_wave_angle_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_sonic_wave_angle(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_sonic_wave_angle_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_sonic_deflection(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_sonic_deflection_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_prandtl_meyer_angle(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_prandtl_meyer_angle_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_prandtl_meyer_max_angle(double gamma, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_prandtl_meyer_max_angle_f32(float gamma, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_prandtl_meyer_mach(double gamma, double nu, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_prandtl_meyer_mach_f32(float gamma, float nu, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_expansion_fan_mach(double gamma, double mach, double turn, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_expansion_fan_mach_f32(float gamma, float mach, float turn, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_mach_angle(double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_mach_angle_f32(float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_temperature_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_temperature_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_pressure_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_pressure_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_density_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_density_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_velocity_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_velocity_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_total_pressure_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_total_pressure_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_friction_parameter(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_friction_parameter_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_pressure_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_pressure_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_temperature_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_temperature_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_density_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_density_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_velocity_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_velocity_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_total_temperature_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_total_temperature_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_total_pressure_ratio(double gamma, double mach, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_total_pressure_ratio_f32(float gamma, float mach, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_pressure_ratio(double gamma, double ratio, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_pressure_ratio_f32(float gamma, float ratio, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_density_ratio(double gamma, double ratio, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_density_ratio_f32(float gamma, float ratio, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_temperature_ratio(double gamma, double ratio, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_temperature_ratio_f32(float gamma, float ratio, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_total_pressure_ratio(double gamma, double ratio, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_total_pressure_ratio_f32(float gamma, float ratio, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_downstream_mach(double gamma, double mach2, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_normal_shock_mach_from_downstream_mach_f32(float gamma, float mach2, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_mach_from_temperature_ratio(double gamma, double ratio, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_mach_from_temperature_ratio_f32(float gamma, float ratio, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_mach_from_pressure_ratio(double gamma, double ratio, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_mach_from_pressure_ratio_f32(float gamma, float ratio, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_mach_from_pressure_ratio(double gamma, double ratio, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_mach_from_pressure_ratio_f32(float gamma, float ratio, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_mach_from_friction_parameter(double gamma, double value, int regime, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_mach_from_friction_parameter_f32(float gamma, float value, int regime, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_mach_from_total_pressure_ratio(double gamma, double ratio, int regime, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_fanno_mach_from_total_pressure_ratio_f32(float gamma, float ratio, int regime, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_mach_from_total_temperature_ratio(double gamma, double ratio, int regime, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_mach_from_total_temperature_ratio_f32(float gamma, float ratio, int regime, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_mach_from_total_pressure_ratio(double gamma, double ratio, int regime, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_rayleigh_mach_from_total_pressure_ratio_f32(float gamma, float ratio, int regime, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_wave_angle(double gamma, double mach, double theta, int branch, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_wave_angle_f32(float gamma, float mach, float theta, int branch, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_error_kind(int code);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial IntPtr rm_comp_error_kind_name(int code);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial IntPtr rm_comp_status_name(int status);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial IntPtr rm_comp_version();
}

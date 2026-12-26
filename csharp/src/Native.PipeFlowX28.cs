using System.Runtime.InteropServices;

namespace RiceMath.FluidCompressible;

internal static partial class Native
{
    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_conical_shock_flow_taylor_maccoll(double gamma, double mach, double beta, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_conical_shock_flow_taylor_maccoll_f32(float gamma, float mach, float beta, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_conical_shock_max_cone_angle_taylor_maccoll(double gamma, double mach, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32(float gamma, float mach, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_conical_shock_wave_angle_taylor_maccoll(double gamma, double mach, double theta, int branch, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_conical_shock_wave_angle_taylor_maccoll_f32(float gamma, float mach, float theta, int branch, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_shock_polar_velocity(double gamma, double mach, double beta, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_shock_polar_velocity_f32(float gamma, float mach, float beta, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_shock_polar_pressure(double gamma, double mach, double beta, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_shock_polar_pressure_f32(float gamma, float mach, float beta, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_regular_reflection(double gamma, double mach, double beta, int branch, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_oblique_shock_regular_reflection_f32(float gamma, float mach, float beta, int branch, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_end_wall_reflected_shock_pressure_ratio(double gamma, double mach, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_end_wall_reflected_shock_pressure_ratio_f32(float gamma, float mach, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_vibrational_gamma(double gamma, double thetaV, double temperature, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_vibrational_gamma_f32(float gamma, float thetaV, float temperature, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_vibrational_isentropic_mach(double gamma, double thetaV, double totalTemperature, double temperature, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_vibrational_isentropic_mach_f32(float gamma, float thetaV, float totalTemperature, float temperature, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_vibrational_isentropic_pressure_ratio(double gamma, double thetaV, double totalTemperature, double temperature, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_vibrational_isentropic_pressure_ratio_f32(float gamma, float thetaV, float totalTemperature, float temperature, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_vibrational_normal_shock(double gamma, double thetaV, double mach, double temperature, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_vibrational_normal_shock_f32(float gamma, float thetaV, float mach, float temperature, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isothermal_choke_pressure_ratio(double loss, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isothermal_choke_pressure_ratio_f32(float loss, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isothermal_mass_flux(double p1, double p2, double temperature, double gasConstant, double frictionFactor, double length, double diameter, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isothermal_mass_flux_f32(float p1, float p2, float temperature, float gasConstant, float frictionFactor, float length, float diameter, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isothermal_outlet_pressure(double p1, double massFlux, double temperature, double gasConstant, double frictionFactor, double length, double diameter, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isothermal_outlet_pressure_f32(float p1, float massFlux, float temperature, float gasConstant, float frictionFactor, float length, float diameter, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isothermal_inlet_pressure(double p2, double massFlux, double temperature, double gasConstant, double frictionFactor, double length, double diameter, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isothermal_inlet_pressure_f32(float p2, float massFlux, float temperature, float gasConstant, float frictionFactor, float length, float diameter, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_adiabatic_mass_flux(double gamma, double p1, double t1, double p2, double gasConstant, double loss, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_adiabatic_mass_flux_f32(float gamma, float p1, float t1, float p2, float gasConstant, float loss, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_volumetric_flow_at_reference(double massFlow, double gasConstant, double referencePressure, double referenceTemperature, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_volumetric_flow_at_reference_f32(float massFlow, float gasConstant, float referencePressure, float referenceTemperature, ref float result, ref NativeDetail detail);

}

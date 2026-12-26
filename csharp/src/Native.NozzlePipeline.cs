using System.Runtime.InteropServices;

namespace RiceMath.FluidCompressible;

[StructLayout(LayoutKind.Sequential)]
internal struct NativePipelineInput
{
    public double Sg;
    public double TAvg;
    public double Length;
    public double Diameter;
    public double P1;
    public double P2;
    public double ZAvg;
    public double Efficiency;
    public double Viscosity;
    public double TStd;
    public double PStd;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativePipelineInputF32
{
    public float Sg;
    public float TAvg;
    public float Length;
    public float Diameter;
    public float P1;
    public float P2;
    public float ZAvg;
    public float Efficiency;
    public float Viscosity;
    public float TStd;
    public float PStd;
}

internal static partial class Native
{
    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_mass_flow_parameter(double mach, double k, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_mass_flow_parameter_f32(float mach, float k, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_choked_flow_parameter(double k, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_choked_flow_parameter_f32(float k, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_mass_flow(double area, double mach, double p0, double t0, double k, double r, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_mass_flow_f32(float area, float mach, float p0, float t0, float k, float r, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_choked_mass_flow(double throatArea, double p0, double t0, double k, double r, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_choked_mass_flow_f32(float throatArea, float p0, float t0, float k, float r, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_throat_area_for_mass_flow(double mdot, double p0, double t0, double k, double r, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_throat_area_for_mass_flow_f32(float mdot, float p0, float t0, float k, float r, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_critical_pressure_ratio(double k, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_critical_pressure_ratio_f32(float k, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_thrust_coefficient(double areaRatio, double ambientPressureRatio, double k, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_thrust_coefficient_f32(float areaRatio, float ambientPressureRatio, float k, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_thrust(double throatArea, double p0, double coefficient, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_thrust_f32(float throatArea, float p0, float coefficient, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_characteristic_velocity(double t0, double k, double r, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_characteristic_velocity_f32(float t0, float k, float r, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_specific_impulse(double thrustCoefficient, double characteristicVelocity, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_specific_impulse_f32(float thrustCoefficient, float characteristicVelocity, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_discharge_mass_flow(double area, double p0, double t0, double backPressure, double k, double r, double dischargeCoefficient, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_discharge_mass_flow_f32(float area, float p0, float t0, float backPressure, float k, float r, float dischargeCoefficient, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_pressure_ratios(double areaRatio, double k, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_pressure_ratios_f32(float areaRatio, float k, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_shock_location(double areaRatio, double backPressureRatio, double k, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_shock_location_f32(float areaRatio, float backPressureRatio, float k, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isothermal_work_compression(double p1, double p2, double t, double z, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isothermal_work_compression_f32(float p1, float p2, float t, float z, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_work_compression(double t1, double k, double p1, double p2, double z, double eta, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_work_compression_f32(float t1, float k, float p1, float p2, float z, float eta, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_t_rise_compression(double t1, double p1, double p2, double k, double eta, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_t_rise_compression_f32(float t1, float p1, float p2, float k, float eta, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_polytropic_exponent(double k, double etaP, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_polytropic_exponent_f32(float k, float etaP, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_polytropic_efficiency_from_exponent(double k, double n, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_polytropic_efficiency_from_exponent_f32(float k, float n, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_efficiency_from_polytropic(double pressureRatio, double k, double etaP, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_isentropic_efficiency_from_polytropic_f32(float pressureRatio, float k, float etaP, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_polytropic_efficiency_from_isentropic(double pressureRatio, double k, double etaS, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_polytropic_efficiency_from_isentropic_f32(float pressureRatio, float k, float etaS, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_compression_power(double workPerMol, double molarFlow, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_compression_power_f32(float workPerMol, float molarFlow, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_compression_power_mass(double workPerMol, double molarMass, double massFlow, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_compression_power_mass_f32(float workPerMol, float molarMass, float massFlow, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_regime(double areaRatio, double backPressureRatio, double k, out int result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_nozzle_regime_f32(float areaRatio, float backPressureRatio, float k, out int result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_pipeline_flow(int formula, in NativePipelineInput input, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_pipeline_flow_f32(int formula, in NativePipelineInputF32 input, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_pipeline_flow_all(in NativePipelineInput input, ref double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_pipeline_flow_all_f32(in NativePipelineInputF32 input, ref float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_pipeline_inlet_pressure(int formula, in NativePipelineInput input, double q, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_pipeline_inlet_pressure_f32(int formula, in NativePipelineInputF32 input, float q, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_pipeline_outlet_pressure(int formula, in NativePipelineInput input, double q, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_pipeline_outlet_pressure_f32(int formula, in NativePipelineInputF32 input, float q, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_pipeline_length(int formula, in NativePipelineInput input, double q, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_pipeline_length_f32(int formula, in NativePipelineInputF32 input, float q, out float result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_pipeline_diameter(int formula, in NativePipelineInput input, double q, out double result, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int rm_comp_pipeline_diameter_f32(int formula, in NativePipelineInputF32 input, float q, out float result, ref NativeDetail detail);
}

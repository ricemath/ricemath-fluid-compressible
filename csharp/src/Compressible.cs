using System.Runtime.InteropServices;

namespace RiceMath.FluidCompressible;

/// <summary>Perfect-gas compressible flow functions of the ricemath C library.</summary>
public static class Compressible
{
    /// <summary>Regime code for subsonic flow.</summary>
    public const int Subsonic = 0;

    /// <summary>Regime code for supersonic flow.</summary>
    public const int Supersonic = 1;

    /// <summary>Shock branch code for the weak shock.</summary>
    public const int Weak = 0;

    /// <summary>Shock branch code for the strong shock.</summary>
    public const int Strong = 1;

    static Compressible() => Loader.Register();

    /// <summary>Calls <c>rm_comp_isentropic_temperature_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double IsentropicTemperatureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_temperature_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_temperature_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float IsentropicTemperatureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_temperature_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double IsentropicPressureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_pressure_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float IsentropicPressureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_pressure_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_density_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double IsentropicDensityRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_density_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_density_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float IsentropicDensityRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_density_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_area_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double IsentropicAreaRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_area_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_area_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float IsentropicAreaRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_area_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_temperature_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double IsentropicMachFromTemperatureRatio(double gamma, double ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_mach_from_temperature_ratio(gamma, ratio, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_temperature_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float IsentropicMachFromTemperatureRatio(float gamma, float ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_mach_from_temperature_ratio_f32(gamma, ratio, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double IsentropicMachFromPressureRatio(double gamma, double ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_mach_from_pressure_ratio(gamma, ratio, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float IsentropicMachFromPressureRatio(float gamma, float ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_mach_from_pressure_ratio_f32(gamma, ratio, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_density_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double IsentropicMachFromDensityRatio(double gamma, double ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_mach_from_density_ratio(gamma, ratio, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_density_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float IsentropicMachFromDensityRatio(float gamma, float ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_mach_from_density_ratio_f32(gamma, ratio, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_area_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double IsentropicMachFromAreaRatio(double gamma, double ratio, int regime)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_mach_from_area_ratio(gamma, ratio, regime, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_area_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float IsentropicMachFromAreaRatio(float gamma, float ratio, int regime)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_mach_from_area_ratio_f32(gamma, ratio, regime, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double NormalShockMach(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_mach(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float NormalShockMach(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_mach_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double NormalShockPressureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_pressure_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float NormalShockPressureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_pressure_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_density_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double NormalShockDensityRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_density_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_density_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float NormalShockDensityRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_density_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_temperature_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double NormalShockTemperatureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_temperature_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_temperature_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float NormalShockTemperatureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_temperature_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_total_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double NormalShockTotalPressureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_total_pressure_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_total_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float NormalShockTotalPressureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_total_pressure_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_pitot_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double NormalShockPitotRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_pitot_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_pitot_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float NormalShockPitotRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_pitot_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_deflection</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double ObliqueShockDeflection(double gamma, double mach, double beta)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_deflection(gamma, mach, beta, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_deflection_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float ObliqueShockDeflection(float gamma, float mach, float beta)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_deflection_f32(gamma, mach, beta, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_downstream_mach</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double ObliqueShockDownstreamMach(double gamma, double mach, double beta)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_downstream_mach(gamma, mach, beta, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_downstream_mach_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float ObliqueShockDownstreamMach(float gamma, float mach, float beta)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_downstream_mach_f32(gamma, mach, beta, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_max_deflection</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double ObliqueShockMaxDeflection(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_max_deflection(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_max_deflection_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float ObliqueShockMaxDeflection(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_max_deflection_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_max_deflection_wave_angle</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double ObliqueShockMaxDeflectionWaveAngle(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_max_deflection_wave_angle(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_max_deflection_wave_angle_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float ObliqueShockMaxDeflectionWaveAngle(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_max_deflection_wave_angle_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_sonic_wave_angle</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double ObliqueShockSonicWaveAngle(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_sonic_wave_angle(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_sonic_wave_angle_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float ObliqueShockSonicWaveAngle(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_sonic_wave_angle_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_sonic_deflection</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double ObliqueShockSonicDeflection(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_sonic_deflection(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_sonic_deflection_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float ObliqueShockSonicDeflection(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_sonic_deflection_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_prandtl_meyer_angle</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double PrandtlMeyerAngle(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_prandtl_meyer_angle(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_prandtl_meyer_angle_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float PrandtlMeyerAngle(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_prandtl_meyer_angle_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_prandtl_meyer_max_angle</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double PrandtlMeyerMaxAngle(double gamma)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_prandtl_meyer_max_angle(gamma, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_prandtl_meyer_max_angle_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float PrandtlMeyerMaxAngle(float gamma)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_prandtl_meyer_max_angle_f32(gamma, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_prandtl_meyer_mach</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double PrandtlMeyerMach(double gamma, double nu)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_prandtl_meyer_mach(gamma, nu, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_prandtl_meyer_mach_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float PrandtlMeyerMach(float gamma, float nu)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_prandtl_meyer_mach_f32(gamma, nu, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_expansion_fan_mach</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double ExpansionFanMach(double gamma, double mach, double turn)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_expansion_fan_mach(gamma, mach, turn, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_expansion_fan_mach_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float ExpansionFanMach(float gamma, float mach, float turn)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_expansion_fan_mach_f32(gamma, mach, turn, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_mach_angle</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double MachAngle(double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_mach_angle(mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_mach_angle_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float MachAngle(float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_mach_angle_f32(mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_temperature_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double FannoTemperatureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_temperature_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_temperature_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float FannoTemperatureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_temperature_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double FannoPressureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_pressure_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float FannoPressureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_pressure_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_density_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double FannoDensityRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_density_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_density_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float FannoDensityRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_density_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_velocity_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double FannoVelocityRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_velocity_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_velocity_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float FannoVelocityRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_velocity_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_total_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double FannoTotalPressureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_total_pressure_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_total_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float FannoTotalPressureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_total_pressure_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_friction_parameter</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double FannoFrictionParameter(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_friction_parameter(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_friction_parameter_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float FannoFrictionParameter(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_friction_parameter_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double RayleighPressureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_pressure_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float RayleighPressureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_pressure_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_temperature_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double RayleighTemperatureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_temperature_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_temperature_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float RayleighTemperatureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_temperature_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_density_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double RayleighDensityRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_density_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_density_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float RayleighDensityRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_density_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_velocity_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double RayleighVelocityRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_velocity_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_velocity_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float RayleighVelocityRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_velocity_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_total_temperature_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double RayleighTotalTemperatureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_total_temperature_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_total_temperature_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float RayleighTotalTemperatureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_total_temperature_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_total_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double RayleighTotalPressureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_total_pressure_ratio(gamma, mach, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_total_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float RayleighTotalPressureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_total_pressure_ratio_f32(gamma, mach, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double NormalShockMachFromPressureRatio(double gamma, double ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_mach_from_pressure_ratio(gamma, ratio, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float NormalShockMachFromPressureRatio(float gamma, float ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_mach_from_pressure_ratio_f32(gamma, ratio, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_density_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double NormalShockMachFromDensityRatio(double gamma, double ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_mach_from_density_ratio(gamma, ratio, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_density_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float NormalShockMachFromDensityRatio(float gamma, float ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_mach_from_density_ratio_f32(gamma, ratio, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_temperature_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double NormalShockMachFromTemperatureRatio(double gamma, double ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_mach_from_temperature_ratio(gamma, ratio, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_temperature_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float NormalShockMachFromTemperatureRatio(float gamma, float ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_mach_from_temperature_ratio_f32(gamma, ratio, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_total_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double NormalShockMachFromTotalPressureRatio(double gamma, double ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_mach_from_total_pressure_ratio(gamma, ratio, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_total_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float NormalShockMachFromTotalPressureRatio(float gamma, float ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_mach_from_total_pressure_ratio_f32(gamma, ratio, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_downstream_mach</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double NormalShockMachFromDownstreamMach(double gamma, double mach2)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_mach_from_downstream_mach(gamma, mach2, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_downstream_mach_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float NormalShockMachFromDownstreamMach(float gamma, float mach2)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_normal_shock_mach_from_downstream_mach_f32(gamma, mach2, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_mach_from_temperature_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double FannoMachFromTemperatureRatio(double gamma, double ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_mach_from_temperature_ratio(gamma, ratio, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_mach_from_temperature_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float FannoMachFromTemperatureRatio(float gamma, float ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_mach_from_temperature_ratio_f32(gamma, ratio, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_mach_from_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double FannoMachFromPressureRatio(double gamma, double ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_mach_from_pressure_ratio(gamma, ratio, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_mach_from_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float FannoMachFromPressureRatio(float gamma, float ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_mach_from_pressure_ratio_f32(gamma, ratio, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_mach_from_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double RayleighMachFromPressureRatio(double gamma, double ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_mach_from_pressure_ratio(gamma, ratio, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_mach_from_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float RayleighMachFromPressureRatio(float gamma, float ratio)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_mach_from_pressure_ratio_f32(gamma, ratio, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_mach_from_friction_parameter</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double FannoMachFromFrictionParameter(double gamma, double value, int regime)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_mach_from_friction_parameter(gamma, value, regime, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_mach_from_friction_parameter_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float FannoMachFromFrictionParameter(float gamma, float value, int regime)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_mach_from_friction_parameter_f32(gamma, value, regime, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_mach_from_total_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double FannoMachFromTotalPressureRatio(double gamma, double ratio, int regime)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_mach_from_total_pressure_ratio(gamma, ratio, regime, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_fanno_mach_from_total_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float FannoMachFromTotalPressureRatio(float gamma, float ratio, int regime)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_fanno_mach_from_total_pressure_ratio_f32(gamma, ratio, regime, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_mach_from_total_temperature_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double RayleighMachFromTotalTemperatureRatio(double gamma, double ratio, int regime)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_mach_from_total_temperature_ratio(gamma, ratio, regime, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_mach_from_total_temperature_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float RayleighMachFromTotalTemperatureRatio(float gamma, float ratio, int regime)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_mach_from_total_temperature_ratio_f32(gamma, ratio, regime, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_mach_from_total_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double RayleighMachFromTotalPressureRatio(double gamma, double ratio, int regime)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_mach_from_total_pressure_ratio(gamma, ratio, regime, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_rayleigh_mach_from_total_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float RayleighMachFromTotalPressureRatio(float gamma, float ratio, int regime)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_rayleigh_mach_from_total_pressure_ratio_f32(gamma, ratio, regime, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_wave_angle</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double ObliqueShockWaveAngle(double gamma, double mach, double theta, int branch)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_wave_angle(gamma, mach, theta, branch, out double result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_wave_angle_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float ObliqueShockWaveAngle(float gamma, float mach, float theta, int branch)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_oblique_shock_wave_angle_f32(gamma, mach, theta, branch, out float result, ref detail);
        if (status != 0)
        {
            throw FluidCompressibleException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Returns the error kind of an encoded C status.</summary>
    public static ErrorKind ErrorKind(int code) => (ErrorKind)Native.rm_comp_error_kind(code);

    /// <summary>Calls <c>rm_comp_error_kind_name</c> and returns its static text.</summary>
    public static string ErrorKindName(int code) =>
        Marshal.PtrToStringUTF8(Native.rm_comp_error_kind_name(code)) ?? string.Empty;

    /// <summary>Calls <c>rm_comp_status_name</c> and returns its static text.</summary>
    public static string StatusName(int status) =>
        Marshal.PtrToStringUTF8(Native.rm_comp_status_name(status)) ?? string.Empty;

    /// <summary>Calls <c>rm_comp_version</c> and returns its static text.</summary>
    public static string Version() =>
        Marshal.PtrToStringUTF8(Native.rm_comp_version()) ?? string.Empty;
}

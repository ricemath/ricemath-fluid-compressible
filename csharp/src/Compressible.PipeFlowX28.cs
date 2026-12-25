using System.Runtime.InteropServices;

namespace RiceMath.FluidCompressible;

public static partial class Compressible
{
    /// <summary>Calls <c>rm_comp_conical_shock_flow_taylor_maccoll</c>; throws <see cref="FluidCompressibleException"/> on an error. The 3 numbers are, in order: cone angle (radian), surface Mach number, pressure ratio p_cone/p1.</summary>
    public static double[] ConicalShockFlowTaylorMaccoll(double gamma, double mach, double beta)
    {
        var detail = default(NativeDetail);
        var result = new double[3];
        int status = Native.rm_comp_conical_shock_flow_taylor_maccoll(gamma, mach, beta, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_conical_shock_flow_taylor_maccoll_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The 3 numbers are, in order: cone angle (radian), surface Mach number, pressure ratio p_cone/p1.</summary>
    public static float[] ConicalShockFlowTaylorMaccoll(float gamma, float mach, float beta)
    {
        var detail = default(NativeDetail);
        var result = new float[3];
        int status = Native.rm_comp_conical_shock_flow_taylor_maccoll_f32(gamma, mach, beta, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_conical_shock_max_cone_angle_taylor_maccoll</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double ConicalShockMaxConeAngleTaylorMaccoll(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        double result = 0;
        int status = Native.rm_comp_conical_shock_max_cone_angle_taylor_maccoll(gamma, mach, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float ConicalShockMaxConeAngleTaylorMaccoll(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        float result = 0;
        int status = Native.rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32(gamma, mach, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_conical_shock_wave_angle_taylor_maccoll</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double ConicalShockWaveAngleTaylorMaccoll(double gamma, double mach, double theta, int branch)
    {
        var detail = default(NativeDetail);
        double result = 0;
        int status = Native.rm_comp_conical_shock_wave_angle_taylor_maccoll(gamma, mach, theta, branch, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_conical_shock_wave_angle_taylor_maccoll_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float ConicalShockWaveAngleTaylorMaccoll(float gamma, float mach, float theta, int branch)
    {
        var detail = default(NativeDetail);
        float result = 0;
        int status = Native.rm_comp_conical_shock_wave_angle_taylor_maccoll_f32(gamma, mach, theta, branch, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_shock_polar_velocity</c>; throws <see cref="FluidCompressibleException"/> on an error. The 2 numbers are, in order: u/V1, v/V1.</summary>
    public static double[] ShockPolarVelocity(double gamma, double mach, double beta)
    {
        var detail = default(NativeDetail);
        var result = new double[2];
        int status = Native.rm_comp_shock_polar_velocity(gamma, mach, beta, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_shock_polar_velocity_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The 2 numbers are, in order: u/V1, v/V1.</summary>
    public static float[] ShockPolarVelocity(float gamma, float mach, float beta)
    {
        var detail = default(NativeDetail);
        var result = new float[2];
        int status = Native.rm_comp_shock_polar_velocity_f32(gamma, mach, beta, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_shock_polar_pressure</c>; throws <see cref="FluidCompressibleException"/> on an error. The 2 numbers are, in order: deflection (radian), pressure ratio p2/p1.</summary>
    public static double[] ShockPolarPressure(double gamma, double mach, double beta)
    {
        var detail = default(NativeDetail);
        var result = new double[2];
        int status = Native.rm_comp_shock_polar_pressure(gamma, mach, beta, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_shock_polar_pressure_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The 2 numbers are, in order: deflection (radian), pressure ratio p2/p1.</summary>
    public static float[] ShockPolarPressure(float gamma, float mach, float beta)
    {
        var detail = default(NativeDetail);
        var result = new float[2];
        int status = Native.rm_comp_shock_polar_pressure_f32(gamma, mach, beta, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_regular_reflection</c>; throws <see cref="FluidCompressibleException"/> on an error. The 6 numbers are, in order: deflection (radian), intermediate Mach number, reflected wave angle (radian), wall angle (radian), downstream Mach number, pressure ratio p3/p1.</summary>
    public static double[] ObliqueShockRegularReflection(double gamma, double mach, double beta, int branch)
    {
        var detail = default(NativeDetail);
        var result = new double[6];
        int status = Native.rm_comp_oblique_shock_regular_reflection(gamma, mach, beta, branch, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_regular_reflection_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The 6 numbers are, in order: deflection (radian), intermediate Mach number, reflected wave angle (radian), wall angle (radian), downstream Mach number, pressure ratio p3/p1.</summary>
    public static float[] ObliqueShockRegularReflection(float gamma, float mach, float beta, int branch)
    {
        var detail = default(NativeDetail);
        var result = new float[6];
        int status = Native.rm_comp_oblique_shock_regular_reflection_f32(gamma, mach, beta, branch, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_end_wall_reflected_shock_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double EndWallReflectedShockPressureRatio(double gamma, double mach)
    {
        var detail = default(NativeDetail);
        double result = 0;
        int status = Native.rm_comp_end_wall_reflected_shock_pressure_ratio(gamma, mach, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_end_wall_reflected_shock_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float EndWallReflectedShockPressureRatio(float gamma, float mach)
    {
        var detail = default(NativeDetail);
        float result = 0;
        int status = Native.rm_comp_end_wall_reflected_shock_pressure_ratio_f32(gamma, mach, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_vibrational_gamma</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double VibrationalGamma(double gamma, double thetaV, double temperature)
    {
        var detail = default(NativeDetail);
        double result = 0;
        int status = Native.rm_comp_vibrational_gamma(gamma, thetaV, temperature, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_vibrational_gamma_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float VibrationalGamma(float gamma, float thetaV, float temperature)
    {
        var detail = default(NativeDetail);
        float result = 0;
        int status = Native.rm_comp_vibrational_gamma_f32(gamma, thetaV, temperature, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_vibrational_isentropic_mach</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double VibrationalIsentropicMach(double gamma, double thetaV, double totalTemperature, double temperature)
    {
        var detail = default(NativeDetail);
        double result = 0;
        int status = Native.rm_comp_vibrational_isentropic_mach(gamma, thetaV, totalTemperature, temperature, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_vibrational_isentropic_mach_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float VibrationalIsentropicMach(float gamma, float thetaV, float totalTemperature, float temperature)
    {
        var detail = default(NativeDetail);
        float result = 0;
        int status = Native.rm_comp_vibrational_isentropic_mach_f32(gamma, thetaV, totalTemperature, temperature, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_vibrational_isentropic_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double VibrationalIsentropicPressureRatio(double gamma, double thetaV, double totalTemperature, double temperature)
    {
        var detail = default(NativeDetail);
        double result = 0;
        int status = Native.rm_comp_vibrational_isentropic_pressure_ratio(gamma, thetaV, totalTemperature, temperature, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_vibrational_isentropic_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float VibrationalIsentropicPressureRatio(float gamma, float thetaV, float totalTemperature, float temperature)
    {
        var detail = default(NativeDetail);
        float result = 0;
        int status = Native.rm_comp_vibrational_isentropic_pressure_ratio_f32(gamma, thetaV, totalTemperature, temperature, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_vibrational_normal_shock</c>; throws <see cref="FluidCompressibleException"/> on an error. The 3 numbers are, in order: pressure ratio, density ratio, temperature ratio.</summary>
    public static double[] VibrationalNormalShock(double gamma, double thetaV, double mach, double temperature)
    {
        var detail = default(NativeDetail);
        var result = new double[3];
        int status = Native.rm_comp_vibrational_normal_shock(gamma, thetaV, mach, temperature, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_vibrational_normal_shock_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The 3 numbers are, in order: pressure ratio, density ratio, temperature ratio.</summary>
    public static float[] VibrationalNormalShock(float gamma, float thetaV, float mach, float temperature)
    {
        var detail = default(NativeDetail);
        var result = new float[3];
        int status = Native.rm_comp_vibrational_normal_shock_f32(gamma, thetaV, mach, temperature, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_isothermal_choke_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double IsothermalChokePressureRatio(double loss)
    {
        var detail = default(NativeDetail);
        double result = 0;
        int status = Native.rm_comp_isothermal_choke_pressure_ratio(loss, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_isothermal_choke_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float IsothermalChokePressureRatio(float loss)
    {
        var detail = default(NativeDetail);
        float result = 0;
        int status = Native.rm_comp_isothermal_choke_pressure_ratio_f32(loss, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_isothermal_mass_flux</c>; throws <see cref="FluidCompressibleException"/> on an error. The 3 numbers are, in order: mass flux (kg/(m^2 s)), outlet pressure (Pa), choked (1.0 or 0.0).</summary>
    public static double[] IsothermalMassFlux(double p1, double p2, double temperature, double gasConstant, double frictionFactor, double length, double diameter)
    {
        var detail = default(NativeDetail);
        var result = new double[3];
        int status = Native.rm_comp_isothermal_mass_flux(p1, p2, temperature, gasConstant, frictionFactor, length, diameter, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_isothermal_mass_flux_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The 3 numbers are, in order: mass flux (kg/(m^2 s)), outlet pressure (Pa), choked (1.0 or 0.0).</summary>
    public static float[] IsothermalMassFlux(float p1, float p2, float temperature, float gasConstant, float frictionFactor, float length, float diameter)
    {
        var detail = default(NativeDetail);
        var result = new float[3];
        int status = Native.rm_comp_isothermal_mass_flux_f32(p1, p2, temperature, gasConstant, frictionFactor, length, diameter, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_isothermal_outlet_pressure</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double IsothermalOutletPressure(double p1, double massFlux, double temperature, double gasConstant, double frictionFactor, double length, double diameter)
    {
        var detail = default(NativeDetail);
        double result = 0;
        int status = Native.rm_comp_isothermal_outlet_pressure(p1, massFlux, temperature, gasConstant, frictionFactor, length, diameter, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_isothermal_outlet_pressure_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float IsothermalOutletPressure(float p1, float massFlux, float temperature, float gasConstant, float frictionFactor, float length, float diameter)
    {
        var detail = default(NativeDetail);
        float result = 0;
        int status = Native.rm_comp_isothermal_outlet_pressure_f32(p1, massFlux, temperature, gasConstant, frictionFactor, length, diameter, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_isothermal_inlet_pressure</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double IsothermalInletPressure(double p2, double massFlux, double temperature, double gasConstant, double frictionFactor, double length, double diameter)
    {
        var detail = default(NativeDetail);
        double result = 0;
        int status = Native.rm_comp_isothermal_inlet_pressure(p2, massFlux, temperature, gasConstant, frictionFactor, length, diameter, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_isothermal_inlet_pressure_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float IsothermalInletPressure(float p2, float massFlux, float temperature, float gasConstant, float frictionFactor, float length, float diameter)
    {
        var detail = default(NativeDetail);
        float result = 0;
        int status = Native.rm_comp_isothermal_inlet_pressure_f32(p2, massFlux, temperature, gasConstant, frictionFactor, length, diameter, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_adiabatic_mass_flux</c>; throws <see cref="FluidCompressibleException"/> on an error. The 6 numbers are, in order: mass flux (kg/(m^2 s)), Mach 1, Mach 2, outlet temperature (K), outlet pressure (Pa), choked (1.0 or 0.0).</summary>
    public static double[] AdiabaticMassFlux(double gamma, double p1, double t1, double p2, double gasConstant, double loss)
    {
        var detail = default(NativeDetail);
        var result = new double[6];
        int status = Native.rm_comp_adiabatic_mass_flux(gamma, p1, t1, p2, gasConstant, loss, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_adiabatic_mass_flux_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The 6 numbers are, in order: mass flux (kg/(m^2 s)), Mach 1, Mach 2, outlet temperature (K), outlet pressure (Pa), choked (1.0 or 0.0).</summary>
    public static float[] AdiabaticMassFlux(float gamma, float p1, float t1, float p2, float gasConstant, float loss)
    {
        var detail = default(NativeDetail);
        var result = new float[6];
        int status = Native.rm_comp_adiabatic_mass_flux_f32(gamma, p1, t1, p2, gasConstant, loss, ref result[0], ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_volumetric_flow_at_reference</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static double VolumetricFlowAtReference(double massFlow, double gasConstant, double referencePressure, double referenceTemperature)
    {
        var detail = default(NativeDetail);
        double result = 0;
        int status = Native.rm_comp_volumetric_flow_at_reference(massFlow, gasConstant, referencePressure, referenceTemperature, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

    /// <summary>Calls <c>rm_comp_volumetric_flow_at_reference_f32</c>; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static float VolumetricFlowAtReference(float massFlow, float gasConstant, float referencePressure, float referenceTemperature)
    {
        var detail = default(NativeDetail);
        float result = 0;
        int status = Native.rm_comp_volumetric_flow_at_reference_f32(massFlow, gasConstant, referencePressure, referenceTemperature, ref result, ref detail);
        Check(status, in detail);

        return result;
    }

}

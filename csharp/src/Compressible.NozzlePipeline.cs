namespace RiceMath.FluidCompressible;

/// <summary>The pipeline input of the double functions: gas, pipe and standard state, in SI units.</summary>
public readonly record struct PipelineInput(double Sg, double TAvg, double Length, double Diameter, double P1, double P2, double ZAvg, double Efficiency, double Viscosity, double TStd, double PStd)
{
    /// <summary>Makes an input with the defaults: Z 1, efficiency 1, viscosity 1e-5 Pa s, standard state 288.7 K and 101325 Pa.</summary>
    public static PipelineInput Create(double sg, double tAvg, double length, double diameter, double p1, double p2) =>
        new(sg, tAvg, length, diameter, p1, p2, 1.0, 1.0, 1.0e-5, 288.7, 101325.0);
}

/// <summary>The pipeline input of the float functions: gas, pipe and standard state, in SI units.</summary>
public readonly record struct PipelineInputF32(float Sg, float TAvg, float Length, float Diameter, float P1, float P2, float ZAvg, float Efficiency, float Viscosity, float TStd, float PStd)
{
    /// <summary>Makes an input with the defaults: Z 1, efficiency 1, viscosity 1e-5 Pa s, standard state 288.7 K and 101325 Pa.</summary>
    public static PipelineInputF32 Create(float sg, float tAvg, float length, float diameter, float p1, float p2) =>
        new(sg, tAvg, length, diameter, p1, p2, 1.0f, 1.0f, 1.0e-5f, 288.7f, 101325.0f);
}

public static partial class Compressible
{
    /// <summary>Calls <c>rm_comp_nozzle_mass_flow_parameter</c>; throws <see cref="FluidCompressibleException"/> on an error. The mass flow parameter at the Mach number (no unit).</summary>
    public static double NozzleMassFlowParameter(double mach, double k)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_mass_flow_parameter(mach, k, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_mass_flow_parameter_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The mass flow parameter at the Mach number (no unit).</summary>
    public static float NozzleMassFlowParameter(float mach, float k)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_mass_flow_parameter_f32(mach, k, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_choked_flow_parameter</c>; throws <see cref="FluidCompressibleException"/> on an error. The mass flow parameter at Mach 1 (no unit).</summary>
    public static double NozzleChokedFlowParameter(double k)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_choked_flow_parameter(k, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_choked_flow_parameter_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The mass flow parameter at Mach 1 (no unit).</summary>
    public static float NozzleChokedFlowParameter(float k)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_choked_flow_parameter_f32(k, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_mass_flow</c>; throws <see cref="FluidCompressibleException"/> on an error. The mass flow (kg/s).</summary>
    public static double NozzleMassFlow(double area, double mach, double p0, double t0, double k, double r)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_mass_flow(area, mach, p0, t0, k, r, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_mass_flow_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The mass flow (kg/s).</summary>
    public static float NozzleMassFlow(float area, float mach, float p0, float t0, float k, float r)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_mass_flow_f32(area, mach, p0, t0, k, r, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_choked_mass_flow</c>; throws <see cref="FluidCompressibleException"/> on an error. The mass flow of the choked throat (kg/s).</summary>
    public static double NozzleChokedMassFlow(double throatArea, double p0, double t0, double k, double r)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_choked_mass_flow(throatArea, p0, t0, k, r, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_choked_mass_flow_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The mass flow of the choked throat (kg/s).</summary>
    public static float NozzleChokedMassFlow(float throatArea, float p0, float t0, float k, float r)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_choked_mass_flow_f32(throatArea, p0, t0, k, r, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_throat_area_for_mass_flow</c>; throws <see cref="FluidCompressibleException"/> on an error. The throat area that passes the mass flow when choked (m^2).</summary>
    public static double NozzleThroatAreaForMassFlow(double mdot, double p0, double t0, double k, double r)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_throat_area_for_mass_flow(mdot, p0, t0, k, r, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_throat_area_for_mass_flow_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The throat area that passes the mass flow when choked (m^2).</summary>
    public static float NozzleThroatAreaForMassFlow(float mdot, float p0, float t0, float k, float r)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_throat_area_for_mass_flow_f32(mdot, p0, t0, k, r, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_critical_pressure_ratio</c>; throws <see cref="FluidCompressibleException"/> on an error. The critical pressure ratio, the throat pressure over the stagnation pressure at which the throat chokes (no unit).</summary>
    public static double NozzleCriticalPressureRatio(double k)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_critical_pressure_ratio(k, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_critical_pressure_ratio_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The critical pressure ratio, the throat pressure over the stagnation pressure at which the throat chokes (no unit).</summary>
    public static float NozzleCriticalPressureRatio(float k)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_critical_pressure_ratio_f32(k, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_thrust_coefficient</c>; throws <see cref="FluidCompressibleException"/> on an error. The thrust coefficient (no unit).</summary>
    public static double NozzleThrustCoefficient(double areaRatio, double ambientPressureRatio, double k)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_thrust_coefficient(areaRatio, ambientPressureRatio, k, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_thrust_coefficient_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The thrust coefficient (no unit).</summary>
    public static float NozzleThrustCoefficient(float areaRatio, float ambientPressureRatio, float k)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_thrust_coefficient_f32(areaRatio, ambientPressureRatio, k, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_thrust</c>; throws <see cref="FluidCompressibleException"/> on an error. The thrust (N).</summary>
    public static double NozzleThrust(double throatArea, double p0, double coefficient)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_thrust(throatArea, p0, coefficient, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_thrust_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The thrust (N).</summary>
    public static float NozzleThrust(float throatArea, float p0, float coefficient)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_thrust_f32(throatArea, p0, coefficient, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_characteristic_velocity</c>; throws <see cref="FluidCompressibleException"/> on an error. The characteristic velocity (m/s).</summary>
    public static double NozzleCharacteristicVelocity(double t0, double k, double r)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_characteristic_velocity(t0, k, r, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_characteristic_velocity_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The characteristic velocity (m/s).</summary>
    public static float NozzleCharacteristicVelocity(float t0, float k, float r)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_characteristic_velocity_f32(t0, k, r, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_specific_impulse</c>; throws <see cref="FluidCompressibleException"/> on an error. The specific impulse (s).</summary>
    public static double NozzleSpecificImpulse(double thrustCoefficient, double characteristicVelocity)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_specific_impulse(thrustCoefficient, characteristicVelocity, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_specific_impulse_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The specific impulse (s).</summary>
    public static float NozzleSpecificImpulse(float thrustCoefficient, float characteristicVelocity)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_specific_impulse_f32(thrustCoefficient, characteristicVelocity, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_discharge_mass_flow</c>; throws <see cref="FluidCompressibleException"/> on an error. 2 numbers in this order: mass flow (kg/s), choked flag (1.0 or 0.0).</summary>
    public static double[] NozzleDischargeMassFlow(double area, double p0, double t0, double backPressure, double k, double r, double dischargeCoefficient)
    {
        var detail = default(NativeDetail);
        var result = new double[2];
        int status = Native.rm_comp_nozzle_discharge_mass_flow(area, p0, t0, backPressure, k, r, dischargeCoefficient, ref result[0], ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_discharge_mass_flow_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. 2 numbers in this order: mass flow (kg/s), choked flag (1.0 or 0.0).</summary>
    public static float[] NozzleDischargeMassFlow(float area, float p0, float t0, float backPressure, float k, float r, float dischargeCoefficient)
    {
        var detail = default(NativeDetail);
        var result = new float[2];
        int status = Native.rm_comp_nozzle_discharge_mass_flow_f32(area, p0, t0, backPressure, k, r, dischargeCoefficient, ref result[0], ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_pressure_ratios</c>; throws <see cref="FluidCompressibleException"/> on an error. 3 numbers in this order: r1, r2, r3, the exit pressure ratios p/p0 (no unit).</summary>
    public static double[] NozzlePressureRatios(double areaRatio, double k)
    {
        var detail = default(NativeDetail);
        var result = new double[3];
        int status = Native.rm_comp_nozzle_pressure_ratios(areaRatio, k, ref result[0], ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_pressure_ratios_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. 3 numbers in this order: r1, r2, r3, the exit pressure ratios p/p0 (no unit).</summary>
    public static float[] NozzlePressureRatios(float areaRatio, float k)
    {
        var detail = default(NativeDetail);
        var result = new float[3];
        int status = Native.rm_comp_nozzle_pressure_ratios_f32(areaRatio, k, ref result[0], ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_shock_location</c>; throws <see cref="FluidCompressibleException"/> on an error. 4 numbers in this order: shock Mach number, shock area ratio, exit Mach number, total pressure ratio.</summary>
    public static double[] NozzleShockLocation(double areaRatio, double backPressureRatio, double k)
    {
        var detail = default(NativeDetail);
        var result = new double[4];
        int status = Native.rm_comp_nozzle_shock_location(areaRatio, backPressureRatio, k, ref result[0], ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_shock_location_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. 4 numbers in this order: shock Mach number, shock area ratio, exit Mach number, total pressure ratio.</summary>
    public static float[] NozzleShockLocation(float areaRatio, float backPressureRatio, float k)
    {
        var detail = default(NativeDetail);
        var result = new float[4];
        int status = Native.rm_comp_nozzle_shock_location_f32(areaRatio, backPressureRatio, k, ref result[0], ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_isothermal_work_compression</c>; throws <see cref="FluidCompressibleException"/> on an error. The isothermal work per mole (J/mol).</summary>
    public static double IsothermalWorkCompression(double p1, double p2, double t, double z)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isothermal_work_compression(p1, p2, t, z, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_isothermal_work_compression_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The isothermal work per mole (J/mol).</summary>
    public static float IsothermalWorkCompression(float p1, float p2, float t, float z)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isothermal_work_compression_f32(p1, p2, t, z, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_isentropic_work_compression</c>; throws <see cref="FluidCompressibleException"/> on an error. The isentropic work per mole (J/mol).</summary>
    public static double IsentropicWorkCompression(double t1, double k, double p1, double p2, double z, double eta)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_work_compression(t1, k, p1, p2, z, eta, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_isentropic_work_compression_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The isentropic work per mole (J/mol).</summary>
    public static float IsentropicWorkCompression(float t1, float k, float p1, float p2, float z, float eta)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_work_compression_f32(t1, k, p1, p2, z, eta, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_isentropic_t_rise_compression</c>; throws <see cref="FluidCompressibleException"/> on an error. The temperature rise (K).</summary>
    public static double IsentropicTRiseCompression(double t1, double p1, double p2, double k, double eta)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_t_rise_compression(t1, p1, p2, k, eta, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_isentropic_t_rise_compression_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The temperature rise (K).</summary>
    public static float IsentropicTRiseCompression(float t1, float p1, float p2, float k, float eta)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_t_rise_compression_f32(t1, p1, p2, k, eta, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_polytropic_exponent</c>; throws <see cref="FluidCompressibleException"/> on an error. The polytropic exponent (no unit).</summary>
    public static double PolytropicExponent(double k, double etaP)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_polytropic_exponent(k, etaP, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_polytropic_exponent_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The polytropic exponent (no unit).</summary>
    public static float PolytropicExponent(float k, float etaP)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_polytropic_exponent_f32(k, etaP, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_polytropic_efficiency_from_exponent</c>; throws <see cref="FluidCompressibleException"/> on an error. The polytropic efficiency (no unit).</summary>
    public static double PolytropicEfficiencyFromExponent(double k, double n)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_polytropic_efficiency_from_exponent(k, n, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_polytropic_efficiency_from_exponent_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The polytropic efficiency (no unit).</summary>
    public static float PolytropicEfficiencyFromExponent(float k, float n)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_polytropic_efficiency_from_exponent_f32(k, n, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_isentropic_efficiency_from_polytropic</c>; throws <see cref="FluidCompressibleException"/> on an error. The isentropic efficiency (no unit).</summary>
    public static double IsentropicEfficiencyFromPolytropic(double pressureRatio, double k, double etaP)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_efficiency_from_polytropic(pressureRatio, k, etaP, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_isentropic_efficiency_from_polytropic_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The isentropic efficiency (no unit).</summary>
    public static float IsentropicEfficiencyFromPolytropic(float pressureRatio, float k, float etaP)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_isentropic_efficiency_from_polytropic_f32(pressureRatio, k, etaP, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_polytropic_efficiency_from_isentropic</c>; throws <see cref="FluidCompressibleException"/> on an error. The polytropic efficiency (no unit).</summary>
    public static double PolytropicEfficiencyFromIsentropic(double pressureRatio, double k, double etaS)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_polytropic_efficiency_from_isentropic(pressureRatio, k, etaS, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_polytropic_efficiency_from_isentropic_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The polytropic efficiency (no unit).</summary>
    public static float PolytropicEfficiencyFromIsentropic(float pressureRatio, float k, float etaS)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_polytropic_efficiency_from_isentropic_f32(pressureRatio, k, etaS, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_compression_power</c>; throws <see cref="FluidCompressibleException"/> on an error. The power (W).</summary>
    public static double CompressionPower(double workPerMol, double molarFlow)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_compression_power(workPerMol, molarFlow, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_compression_power_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The power (W).</summary>
    public static float CompressionPower(float workPerMol, float molarFlow)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_compression_power_f32(workPerMol, molarFlow, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_compression_power_mass</c>; throws <see cref="FluidCompressibleException"/> on an error. The power (W).</summary>
    public static double CompressionPowerMass(double workPerMol, double molarMass, double massFlow)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_compression_power_mass(workPerMol, molarMass, massFlow, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_compression_power_mass_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The power (W).</summary>
    public static float CompressionPowerMass(float workPerMol, float molarMass, float massFlow)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_compression_power_mass_f32(workPerMol, molarMass, massFlow, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_regime</c>; throws <see cref="FluidCompressibleException"/> on an error. An int code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded.</summary>
    public static int NozzleRegime(double areaRatio, double backPressureRatio, double k)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_regime(areaRatio, backPressureRatio, k, out int result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_nozzle_regime_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. An int code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded.</summary>
    public static int NozzleRegime(float areaRatio, float backPressureRatio, float k)
    {
        var detail = default(NativeDetail);
        int status = Native.rm_comp_nozzle_regime_f32(areaRatio, backPressureRatio, k, out int result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_pipeline_flow</c>; throws <see cref="FluidCompressibleException"/> on an error. The volume flow at the standard state (m^3/s).</summary>
    public static double PipelineFlow(int formula, PipelineInput input)
    {
        var detail = default(NativeDetail);
        var native = new NativePipelineInput
        {
            Sg = input.Sg,
            TAvg = input.TAvg,
            Length = input.Length,
            Diameter = input.Diameter,
            P1 = input.P1,
            P2 = input.P2,
            ZAvg = input.ZAvg,
            Efficiency = input.Efficiency,
            Viscosity = input.Viscosity,
            TStd = input.TStd,
            PStd = input.PStd,
        };
        int status = Native.rm_comp_pipeline_flow(formula, in native, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_pipeline_flow_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The volume flow at the standard state (m^3/s).</summary>
    public static float PipelineFlow(int formula, PipelineInputF32 input)
    {
        var detail = default(NativeDetail);
        var native = new NativePipelineInputF32
        {
            Sg = input.Sg,
            TAvg = input.TAvg,
            Length = input.Length,
            Diameter = input.Diameter,
            P1 = input.P1,
            P2 = input.P2,
            ZAvg = input.ZAvg,
            Efficiency = input.Efficiency,
            Viscosity = input.Viscosity,
            TStd = input.TStd,
            PStd = input.PStd,
        };
        int status = Native.rm_comp_pipeline_flow_f32(formula, in native, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_pipeline_flow_all</c>; throws <see cref="FluidCompressibleException"/> on an error. 8 flows (m^3/s) in the order of the formula codes 0 to 7.</summary>
    public static double[] PipelineFlowAll(PipelineInput input)
    {
        var detail = default(NativeDetail);
        var native = new NativePipelineInput
        {
            Sg = input.Sg,
            TAvg = input.TAvg,
            Length = input.Length,
            Diameter = input.Diameter,
            P1 = input.P1,
            P2 = input.P2,
            ZAvg = input.ZAvg,
            Efficiency = input.Efficiency,
            Viscosity = input.Viscosity,
            TStd = input.TStd,
            PStd = input.PStd,
        };
        var result = new double[8];
        int status = Native.rm_comp_pipeline_flow_all(in native, ref result[0], ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_pipeline_flow_all_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. 8 flows (m^3/s) in the order of the formula codes 0 to 7.</summary>
    public static float[] PipelineFlowAll(PipelineInputF32 input)
    {
        var detail = default(NativeDetail);
        var native = new NativePipelineInputF32
        {
            Sg = input.Sg,
            TAvg = input.TAvg,
            Length = input.Length,
            Diameter = input.Diameter,
            P1 = input.P1,
            P2 = input.P2,
            ZAvg = input.ZAvg,
            Efficiency = input.Efficiency,
            Viscosity = input.Viscosity,
            TStd = input.TStd,
            PStd = input.PStd,
        };
        var result = new float[8];
        int status = Native.rm_comp_pipeline_flow_all_f32(in native, ref result[0], ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_pipeline_inlet_pressure</c>; throws <see cref="FluidCompressibleException"/> on an error. The inlet pressure (Pa).</summary>
    public static double PipelineInletPressure(int formula, PipelineInput input, double q)
    {
        var detail = default(NativeDetail);
        var native = new NativePipelineInput
        {
            Sg = input.Sg,
            TAvg = input.TAvg,
            Length = input.Length,
            Diameter = input.Diameter,
            P1 = input.P1,
            P2 = input.P2,
            ZAvg = input.ZAvg,
            Efficiency = input.Efficiency,
            Viscosity = input.Viscosity,
            TStd = input.TStd,
            PStd = input.PStd,
        };
        int status = Native.rm_comp_pipeline_inlet_pressure(formula, in native, q, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_pipeline_inlet_pressure_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The inlet pressure (Pa).</summary>
    public static float PipelineInletPressure(int formula, PipelineInputF32 input, float q)
    {
        var detail = default(NativeDetail);
        var native = new NativePipelineInputF32
        {
            Sg = input.Sg,
            TAvg = input.TAvg,
            Length = input.Length,
            Diameter = input.Diameter,
            P1 = input.P1,
            P2 = input.P2,
            ZAvg = input.ZAvg,
            Efficiency = input.Efficiency,
            Viscosity = input.Viscosity,
            TStd = input.TStd,
            PStd = input.PStd,
        };
        int status = Native.rm_comp_pipeline_inlet_pressure_f32(formula, in native, q, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_pipeline_outlet_pressure</c>; throws <see cref="FluidCompressibleException"/> on an error. The outlet pressure (Pa).</summary>
    public static double PipelineOutletPressure(int formula, PipelineInput input, double q)
    {
        var detail = default(NativeDetail);
        var native = new NativePipelineInput
        {
            Sg = input.Sg,
            TAvg = input.TAvg,
            Length = input.Length,
            Diameter = input.Diameter,
            P1 = input.P1,
            P2 = input.P2,
            ZAvg = input.ZAvg,
            Efficiency = input.Efficiency,
            Viscosity = input.Viscosity,
            TStd = input.TStd,
            PStd = input.PStd,
        };
        int status = Native.rm_comp_pipeline_outlet_pressure(formula, in native, q, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_pipeline_outlet_pressure_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The outlet pressure (Pa).</summary>
    public static float PipelineOutletPressure(int formula, PipelineInputF32 input, float q)
    {
        var detail = default(NativeDetail);
        var native = new NativePipelineInputF32
        {
            Sg = input.Sg,
            TAvg = input.TAvg,
            Length = input.Length,
            Diameter = input.Diameter,
            P1 = input.P1,
            P2 = input.P2,
            ZAvg = input.ZAvg,
            Efficiency = input.Efficiency,
            Viscosity = input.Viscosity,
            TStd = input.TStd,
            PStd = input.PStd,
        };
        int status = Native.rm_comp_pipeline_outlet_pressure_f32(formula, in native, q, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_pipeline_length</c>; throws <see cref="FluidCompressibleException"/> on an error. The pipe length (m).</summary>
    public static double PipelineLength(int formula, PipelineInput input, double q)
    {
        var detail = default(NativeDetail);
        var native = new NativePipelineInput
        {
            Sg = input.Sg,
            TAvg = input.TAvg,
            Length = input.Length,
            Diameter = input.Diameter,
            P1 = input.P1,
            P2 = input.P2,
            ZAvg = input.ZAvg,
            Efficiency = input.Efficiency,
            Viscosity = input.Viscosity,
            TStd = input.TStd,
            PStd = input.PStd,
        };
        int status = Native.rm_comp_pipeline_length(formula, in native, q, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_pipeline_length_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The pipe length (m).</summary>
    public static float PipelineLength(int formula, PipelineInputF32 input, float q)
    {
        var detail = default(NativeDetail);
        var native = new NativePipelineInputF32
        {
            Sg = input.Sg,
            TAvg = input.TAvg,
            Length = input.Length,
            Diameter = input.Diameter,
            P1 = input.P1,
            P2 = input.P2,
            ZAvg = input.ZAvg,
            Efficiency = input.Efficiency,
            Viscosity = input.Viscosity,
            TStd = input.TStd,
            PStd = input.PStd,
        };
        int status = Native.rm_comp_pipeline_length_f32(formula, in native, q, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_pipeline_diameter</c>; throws <see cref="FluidCompressibleException"/> on an error. The pipe inner diameter (m).</summary>
    public static double PipelineDiameter(int formula, PipelineInput input, double q)
    {
        var detail = default(NativeDetail);
        var native = new NativePipelineInput
        {
            Sg = input.Sg,
            TAvg = input.TAvg,
            Length = input.Length,
            Diameter = input.Diameter,
            P1 = input.P1,
            P2 = input.P2,
            ZAvg = input.ZAvg,
            Efficiency = input.Efficiency,
            Viscosity = input.Viscosity,
            TStd = input.TStd,
            PStd = input.PStd,
        };
        int status = Native.rm_comp_pipeline_diameter(formula, in native, q, out double result, ref detail);
        Check(status, in detail);
        return result;
    }
    /// <summary>Calls <c>rm_comp_pipeline_diameter_f32</c>; throws <see cref="FluidCompressibleException"/> on an error. The pipe inner diameter (m).</summary>
    public static float PipelineDiameter(int formula, PipelineInputF32 input, float q)
    {
        var detail = default(NativeDetail);
        var native = new NativePipelineInputF32
        {
            Sg = input.Sg,
            TAvg = input.TAvg,
            Length = input.Length,
            Diameter = input.Diameter,
            P1 = input.P1,
            P2 = input.P2,
            ZAvg = input.ZAvg,
            Efficiency = input.Efficiency,
            Viscosity = input.Viscosity,
            TStd = input.TStd,
            PStd = input.PStd,
        };
        int status = Native.rm_comp_pipeline_diameter_f32(formula, in native, q, out float result, ref detail);
        Check(status, in detail);
        return result;
    }
}

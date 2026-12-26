namespace RiceMath.FluidCompressible;

public static partial class Compressible
{
    private static readonly string[] ConicalShockFlowTaylorMaccollInputs = ["gamma", "mach", "beta"];
    private static readonly string[] ConicalShockFlowTaylorMaccollOutputs = ["cone_angle", "surface_mach", "surface_pressure_ratio"];

    /// <summary>Calls <c>rm_comp_conical_shock_flow_taylor_maccoll_propagate</c> with independent measured inputs. The results are in the order of the plain result array; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain[] ConicalShockFlowTaylorMaccoll(Measured gamma, Measured mach, Measured beta)
    {
        return ConicalShockFlowTaylorMaccollPropagate([gamma.Value, mach.Value, beta.Value], [gamma.StdDev, mach.StdDev, beta.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_conical_shock_flow_taylor_maccoll_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain[] ConicalShockFlowTaylorMaccollPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 3;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[3];
        var gradient = new double[3 * n];
        var cov = new double[9];
        int status = Native.rm_comp_conical_shock_flow_taylor_maccoll_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref cov[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ConicalShockFlowTaylorMaccollInputs, ConicalShockFlowTaylorMaccollOutputs);
    }

    private static readonly string[] ConicalShockMaxConeAngleTaylorMaccollInputs = ["gamma", "mach"];
    private static readonly string[] ConicalShockMaxConeAngleTaylorMaccollOutputs = ["conicalShockMaxConeAngleTaylorMaccoll"];

    /// <summary>Calls <c>rm_comp_conical_shock_max_cone_angle_taylor_maccoll_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain ConicalShockMaxConeAngleTaylorMaccoll(Measured gamma, Measured mach)
    {
        return ConicalShockMaxConeAngleTaylorMaccollPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_conical_shock_max_cone_angle_taylor_maccoll_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain ConicalShockMaxConeAngleTaylorMaccollPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_conical_shock_max_cone_angle_taylor_maccoll_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ConicalShockMaxConeAngleTaylorMaccollInputs, ConicalShockMaxConeAngleTaylorMaccollOutputs)[0];
    }

    private static readonly string[] ConicalShockWaveAngleTaylorMaccollInputs = ["gamma", "mach", "theta"];
    private static readonly string[] ConicalShockWaveAngleTaylorMaccollOutputs = ["conicalShockWaveAngleTaylorMaccoll"];

    /// <summary>Calls <c>rm_comp_conical_shock_wave_angle_taylor_maccoll_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain ConicalShockWaveAngleTaylorMaccoll(Measured gamma, Measured mach, Measured theta, int branch)
    {
        return ConicalShockWaveAngleTaylorMaccollPropagate([gamma.Value, mach.Value, theta.Value], [gamma.StdDev, mach.StdDev, theta.StdDev], null, branch);
    }

    /// <summary>Calls <c>rm_comp_conical_shock_wave_angle_taylor_maccoll_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain ConicalShockWaveAngleTaylorMaccollPropagate(double[] values, double[] stdDevs, double[,]? correlation, int branch)
    {
        int n = 3;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_conical_shock_wave_angle_taylor_maccoll_propagate(ref values[0], ref stdDevs[0], ref matrix[0], branch, ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ConicalShockWaveAngleTaylorMaccollInputs, ConicalShockWaveAngleTaylorMaccollOutputs)[0];
    }

    private static readonly string[] ShockPolarVelocityInputs = ["gamma", "mach", "beta"];
    private static readonly string[] ShockPolarVelocityOutputs = ["u", "v"];

    /// <summary>Calls <c>rm_comp_shock_polar_velocity_propagate</c> with independent measured inputs. The results are in the order of the plain result array; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain[] ShockPolarVelocity(Measured gamma, Measured mach, Measured beta)
    {
        return ShockPolarVelocityPropagate([gamma.Value, mach.Value, beta.Value], [gamma.StdDev, mach.StdDev, beta.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_shock_polar_velocity_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain[] ShockPolarVelocityPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 3;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[2];
        var gradient = new double[2 * n];
        var cov = new double[4];
        int status = Native.rm_comp_shock_polar_velocity_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref cov[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ShockPolarVelocityInputs, ShockPolarVelocityOutputs);
    }

    private static readonly string[] ShockPolarPressureInputs = ["gamma", "mach", "beta"];
    private static readonly string[] ShockPolarPressureOutputs = ["deflection", "pressure_ratio"];

    /// <summary>Calls <c>rm_comp_shock_polar_pressure_propagate</c> with independent measured inputs. The results are in the order of the plain result array; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain[] ShockPolarPressure(Measured gamma, Measured mach, Measured beta)
    {
        return ShockPolarPressurePropagate([gamma.Value, mach.Value, beta.Value], [gamma.StdDev, mach.StdDev, beta.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_shock_polar_pressure_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain[] ShockPolarPressurePropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 3;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[2];
        var gradient = new double[2 * n];
        var cov = new double[4];
        int status = Native.rm_comp_shock_polar_pressure_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref cov[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ShockPolarPressureInputs, ShockPolarPressureOutputs);
    }

    private static readonly string[] ObliqueShockRegularReflectionInputs = ["gamma", "mach", "beta"];
    private static readonly string[] ObliqueShockRegularReflectionOutputs = ["deflection", "intermediate_mach", "reflected_wave_angle", "wall_angle", "downstream_mach", "pressure_ratio"];

    /// <summary>Calls <c>rm_comp_oblique_shock_regular_reflection_propagate</c> with independent measured inputs. The results are in the order of the plain result array; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain[] ObliqueShockRegularReflection(Measured gamma, Measured mach, Measured beta, int branch)
    {
        return ObliqueShockRegularReflectionPropagate([gamma.Value, mach.Value, beta.Value], [gamma.StdDev, mach.StdDev, beta.StdDev], null, branch);
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_regular_reflection_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain[] ObliqueShockRegularReflectionPropagate(double[] values, double[] stdDevs, double[,]? correlation, int branch)
    {
        int n = 3;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[6];
        var gradient = new double[6 * n];
        var cov = new double[36];
        int status = Native.rm_comp_oblique_shock_regular_reflection_propagate(ref values[0], ref stdDevs[0], ref matrix[0], branch, ref raw[0], ref gradient[0], ref cov[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ObliqueShockRegularReflectionInputs, ObliqueShockRegularReflectionOutputs);
    }

    private static readonly string[] EndWallReflectedShockPressureRatioInputs = ["gamma", "mach"];
    private static readonly string[] EndWallReflectedShockPressureRatioOutputs = ["endWallReflectedShockPressureRatio"];

    /// <summary>Calls <c>rm_comp_end_wall_reflected_shock_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain EndWallReflectedShockPressureRatio(Measured gamma, Measured mach)
    {
        return EndWallReflectedShockPressureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_end_wall_reflected_shock_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain EndWallReflectedShockPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_end_wall_reflected_shock_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, EndWallReflectedShockPressureRatioInputs, EndWallReflectedShockPressureRatioOutputs)[0];
    }

    private static readonly string[] VibrationalGammaInputs = ["gamma", "theta_v", "temperature"];
    private static readonly string[] VibrationalGammaOutputs = ["vibrationalGamma"];

    /// <summary>Calls <c>rm_comp_vibrational_gamma_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain VibrationalGamma(Measured gamma, Measured thetaV, Measured temperature)
    {
        return VibrationalGammaPropagate([gamma.Value, thetaV.Value, temperature.Value], [gamma.StdDev, thetaV.StdDev, temperature.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_vibrational_gamma_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain VibrationalGammaPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 3;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_vibrational_gamma_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, VibrationalGammaInputs, VibrationalGammaOutputs)[0];
    }

    private static readonly string[] VibrationalIsentropicMachInputs = ["gamma", "theta_v", "total_temperature", "temperature"];
    private static readonly string[] VibrationalIsentropicMachOutputs = ["vibrationalIsentropicMach"];

    /// <summary>Calls <c>rm_comp_vibrational_isentropic_mach_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain VibrationalIsentropicMach(Measured gamma, Measured thetaV, Measured totalTemperature, Measured temperature)
    {
        return VibrationalIsentropicMachPropagate([gamma.Value, thetaV.Value, totalTemperature.Value, temperature.Value], [gamma.StdDev, thetaV.StdDev, totalTemperature.StdDev, temperature.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_vibrational_isentropic_mach_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain VibrationalIsentropicMachPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 4;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_vibrational_isentropic_mach_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, VibrationalIsentropicMachInputs, VibrationalIsentropicMachOutputs)[0];
    }

    private static readonly string[] VibrationalIsentropicPressureRatioInputs = ["gamma", "theta_v", "total_temperature", "temperature"];
    private static readonly string[] VibrationalIsentropicPressureRatioOutputs = ["vibrationalIsentropicPressureRatio"];

    /// <summary>Calls <c>rm_comp_vibrational_isentropic_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain VibrationalIsentropicPressureRatio(Measured gamma, Measured thetaV, Measured totalTemperature, Measured temperature)
    {
        return VibrationalIsentropicPressureRatioPropagate([gamma.Value, thetaV.Value, totalTemperature.Value, temperature.Value], [gamma.StdDev, thetaV.StdDev, totalTemperature.StdDev, temperature.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_vibrational_isentropic_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain VibrationalIsentropicPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 4;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_vibrational_isentropic_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, VibrationalIsentropicPressureRatioInputs, VibrationalIsentropicPressureRatioOutputs)[0];
    }

    private static readonly string[] VibrationalNormalShockInputs = ["gamma", "theta_v", "mach", "temperature"];
    private static readonly string[] VibrationalNormalShockOutputs = ["pressure_ratio", "density_ratio", "temperature_ratio"];

    /// <summary>Calls <c>rm_comp_vibrational_normal_shock_propagate</c> with independent measured inputs. The results are in the order of the plain result array; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain[] VibrationalNormalShock(Measured gamma, Measured thetaV, Measured mach, Measured temperature)
    {
        return VibrationalNormalShockPropagate([gamma.Value, thetaV.Value, mach.Value, temperature.Value], [gamma.StdDev, thetaV.StdDev, mach.StdDev, temperature.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_vibrational_normal_shock_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain[] VibrationalNormalShockPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 4;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[3];
        var gradient = new double[3 * n];
        var cov = new double[9];
        int status = Native.rm_comp_vibrational_normal_shock_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref cov[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, VibrationalNormalShockInputs, VibrationalNormalShockOutputs);
    }

}

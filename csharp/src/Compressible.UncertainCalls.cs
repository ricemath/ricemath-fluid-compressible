namespace RiceMath.FluidCompressible;

public static partial class Compressible
{
    private static readonly string[] IsentropicTemperatureRatioInputs = ["gamma", "mach"];
    private static readonly string[] IsentropicTemperatureRatioOutputs = ["isentropicTemperatureRatio"];

    /// <summary>Calls <c>rm_comp_isentropic_temperature_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain IsentropicTemperatureRatio(Measured gamma, Measured mach)
    {
        return IsentropicTemperatureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_isentropic_temperature_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain IsentropicTemperatureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_isentropic_temperature_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, IsentropicTemperatureRatioInputs, IsentropicTemperatureRatioOutputs)[0];
    }

    private static readonly string[] IsentropicPressureRatioInputs = ["gamma", "mach"];
    private static readonly string[] IsentropicPressureRatioOutputs = ["isentropicPressureRatio"];

    /// <summary>Calls <c>rm_comp_isentropic_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain IsentropicPressureRatio(Measured gamma, Measured mach)
    {
        return IsentropicPressureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_isentropic_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain IsentropicPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_isentropic_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, IsentropicPressureRatioInputs, IsentropicPressureRatioOutputs)[0];
    }

    private static readonly string[] IsentropicDensityRatioInputs = ["gamma", "mach"];
    private static readonly string[] IsentropicDensityRatioOutputs = ["isentropicDensityRatio"];

    /// <summary>Calls <c>rm_comp_isentropic_density_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain IsentropicDensityRatio(Measured gamma, Measured mach)
    {
        return IsentropicDensityRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_isentropic_density_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain IsentropicDensityRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_isentropic_density_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, IsentropicDensityRatioInputs, IsentropicDensityRatioOutputs)[0];
    }

    private static readonly string[] IsentropicAreaRatioInputs = ["gamma", "mach"];
    private static readonly string[] IsentropicAreaRatioOutputs = ["isentropicAreaRatio"];

    /// <summary>Calls <c>rm_comp_isentropic_area_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain IsentropicAreaRatio(Measured gamma, Measured mach)
    {
        return IsentropicAreaRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_isentropic_area_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain IsentropicAreaRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_isentropic_area_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, IsentropicAreaRatioInputs, IsentropicAreaRatioOutputs)[0];
    }

    private static readonly string[] IsentropicMachFromTemperatureRatioInputs = ["gamma", "ratio"];
    private static readonly string[] IsentropicMachFromTemperatureRatioOutputs = ["isentropicMachFromTemperatureRatio"];

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_temperature_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain IsentropicMachFromTemperatureRatio(Measured gamma, Measured ratio)
    {
        return IsentropicMachFromTemperatureRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_temperature_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain IsentropicMachFromTemperatureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_isentropic_mach_from_temperature_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, IsentropicMachFromTemperatureRatioInputs, IsentropicMachFromTemperatureRatioOutputs)[0];
    }

    private static readonly string[] IsentropicMachFromPressureRatioInputs = ["gamma", "ratio"];
    private static readonly string[] IsentropicMachFromPressureRatioOutputs = ["isentropicMachFromPressureRatio"];

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain IsentropicMachFromPressureRatio(Measured gamma, Measured ratio)
    {
        return IsentropicMachFromPressureRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain IsentropicMachFromPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_isentropic_mach_from_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, IsentropicMachFromPressureRatioInputs, IsentropicMachFromPressureRatioOutputs)[0];
    }

    private static readonly string[] IsentropicMachFromDensityRatioInputs = ["gamma", "ratio"];
    private static readonly string[] IsentropicMachFromDensityRatioOutputs = ["isentropicMachFromDensityRatio"];

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_density_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain IsentropicMachFromDensityRatio(Measured gamma, Measured ratio)
    {
        return IsentropicMachFromDensityRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_density_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain IsentropicMachFromDensityRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_isentropic_mach_from_density_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, IsentropicMachFromDensityRatioInputs, IsentropicMachFromDensityRatioOutputs)[0];
    }

    private static readonly string[] IsentropicMachFromAreaRatioInputs = ["gamma", "ratio"];
    private static readonly string[] IsentropicMachFromAreaRatioOutputs = ["isentropicMachFromAreaRatio"];

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_area_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain IsentropicMachFromAreaRatio(Measured gamma, Measured ratio, int regime)
    {
        return IsentropicMachFromAreaRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null, regime);
    }

    /// <summary>Calls <c>rm_comp_isentropic_mach_from_area_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain IsentropicMachFromAreaRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation, int regime)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_isentropic_mach_from_area_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], regime, ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, IsentropicMachFromAreaRatioInputs, IsentropicMachFromAreaRatioOutputs)[0];
    }

    private static readonly string[] NormalShockMachInputs = ["gamma", "mach"];
    private static readonly string[] NormalShockMachOutputs = ["normalShockMach"];

    /// <summary>Calls <c>rm_comp_normal_shock_mach_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain NormalShockMach(Measured gamma, Measured mach)
    {
        return NormalShockMachPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain NormalShockMachPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_normal_shock_mach_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, NormalShockMachInputs, NormalShockMachOutputs)[0];
    }

    private static readonly string[] NormalShockPressureRatioInputs = ["gamma", "mach"];
    private static readonly string[] NormalShockPressureRatioOutputs = ["normalShockPressureRatio"];

    /// <summary>Calls <c>rm_comp_normal_shock_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain NormalShockPressureRatio(Measured gamma, Measured mach)
    {
        return NormalShockPressureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_normal_shock_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain NormalShockPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_normal_shock_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, NormalShockPressureRatioInputs, NormalShockPressureRatioOutputs)[0];
    }

    private static readonly string[] NormalShockDensityRatioInputs = ["gamma", "mach"];
    private static readonly string[] NormalShockDensityRatioOutputs = ["normalShockDensityRatio"];

    /// <summary>Calls <c>rm_comp_normal_shock_density_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain NormalShockDensityRatio(Measured gamma, Measured mach)
    {
        return NormalShockDensityRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_normal_shock_density_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain NormalShockDensityRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_normal_shock_density_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, NormalShockDensityRatioInputs, NormalShockDensityRatioOutputs)[0];
    }

    private static readonly string[] NormalShockTemperatureRatioInputs = ["gamma", "mach"];
    private static readonly string[] NormalShockTemperatureRatioOutputs = ["normalShockTemperatureRatio"];

    /// <summary>Calls <c>rm_comp_normal_shock_temperature_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain NormalShockTemperatureRatio(Measured gamma, Measured mach)
    {
        return NormalShockTemperatureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_normal_shock_temperature_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain NormalShockTemperatureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_normal_shock_temperature_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, NormalShockTemperatureRatioInputs, NormalShockTemperatureRatioOutputs)[0];
    }

    private static readonly string[] NormalShockTotalPressureRatioInputs = ["gamma", "mach"];
    private static readonly string[] NormalShockTotalPressureRatioOutputs = ["normalShockTotalPressureRatio"];

    /// <summary>Calls <c>rm_comp_normal_shock_total_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain NormalShockTotalPressureRatio(Measured gamma, Measured mach)
    {
        return NormalShockTotalPressureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_normal_shock_total_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain NormalShockTotalPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_normal_shock_total_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, NormalShockTotalPressureRatioInputs, NormalShockTotalPressureRatioOutputs)[0];
    }

    private static readonly string[] NormalShockPitotRatioInputs = ["gamma", "mach"];
    private static readonly string[] NormalShockPitotRatioOutputs = ["normalShockPitotRatio"];

    /// <summary>Calls <c>rm_comp_normal_shock_pitot_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain NormalShockPitotRatio(Measured gamma, Measured mach)
    {
        return NormalShockPitotRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_normal_shock_pitot_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain NormalShockPitotRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_normal_shock_pitot_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, NormalShockPitotRatioInputs, NormalShockPitotRatioOutputs)[0];
    }

    private static readonly string[] ObliqueShockDeflectionInputs = ["gamma", "mach", "beta"];
    private static readonly string[] ObliqueShockDeflectionOutputs = ["obliqueShockDeflection"];

    /// <summary>Calls <c>rm_comp_oblique_shock_deflection_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain ObliqueShockDeflection(Measured gamma, Measured mach, Measured beta)
    {
        return ObliqueShockDeflectionPropagate([gamma.Value, mach.Value, beta.Value], [gamma.StdDev, mach.StdDev, beta.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_deflection_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain ObliqueShockDeflectionPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 3;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_oblique_shock_deflection_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ObliqueShockDeflectionInputs, ObliqueShockDeflectionOutputs)[0];
    }

    private static readonly string[] ObliqueShockDownstreamMachInputs = ["gamma", "mach", "beta"];
    private static readonly string[] ObliqueShockDownstreamMachOutputs = ["obliqueShockDownstreamMach"];

    /// <summary>Calls <c>rm_comp_oblique_shock_downstream_mach_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain ObliqueShockDownstreamMach(Measured gamma, Measured mach, Measured beta)
    {
        return ObliqueShockDownstreamMachPropagate([gamma.Value, mach.Value, beta.Value], [gamma.StdDev, mach.StdDev, beta.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_downstream_mach_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain ObliqueShockDownstreamMachPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 3;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_oblique_shock_downstream_mach_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ObliqueShockDownstreamMachInputs, ObliqueShockDownstreamMachOutputs)[0];
    }

    private static readonly string[] ObliqueShockMaxDeflectionInputs = ["gamma", "mach"];
    private static readonly string[] ObliqueShockMaxDeflectionOutputs = ["obliqueShockMaxDeflection"];

    /// <summary>Calls <c>rm_comp_oblique_shock_max_deflection_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain ObliqueShockMaxDeflection(Measured gamma, Measured mach)
    {
        return ObliqueShockMaxDeflectionPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_max_deflection_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain ObliqueShockMaxDeflectionPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_oblique_shock_max_deflection_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ObliqueShockMaxDeflectionInputs, ObliqueShockMaxDeflectionOutputs)[0];
    }

    private static readonly string[] ObliqueShockMaxDeflectionWaveAngleInputs = ["gamma", "mach"];
    private static readonly string[] ObliqueShockMaxDeflectionWaveAngleOutputs = ["obliqueShockMaxDeflectionWaveAngle"];

    /// <summary>Calls <c>rm_comp_oblique_shock_max_deflection_wave_angle_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain ObliqueShockMaxDeflectionWaveAngle(Measured gamma, Measured mach)
    {
        return ObliqueShockMaxDeflectionWaveAnglePropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_max_deflection_wave_angle_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain ObliqueShockMaxDeflectionWaveAnglePropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_oblique_shock_max_deflection_wave_angle_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ObliqueShockMaxDeflectionWaveAngleInputs, ObliqueShockMaxDeflectionWaveAngleOutputs)[0];
    }

    private static readonly string[] ObliqueShockSonicWaveAngleInputs = ["gamma", "mach"];
    private static readonly string[] ObliqueShockSonicWaveAngleOutputs = ["obliqueShockSonicWaveAngle"];

    /// <summary>Calls <c>rm_comp_oblique_shock_sonic_wave_angle_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain ObliqueShockSonicWaveAngle(Measured gamma, Measured mach)
    {
        return ObliqueShockSonicWaveAnglePropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_sonic_wave_angle_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain ObliqueShockSonicWaveAnglePropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_oblique_shock_sonic_wave_angle_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ObliqueShockSonicWaveAngleInputs, ObliqueShockSonicWaveAngleOutputs)[0];
    }

    private static readonly string[] ObliqueShockSonicDeflectionInputs = ["gamma", "mach"];
    private static readonly string[] ObliqueShockSonicDeflectionOutputs = ["obliqueShockSonicDeflection"];

    /// <summary>Calls <c>rm_comp_oblique_shock_sonic_deflection_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain ObliqueShockSonicDeflection(Measured gamma, Measured mach)
    {
        return ObliqueShockSonicDeflectionPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_sonic_deflection_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain ObliqueShockSonicDeflectionPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_oblique_shock_sonic_deflection_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ObliqueShockSonicDeflectionInputs, ObliqueShockSonicDeflectionOutputs)[0];
    }

    private static readonly string[] PrandtlMeyerAngleInputs = ["gamma", "mach"];
    private static readonly string[] PrandtlMeyerAngleOutputs = ["prandtlMeyerAngle"];

    /// <summary>Calls <c>rm_comp_prandtl_meyer_angle_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain PrandtlMeyerAngle(Measured gamma, Measured mach)
    {
        return PrandtlMeyerAnglePropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_prandtl_meyer_angle_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain PrandtlMeyerAnglePropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_prandtl_meyer_angle_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, PrandtlMeyerAngleInputs, PrandtlMeyerAngleOutputs)[0];
    }

    private static readonly string[] PrandtlMeyerMaxAngleInputs = ["gamma"];
    private static readonly string[] PrandtlMeyerMaxAngleOutputs = ["prandtlMeyerMaxAngle"];

    /// <summary>Calls <c>rm_comp_prandtl_meyer_max_angle_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain PrandtlMeyerMaxAngle(Measured gamma)
    {
        return PrandtlMeyerMaxAnglePropagate([gamma.Value], [gamma.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_prandtl_meyer_max_angle_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain PrandtlMeyerMaxAnglePropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 1;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_prandtl_meyer_max_angle_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, PrandtlMeyerMaxAngleInputs, PrandtlMeyerMaxAngleOutputs)[0];
    }

    private static readonly string[] PrandtlMeyerMachInputs = ["gamma", "nu"];
    private static readonly string[] PrandtlMeyerMachOutputs = ["prandtlMeyerMach"];

    /// <summary>Calls <c>rm_comp_prandtl_meyer_mach_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain PrandtlMeyerMach(Measured gamma, Measured nu)
    {
        return PrandtlMeyerMachPropagate([gamma.Value, nu.Value], [gamma.StdDev, nu.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_prandtl_meyer_mach_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain PrandtlMeyerMachPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_prandtl_meyer_mach_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, PrandtlMeyerMachInputs, PrandtlMeyerMachOutputs)[0];
    }

    private static readonly string[] ExpansionFanMachInputs = ["gamma", "mach", "turn"];
    private static readonly string[] ExpansionFanMachOutputs = ["expansionFanMach"];

    /// <summary>Calls <c>rm_comp_expansion_fan_mach_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain ExpansionFanMach(Measured gamma, Measured mach, Measured turn)
    {
        return ExpansionFanMachPropagate([gamma.Value, mach.Value, turn.Value], [gamma.StdDev, mach.StdDev, turn.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_expansion_fan_mach_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain ExpansionFanMachPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 3;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_expansion_fan_mach_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ExpansionFanMachInputs, ExpansionFanMachOutputs)[0];
    }

    private static readonly string[] MachAngleInputs = ["mach"];
    private static readonly string[] MachAngleOutputs = ["machAngle"];

    /// <summary>Calls <c>rm_comp_mach_angle_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain MachAngle(Measured mach)
    {
        return MachAnglePropagate([mach.Value], [mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_mach_angle_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain MachAnglePropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 1;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_mach_angle_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, MachAngleInputs, MachAngleOutputs)[0];
    }

    private static readonly string[] FannoTemperatureRatioInputs = ["gamma", "mach"];
    private static readonly string[] FannoTemperatureRatioOutputs = ["fannoTemperatureRatio"];

    /// <summary>Calls <c>rm_comp_fanno_temperature_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain FannoTemperatureRatio(Measured gamma, Measured mach)
    {
        return FannoTemperatureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_fanno_temperature_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain FannoTemperatureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_fanno_temperature_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, FannoTemperatureRatioInputs, FannoTemperatureRatioOutputs)[0];
    }

    private static readonly string[] FannoPressureRatioInputs = ["gamma", "mach"];
    private static readonly string[] FannoPressureRatioOutputs = ["fannoPressureRatio"];

    /// <summary>Calls <c>rm_comp_fanno_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain FannoPressureRatio(Measured gamma, Measured mach)
    {
        return FannoPressureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_fanno_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain FannoPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_fanno_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, FannoPressureRatioInputs, FannoPressureRatioOutputs)[0];
    }

    private static readonly string[] FannoDensityRatioInputs = ["gamma", "mach"];
    private static readonly string[] FannoDensityRatioOutputs = ["fannoDensityRatio"];

    /// <summary>Calls <c>rm_comp_fanno_density_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain FannoDensityRatio(Measured gamma, Measured mach)
    {
        return FannoDensityRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_fanno_density_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain FannoDensityRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_fanno_density_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, FannoDensityRatioInputs, FannoDensityRatioOutputs)[0];
    }

    private static readonly string[] FannoVelocityRatioInputs = ["gamma", "mach"];
    private static readonly string[] FannoVelocityRatioOutputs = ["fannoVelocityRatio"];

    /// <summary>Calls <c>rm_comp_fanno_velocity_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain FannoVelocityRatio(Measured gamma, Measured mach)
    {
        return FannoVelocityRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_fanno_velocity_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain FannoVelocityRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_fanno_velocity_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, FannoVelocityRatioInputs, FannoVelocityRatioOutputs)[0];
    }

    private static readonly string[] FannoTotalPressureRatioInputs = ["gamma", "mach"];
    private static readonly string[] FannoTotalPressureRatioOutputs = ["fannoTotalPressureRatio"];

    /// <summary>Calls <c>rm_comp_fanno_total_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain FannoTotalPressureRatio(Measured gamma, Measured mach)
    {
        return FannoTotalPressureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_fanno_total_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain FannoTotalPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_fanno_total_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, FannoTotalPressureRatioInputs, FannoTotalPressureRatioOutputs)[0];
    }

    private static readonly string[] FannoFrictionParameterInputs = ["gamma", "mach"];
    private static readonly string[] FannoFrictionParameterOutputs = ["fannoFrictionParameter"];

    /// <summary>Calls <c>rm_comp_fanno_friction_parameter_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain FannoFrictionParameter(Measured gamma, Measured mach)
    {
        return FannoFrictionParameterPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_fanno_friction_parameter_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain FannoFrictionParameterPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_fanno_friction_parameter_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, FannoFrictionParameterInputs, FannoFrictionParameterOutputs)[0];
    }

    private static readonly string[] RayleighPressureRatioInputs = ["gamma", "mach"];
    private static readonly string[] RayleighPressureRatioOutputs = ["rayleighPressureRatio"];

    /// <summary>Calls <c>rm_comp_rayleigh_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain RayleighPressureRatio(Measured gamma, Measured mach)
    {
        return RayleighPressureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_rayleigh_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain RayleighPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_rayleigh_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, RayleighPressureRatioInputs, RayleighPressureRatioOutputs)[0];
    }

    private static readonly string[] RayleighTemperatureRatioInputs = ["gamma", "mach"];
    private static readonly string[] RayleighTemperatureRatioOutputs = ["rayleighTemperatureRatio"];

    /// <summary>Calls <c>rm_comp_rayleigh_temperature_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain RayleighTemperatureRatio(Measured gamma, Measured mach)
    {
        return RayleighTemperatureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_rayleigh_temperature_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain RayleighTemperatureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_rayleigh_temperature_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, RayleighTemperatureRatioInputs, RayleighTemperatureRatioOutputs)[0];
    }

    private static readonly string[] RayleighDensityRatioInputs = ["gamma", "mach"];
    private static readonly string[] RayleighDensityRatioOutputs = ["rayleighDensityRatio"];

    /// <summary>Calls <c>rm_comp_rayleigh_density_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain RayleighDensityRatio(Measured gamma, Measured mach)
    {
        return RayleighDensityRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_rayleigh_density_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain RayleighDensityRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_rayleigh_density_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, RayleighDensityRatioInputs, RayleighDensityRatioOutputs)[0];
    }

    private static readonly string[] RayleighVelocityRatioInputs = ["gamma", "mach"];
    private static readonly string[] RayleighVelocityRatioOutputs = ["rayleighVelocityRatio"];

    /// <summary>Calls <c>rm_comp_rayleigh_velocity_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain RayleighVelocityRatio(Measured gamma, Measured mach)
    {
        return RayleighVelocityRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_rayleigh_velocity_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain RayleighVelocityRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_rayleigh_velocity_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, RayleighVelocityRatioInputs, RayleighVelocityRatioOutputs)[0];
    }

    private static readonly string[] RayleighTotalTemperatureRatioInputs = ["gamma", "mach"];
    private static readonly string[] RayleighTotalTemperatureRatioOutputs = ["rayleighTotalTemperatureRatio"];

    /// <summary>Calls <c>rm_comp_rayleigh_total_temperature_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain RayleighTotalTemperatureRatio(Measured gamma, Measured mach)
    {
        return RayleighTotalTemperatureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_rayleigh_total_temperature_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain RayleighTotalTemperatureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_rayleigh_total_temperature_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, RayleighTotalTemperatureRatioInputs, RayleighTotalTemperatureRatioOutputs)[0];
    }

    private static readonly string[] RayleighTotalPressureRatioInputs = ["gamma", "mach"];
    private static readonly string[] RayleighTotalPressureRatioOutputs = ["rayleighTotalPressureRatio"];

    /// <summary>Calls <c>rm_comp_rayleigh_total_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain RayleighTotalPressureRatio(Measured gamma, Measured mach)
    {
        return RayleighTotalPressureRatioPropagate([gamma.Value, mach.Value], [gamma.StdDev, mach.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_rayleigh_total_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain RayleighTotalPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_rayleigh_total_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, RayleighTotalPressureRatioInputs, RayleighTotalPressureRatioOutputs)[0];
    }

    private static readonly string[] NormalShockMachFromPressureRatioInputs = ["gamma", "ratio"];
    private static readonly string[] NormalShockMachFromPressureRatioOutputs = ["normalShockMachFromPressureRatio"];

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain NormalShockMachFromPressureRatio(Measured gamma, Measured ratio)
    {
        return NormalShockMachFromPressureRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain NormalShockMachFromPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_normal_shock_mach_from_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, NormalShockMachFromPressureRatioInputs, NormalShockMachFromPressureRatioOutputs)[0];
    }

    private static readonly string[] NormalShockMachFromDensityRatioInputs = ["gamma", "ratio"];
    private static readonly string[] NormalShockMachFromDensityRatioOutputs = ["normalShockMachFromDensityRatio"];

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_density_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain NormalShockMachFromDensityRatio(Measured gamma, Measured ratio)
    {
        return NormalShockMachFromDensityRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_density_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain NormalShockMachFromDensityRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_normal_shock_mach_from_density_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, NormalShockMachFromDensityRatioInputs, NormalShockMachFromDensityRatioOutputs)[0];
    }

    private static readonly string[] NormalShockMachFromTemperatureRatioInputs = ["gamma", "ratio"];
    private static readonly string[] NormalShockMachFromTemperatureRatioOutputs = ["normalShockMachFromTemperatureRatio"];

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_temperature_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain NormalShockMachFromTemperatureRatio(Measured gamma, Measured ratio)
    {
        return NormalShockMachFromTemperatureRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_temperature_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain NormalShockMachFromTemperatureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_normal_shock_mach_from_temperature_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, NormalShockMachFromTemperatureRatioInputs, NormalShockMachFromTemperatureRatioOutputs)[0];
    }

    private static readonly string[] NormalShockMachFromTotalPressureRatioInputs = ["gamma", "ratio"];
    private static readonly string[] NormalShockMachFromTotalPressureRatioOutputs = ["normalShockMachFromTotalPressureRatio"];

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_total_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain NormalShockMachFromTotalPressureRatio(Measured gamma, Measured ratio)
    {
        return NormalShockMachFromTotalPressureRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_total_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain NormalShockMachFromTotalPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_normal_shock_mach_from_total_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, NormalShockMachFromTotalPressureRatioInputs, NormalShockMachFromTotalPressureRatioOutputs)[0];
    }

    private static readonly string[] NormalShockMachFromDownstreamMachInputs = ["gamma", "mach2"];
    private static readonly string[] NormalShockMachFromDownstreamMachOutputs = ["normalShockMachFromDownstreamMach"];

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_downstream_mach_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain NormalShockMachFromDownstreamMach(Measured gamma, Measured mach2)
    {
        return NormalShockMachFromDownstreamMachPropagate([gamma.Value, mach2.Value], [gamma.StdDev, mach2.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_normal_shock_mach_from_downstream_mach_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain NormalShockMachFromDownstreamMachPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_normal_shock_mach_from_downstream_mach_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, NormalShockMachFromDownstreamMachInputs, NormalShockMachFromDownstreamMachOutputs)[0];
    }

    private static readonly string[] FannoMachFromTemperatureRatioInputs = ["gamma", "ratio"];
    private static readonly string[] FannoMachFromTemperatureRatioOutputs = ["fannoMachFromTemperatureRatio"];

    /// <summary>Calls <c>rm_comp_fanno_mach_from_temperature_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain FannoMachFromTemperatureRatio(Measured gamma, Measured ratio)
    {
        return FannoMachFromTemperatureRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_fanno_mach_from_temperature_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain FannoMachFromTemperatureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_fanno_mach_from_temperature_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, FannoMachFromTemperatureRatioInputs, FannoMachFromTemperatureRatioOutputs)[0];
    }

    private static readonly string[] FannoMachFromPressureRatioInputs = ["gamma", "ratio"];
    private static readonly string[] FannoMachFromPressureRatioOutputs = ["fannoMachFromPressureRatio"];

    /// <summary>Calls <c>rm_comp_fanno_mach_from_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain FannoMachFromPressureRatio(Measured gamma, Measured ratio)
    {
        return FannoMachFromPressureRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_fanno_mach_from_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain FannoMachFromPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_fanno_mach_from_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, FannoMachFromPressureRatioInputs, FannoMachFromPressureRatioOutputs)[0];
    }

    private static readonly string[] RayleighMachFromPressureRatioInputs = ["gamma", "ratio"];
    private static readonly string[] RayleighMachFromPressureRatioOutputs = ["rayleighMachFromPressureRatio"];

    /// <summary>Calls <c>rm_comp_rayleigh_mach_from_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain RayleighMachFromPressureRatio(Measured gamma, Measured ratio)
    {
        return RayleighMachFromPressureRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null);
    }

    /// <summary>Calls <c>rm_comp_rayleigh_mach_from_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain RayleighMachFromPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_rayleigh_mach_from_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, RayleighMachFromPressureRatioInputs, RayleighMachFromPressureRatioOutputs)[0];
    }

    private static readonly string[] FannoMachFromFrictionParameterInputs = ["gamma", "value"];
    private static readonly string[] FannoMachFromFrictionParameterOutputs = ["fannoMachFromFrictionParameter"];

    /// <summary>Calls <c>rm_comp_fanno_mach_from_friction_parameter_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain FannoMachFromFrictionParameter(Measured gamma, Measured value, int regime)
    {
        return FannoMachFromFrictionParameterPropagate([gamma.Value, value.Value], [gamma.StdDev, value.StdDev], null, regime);
    }

    /// <summary>Calls <c>rm_comp_fanno_mach_from_friction_parameter_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain FannoMachFromFrictionParameterPropagate(double[] values, double[] stdDevs, double[,]? correlation, int regime)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_fanno_mach_from_friction_parameter_propagate(ref values[0], ref stdDevs[0], ref matrix[0], regime, ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, FannoMachFromFrictionParameterInputs, FannoMachFromFrictionParameterOutputs)[0];
    }

    private static readonly string[] FannoMachFromTotalPressureRatioInputs = ["gamma", "ratio"];
    private static readonly string[] FannoMachFromTotalPressureRatioOutputs = ["fannoMachFromTotalPressureRatio"];

    /// <summary>Calls <c>rm_comp_fanno_mach_from_total_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain FannoMachFromTotalPressureRatio(Measured gamma, Measured ratio, int regime)
    {
        return FannoMachFromTotalPressureRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null, regime);
    }

    /// <summary>Calls <c>rm_comp_fanno_mach_from_total_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain FannoMachFromTotalPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation, int regime)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_fanno_mach_from_total_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], regime, ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, FannoMachFromTotalPressureRatioInputs, FannoMachFromTotalPressureRatioOutputs)[0];
    }

    private static readonly string[] RayleighMachFromTotalTemperatureRatioInputs = ["gamma", "ratio"];
    private static readonly string[] RayleighMachFromTotalTemperatureRatioOutputs = ["rayleighMachFromTotalTemperatureRatio"];

    /// <summary>Calls <c>rm_comp_rayleigh_mach_from_total_temperature_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain RayleighMachFromTotalTemperatureRatio(Measured gamma, Measured ratio, int regime)
    {
        return RayleighMachFromTotalTemperatureRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null, regime);
    }

    /// <summary>Calls <c>rm_comp_rayleigh_mach_from_total_temperature_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain RayleighMachFromTotalTemperatureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation, int regime)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_rayleigh_mach_from_total_temperature_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], regime, ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, RayleighMachFromTotalTemperatureRatioInputs, RayleighMachFromTotalTemperatureRatioOutputs)[0];
    }

    private static readonly string[] RayleighMachFromTotalPressureRatioInputs = ["gamma", "ratio"];
    private static readonly string[] RayleighMachFromTotalPressureRatioOutputs = ["rayleighMachFromTotalPressureRatio"];

    /// <summary>Calls <c>rm_comp_rayleigh_mach_from_total_pressure_ratio_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain RayleighMachFromTotalPressureRatio(Measured gamma, Measured ratio, int regime)
    {
        return RayleighMachFromTotalPressureRatioPropagate([gamma.Value, ratio.Value], [gamma.StdDev, ratio.StdDev], null, regime);
    }

    /// <summary>Calls <c>rm_comp_rayleigh_mach_from_total_pressure_ratio_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain RayleighMachFromTotalPressureRatioPropagate(double[] values, double[] stdDevs, double[,]? correlation, int regime)
    {
        int n = 2;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_rayleigh_mach_from_total_pressure_ratio_propagate(ref values[0], ref stdDevs[0], ref matrix[0], regime, ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, RayleighMachFromTotalPressureRatioInputs, RayleighMachFromTotalPressureRatioOutputs)[0];
    }

    private static readonly string[] ObliqueShockWaveAngleInputs = ["gamma", "mach", "theta"];
    private static readonly string[] ObliqueShockWaveAngleOutputs = ["obliqueShockWaveAngle"];

    /// <summary>Calls <c>rm_comp_oblique_shock_wave_angle_propagate</c> with independent measured inputs. The result has a value, a standard deviation, a gradient and warnings; throws <see cref="FluidCompressibleException"/> on an error.</summary>
    public static Uncertain ObliqueShockWaveAngle(Measured gamma, Measured mach, Measured theta, int branch)
    {
        return ObliqueShockWaveAnglePropagate([gamma.Value, mach.Value, theta.Value], [gamma.StdDev, mach.StdDev, theta.StdDev], null, branch);
    }

    /// <summary>Calls <c>rm_comp_oblique_shock_wave_angle_propagate</c> with arrays. <paramref name="correlation"/> is a square matrix of the inputs, or null for the identity.</summary>
    public static Uncertain ObliqueShockWaveAnglePropagate(double[] values, double[] stdDevs, double[,]? correlation, int branch)
    {
        int n = 3;
        double[] matrix = PrepareUncertain(values, stdDevs, correlation, n);
        var detail = default(NativeDetail);
        var raw = new NativeMeasuredOut[1];
        var gradient = new double[1 * n];
        int status = Native.rm_comp_oblique_shock_wave_angle_propagate(ref values[0], ref stdDevs[0], ref matrix[0], branch, ref raw[0], ref gradient[0], ref detail);
        Check(status, in detail);
        return DecodeUncertain(raw, gradient, ObliqueShockWaveAngleInputs, ObliqueShockWaveAngleOutputs)[0];
    }

}

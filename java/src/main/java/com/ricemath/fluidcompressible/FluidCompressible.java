package com.ricemath.fluidcompressible;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.ArrayList;
import java.util.List;

/**
 * Compressible perfect-gas flow through the C library. Ratios and Mach numbers have no unit;
 * angles are radians. Each call owns a confined arena and copies its result before closing it.
 * Floating arguments select the double or float overload. Invalid inputs throw
 * {@link FluidCompressibleException}. Regime and shock branch codes are explicit constants.
 */
public final class FluidCompressible {
    /** Subsonic inverse solution. */
    public static final int SUBSONIC = 0;
    /** Supersonic inverse solution. */
    public static final int SUPERSONIC = 1;
    /** Weak oblique shock. */
    public static final int WEAK = 0;
    /** Strong oblique shock. */
    public static final int STRONG = 1;

    private FluidCompressible() {}

    private static Number compute(MethodHandle handle, boolean single, Object... inputs) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(single ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(208, 8);
            List<Object> args = new ArrayList<>(List.of(inputs));
            args.add(out);
            args.add(detail);
            int status = (int) NativeLibrary.invoke(handle, args.toArray());
            if (status != 0) throw new FluidCompressibleException(status, detail);
            if (single) return out.get(ValueLayout.JAVA_FLOAT, 0);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    private static final MethodHandle H_ISENTROPIC_TEMPERATURE_RATIO = NativeLibrary.bind("rm_comp_isentropic_temperature_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic temperature ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicTemperatureRatio(double gamma, double mach) {
        return compute(H_ISENTROPIC_TEMPERATURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_TEMPERATURE_RATIO_F32 = NativeLibrary.bind("rm_comp_isentropic_temperature_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic temperature ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicTemperatureRatio(float gamma, float mach) {
        return compute(H_ISENTROPIC_TEMPERATURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_isentropic_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicPressureRatio(double gamma, double mach) {
        return compute(H_ISENTROPIC_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_isentropic_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicPressureRatio(float gamma, float mach) {
        return compute(H_ISENTROPIC_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_DENSITY_RATIO = NativeLibrary.bind("rm_comp_isentropic_density_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic density ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicDensityRatio(double gamma, double mach) {
        return compute(H_ISENTROPIC_DENSITY_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_DENSITY_RATIO_F32 = NativeLibrary.bind("rm_comp_isentropic_density_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic density ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicDensityRatio(float gamma, float mach) {
        return compute(H_ISENTROPIC_DENSITY_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_AREA_RATIO = NativeLibrary.bind("rm_comp_isentropic_area_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic area ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicAreaRatio(double gamma, double mach) {
        return compute(H_ISENTROPIC_AREA_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_AREA_RATIO_F32 = NativeLibrary.bind("rm_comp_isentropic_area_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic area ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicAreaRatio(float gamma, float mach) {
        return compute(H_ISENTROPIC_AREA_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO = NativeLibrary.bind("rm_comp_isentropic_mach_from_temperature_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic mach from temperature ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicMachFromTemperatureRatio(double gamma, double ratio) {
        return compute(H_ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO_F32 = NativeLibrary.bind("rm_comp_isentropic_mach_from_temperature_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic mach from temperature ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicMachFromTemperatureRatio(float gamma, float ratio) {
        return compute(H_ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_isentropic_mach_from_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic mach from pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicMachFromPressureRatio(double gamma, double ratio) {
        return compute(H_ISENTROPIC_MACH_FROM_PRESSURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_isentropic_mach_from_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic mach from pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicMachFromPressureRatio(float gamma, float ratio) {
        return compute(H_ISENTROPIC_MACH_FROM_PRESSURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_DENSITY_RATIO = NativeLibrary.bind("rm_comp_isentropic_mach_from_density_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic mach from density ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicMachFromDensityRatio(double gamma, double ratio) {
        return compute(H_ISENTROPIC_MACH_FROM_DENSITY_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_DENSITY_RATIO_F32 = NativeLibrary.bind("rm_comp_isentropic_mach_from_density_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic mach from density ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicMachFromDensityRatio(float gamma, float ratio) {
        return compute(H_ISENTROPIC_MACH_FROM_DENSITY_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_AREA_RATIO = NativeLibrary.bind("rm_comp_isentropic_mach_from_area_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic mach from area ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @param regime SUBSONIC or SUPERSONIC
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicMachFromAreaRatio(double gamma, double ratio, int regime) {
        return compute(H_ISENTROPIC_MACH_FROM_AREA_RATIO, false, gamma, ratio, regime).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_AREA_RATIO_F32 = NativeLibrary.bind("rm_comp_isentropic_mach_from_area_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes isentropic mach from area ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @param regime SUBSONIC or SUPERSONIC
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicMachFromAreaRatio(float gamma, float ratio, int regime) {
        return compute(H_ISENTROPIC_MACH_FROM_AREA_RATIO_F32, true, gamma, ratio, regime).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH = NativeLibrary.bind("rm_comp_normal_shock_mach",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock mach in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockMach(double gamma, double mach) {
        return compute(H_NORMAL_SHOCK_MACH, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_F32 = NativeLibrary.bind("rm_comp_normal_shock_mach_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock mach in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockMach(float gamma, float mach) {
        return compute(H_NORMAL_SHOCK_MACH_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_normal_shock_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockPressureRatio(double gamma, double mach) {
        return compute(H_NORMAL_SHOCK_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_normal_shock_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockPressureRatio(float gamma, float mach) {
        return compute(H_NORMAL_SHOCK_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_DENSITY_RATIO = NativeLibrary.bind("rm_comp_normal_shock_density_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock density ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockDensityRatio(double gamma, double mach) {
        return compute(H_NORMAL_SHOCK_DENSITY_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_DENSITY_RATIO_F32 = NativeLibrary.bind("rm_comp_normal_shock_density_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock density ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockDensityRatio(float gamma, float mach) {
        return compute(H_NORMAL_SHOCK_DENSITY_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_TEMPERATURE_RATIO = NativeLibrary.bind("rm_comp_normal_shock_temperature_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock temperature ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockTemperatureRatio(double gamma, double mach) {
        return compute(H_NORMAL_SHOCK_TEMPERATURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_TEMPERATURE_RATIO_F32 = NativeLibrary.bind("rm_comp_normal_shock_temperature_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock temperature ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockTemperatureRatio(float gamma, float mach) {
        return compute(H_NORMAL_SHOCK_TEMPERATURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_TOTAL_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_normal_shock_total_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock total pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockTotalPressureRatio(double gamma, double mach) {
        return compute(H_NORMAL_SHOCK_TOTAL_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_TOTAL_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_normal_shock_total_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock total pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockTotalPressureRatio(float gamma, float mach) {
        return compute(H_NORMAL_SHOCK_TOTAL_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_PITOT_RATIO = NativeLibrary.bind("rm_comp_normal_shock_pitot_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock pitot ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockPitotRatio(double gamma, double mach) {
        return compute(H_NORMAL_SHOCK_PITOT_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_PITOT_RATIO_F32 = NativeLibrary.bind("rm_comp_normal_shock_pitot_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock pitot ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockPitotRatio(float gamma, float mach) {
        return compute(H_NORMAL_SHOCK_PITOT_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_DEFLECTION = NativeLibrary.bind("rm_comp_oblique_shock_deflection",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock deflection in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @param beta shock wave angle in radians
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockDeflection(double gamma, double mach, double beta) {
        return compute(H_OBLIQUE_SHOCK_DEFLECTION, false, gamma, mach, beta).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_DEFLECTION_F32 = NativeLibrary.bind("rm_comp_oblique_shock_deflection_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock deflection in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @param beta shock wave angle in radians
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockDeflection(float gamma, float mach, float beta) {
        return compute(H_OBLIQUE_SHOCK_DEFLECTION_F32, true, gamma, mach, beta).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_DOWNSTREAM_MACH = NativeLibrary.bind("rm_comp_oblique_shock_downstream_mach",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock downstream mach in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @param beta shock wave angle in radians
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockDownstreamMach(double gamma, double mach, double beta) {
        return compute(H_OBLIQUE_SHOCK_DOWNSTREAM_MACH, false, gamma, mach, beta).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_DOWNSTREAM_MACH_F32 = NativeLibrary.bind("rm_comp_oblique_shock_downstream_mach_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock downstream mach in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @param beta shock wave angle in radians
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockDownstreamMach(float gamma, float mach, float beta) {
        return compute(H_OBLIQUE_SHOCK_DOWNSTREAM_MACH_F32, true, gamma, mach, beta).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_MAX_DEFLECTION = NativeLibrary.bind("rm_comp_oblique_shock_max_deflection",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock max deflection in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockMaxDeflection(double gamma, double mach) {
        return compute(H_OBLIQUE_SHOCK_MAX_DEFLECTION, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_MAX_DEFLECTION_F32 = NativeLibrary.bind("rm_comp_oblique_shock_max_deflection_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock max deflection in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockMaxDeflection(float gamma, float mach) {
        return compute(H_OBLIQUE_SHOCK_MAX_DEFLECTION_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE = NativeLibrary.bind("rm_comp_oblique_shock_max_deflection_wave_angle",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock max deflection wave angle in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockMaxDeflectionWaveAngle(double gamma, double mach) {
        return compute(H_OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE_F32 = NativeLibrary.bind("rm_comp_oblique_shock_max_deflection_wave_angle_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock max deflection wave angle in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockMaxDeflectionWaveAngle(float gamma, float mach) {
        return compute(H_OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_SONIC_WAVE_ANGLE = NativeLibrary.bind("rm_comp_oblique_shock_sonic_wave_angle",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock sonic wave angle in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockSonicWaveAngle(double gamma, double mach) {
        return compute(H_OBLIQUE_SHOCK_SONIC_WAVE_ANGLE, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_SONIC_WAVE_ANGLE_F32 = NativeLibrary.bind("rm_comp_oblique_shock_sonic_wave_angle_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock sonic wave angle in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockSonicWaveAngle(float gamma, float mach) {
        return compute(H_OBLIQUE_SHOCK_SONIC_WAVE_ANGLE_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_SONIC_DEFLECTION = NativeLibrary.bind("rm_comp_oblique_shock_sonic_deflection",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock sonic deflection in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockSonicDeflection(double gamma, double mach) {
        return compute(H_OBLIQUE_SHOCK_SONIC_DEFLECTION, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_SONIC_DEFLECTION_F32 = NativeLibrary.bind("rm_comp_oblique_shock_sonic_deflection_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock sonic deflection in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockSonicDeflection(float gamma, float mach) {
        return compute(H_OBLIQUE_SHOCK_SONIC_DEFLECTION_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_PRANDTL_MEYER_ANGLE = NativeLibrary.bind("rm_comp_prandtl_meyer_angle",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes prandtl meyer angle in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double prandtlMeyerAngle(double gamma, double mach) {
        return compute(H_PRANDTL_MEYER_ANGLE, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_PRANDTL_MEYER_ANGLE_F32 = NativeLibrary.bind("rm_comp_prandtl_meyer_angle_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes prandtl meyer angle in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float prandtlMeyerAngle(float gamma, float mach) {
        return compute(H_PRANDTL_MEYER_ANGLE_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_PRANDTL_MEYER_MAX_ANGLE = NativeLibrary.bind("rm_comp_prandtl_meyer_max_angle",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes prandtl meyer max angle in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double prandtlMeyerMaxAngle(double gamma) {
        return compute(H_PRANDTL_MEYER_MAX_ANGLE, false, gamma).doubleValue();
    }

    private static final MethodHandle H_PRANDTL_MEYER_MAX_ANGLE_F32 = NativeLibrary.bind("rm_comp_prandtl_meyer_max_angle_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes prandtl meyer max angle in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float prandtlMeyerMaxAngle(float gamma) {
        return compute(H_PRANDTL_MEYER_MAX_ANGLE_F32, true, gamma).floatValue();
    }

    private static final MethodHandle H_PRANDTL_MEYER_MACH = NativeLibrary.bind("rm_comp_prandtl_meyer_mach",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes prandtl meyer mach in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param nu Prandtl-Meyer angle in radians
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double prandtlMeyerMach(double gamma, double nu) {
        return compute(H_PRANDTL_MEYER_MACH, false, gamma, nu).doubleValue();
    }

    private static final MethodHandle H_PRANDTL_MEYER_MACH_F32 = NativeLibrary.bind("rm_comp_prandtl_meyer_mach_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes prandtl meyer mach in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param nu Prandtl-Meyer angle in radians
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float prandtlMeyerMach(float gamma, float nu) {
        return compute(H_PRANDTL_MEYER_MACH_F32, true, gamma, nu).floatValue();
    }

    private static final MethodHandle H_EXPANSION_FAN_MACH = NativeLibrary.bind("rm_comp_expansion_fan_mach",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes expansion fan mach in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @param turn expansion turn in radians
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double expansionFanMach(double gamma, double mach, double turn) {
        return compute(H_EXPANSION_FAN_MACH, false, gamma, mach, turn).doubleValue();
    }

    private static final MethodHandle H_EXPANSION_FAN_MACH_F32 = NativeLibrary.bind("rm_comp_expansion_fan_mach_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes expansion fan mach in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @param turn expansion turn in radians
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float expansionFanMach(float gamma, float mach, float turn) {
        return compute(H_EXPANSION_FAN_MACH_F32, true, gamma, mach, turn).floatValue();
    }

    private static final MethodHandle H_MACH_ANGLE = NativeLibrary.bind("rm_comp_mach_angle",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes mach angle in double precision.
     *
     * @param mach Mach number (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double machAngle(double mach) {
        return compute(H_MACH_ANGLE, false, mach).doubleValue();
    }

    private static final MethodHandle H_MACH_ANGLE_F32 = NativeLibrary.bind("rm_comp_mach_angle_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes mach angle in float precision.
     *
     * @param mach Mach number (no unit)
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float machAngle(float mach) {
        return compute(H_MACH_ANGLE_F32, true, mach).floatValue();
    }

    private static final MethodHandle H_FANNO_TEMPERATURE_RATIO = NativeLibrary.bind("rm_comp_fanno_temperature_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno temperature ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoTemperatureRatio(double gamma, double mach) {
        return compute(H_FANNO_TEMPERATURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_FANNO_TEMPERATURE_RATIO_F32 = NativeLibrary.bind("rm_comp_fanno_temperature_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno temperature ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoTemperatureRatio(float gamma, float mach) {
        return compute(H_FANNO_TEMPERATURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_FANNO_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_fanno_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoPressureRatio(double gamma, double mach) {
        return compute(H_FANNO_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_FANNO_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_fanno_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoPressureRatio(float gamma, float mach) {
        return compute(H_FANNO_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_FANNO_DENSITY_RATIO = NativeLibrary.bind("rm_comp_fanno_density_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno density ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoDensityRatio(double gamma, double mach) {
        return compute(H_FANNO_DENSITY_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_FANNO_DENSITY_RATIO_F32 = NativeLibrary.bind("rm_comp_fanno_density_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno density ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoDensityRatio(float gamma, float mach) {
        return compute(H_FANNO_DENSITY_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_FANNO_VELOCITY_RATIO = NativeLibrary.bind("rm_comp_fanno_velocity_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno velocity ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoVelocityRatio(double gamma, double mach) {
        return compute(H_FANNO_VELOCITY_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_FANNO_VELOCITY_RATIO_F32 = NativeLibrary.bind("rm_comp_fanno_velocity_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno velocity ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoVelocityRatio(float gamma, float mach) {
        return compute(H_FANNO_VELOCITY_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_FANNO_TOTAL_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_fanno_total_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno total pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoTotalPressureRatio(double gamma, double mach) {
        return compute(H_FANNO_TOTAL_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_FANNO_TOTAL_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_fanno_total_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno total pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoTotalPressureRatio(float gamma, float mach) {
        return compute(H_FANNO_TOTAL_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_FANNO_FRICTION_PARAMETER = NativeLibrary.bind("rm_comp_fanno_friction_parameter",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno friction parameter in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoFrictionParameter(double gamma, double mach) {
        return compute(H_FANNO_FRICTION_PARAMETER, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_FANNO_FRICTION_PARAMETER_F32 = NativeLibrary.bind("rm_comp_fanno_friction_parameter_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno friction parameter in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoFrictionParameter(float gamma, float mach) {
        return compute(H_FANNO_FRICTION_PARAMETER_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_rayleigh_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighPressureRatio(double gamma, double mach) {
        return compute(H_RAYLEIGH_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_rayleigh_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighPressureRatio(float gamma, float mach) {
        return compute(H_RAYLEIGH_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_TEMPERATURE_RATIO = NativeLibrary.bind("rm_comp_rayleigh_temperature_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh temperature ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighTemperatureRatio(double gamma, double mach) {
        return compute(H_RAYLEIGH_TEMPERATURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_TEMPERATURE_RATIO_F32 = NativeLibrary.bind("rm_comp_rayleigh_temperature_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh temperature ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighTemperatureRatio(float gamma, float mach) {
        return compute(H_RAYLEIGH_TEMPERATURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_DENSITY_RATIO = NativeLibrary.bind("rm_comp_rayleigh_density_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh density ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighDensityRatio(double gamma, double mach) {
        return compute(H_RAYLEIGH_DENSITY_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_DENSITY_RATIO_F32 = NativeLibrary.bind("rm_comp_rayleigh_density_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh density ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighDensityRatio(float gamma, float mach) {
        return compute(H_RAYLEIGH_DENSITY_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_VELOCITY_RATIO = NativeLibrary.bind("rm_comp_rayleigh_velocity_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh velocity ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighVelocityRatio(double gamma, double mach) {
        return compute(H_RAYLEIGH_VELOCITY_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_VELOCITY_RATIO_F32 = NativeLibrary.bind("rm_comp_rayleigh_velocity_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh velocity ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighVelocityRatio(float gamma, float mach) {
        return compute(H_RAYLEIGH_VELOCITY_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_TOTAL_TEMPERATURE_RATIO = NativeLibrary.bind("rm_comp_rayleigh_total_temperature_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh total temperature ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighTotalTemperatureRatio(double gamma, double mach) {
        return compute(H_RAYLEIGH_TOTAL_TEMPERATURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_TOTAL_TEMPERATURE_RATIO_F32 = NativeLibrary.bind("rm_comp_rayleigh_total_temperature_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh total temperature ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighTotalTemperatureRatio(float gamma, float mach) {
        return compute(H_RAYLEIGH_TOTAL_TEMPERATURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_TOTAL_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_rayleigh_total_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh total pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighTotalPressureRatio(double gamma, double mach) {
        return compute(H_RAYLEIGH_TOTAL_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_TOTAL_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_rayleigh_total_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh total pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighTotalPressureRatio(float gamma, float mach) {
        return compute(H_RAYLEIGH_TOTAL_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_normal_shock_mach_from_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock mach from pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockMachFromPressureRatio(double gamma, double ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_normal_shock_mach_from_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock mach from pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockMachFromPressureRatio(float gamma, float ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO = NativeLibrary.bind("rm_comp_normal_shock_mach_from_density_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock mach from density ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockMachFromDensityRatio(double gamma, double ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO_F32 = NativeLibrary.bind("rm_comp_normal_shock_mach_from_density_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock mach from density ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockMachFromDensityRatio(float gamma, float ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO = NativeLibrary.bind("rm_comp_normal_shock_mach_from_temperature_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock mach from temperature ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockMachFromTemperatureRatio(double gamma, double ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO_F32 = NativeLibrary.bind("rm_comp_normal_shock_mach_from_temperature_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock mach from temperature ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockMachFromTemperatureRatio(float gamma, float ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_normal_shock_mach_from_total_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock mach from total pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockMachFromTotalPressureRatio(double gamma, double ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_normal_shock_mach_from_total_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock mach from total pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockMachFromTotalPressureRatio(float gamma, float ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH = NativeLibrary.bind("rm_comp_normal_shock_mach_from_downstream_mach",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock mach from downstream mach in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach2 downstream Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockMachFromDownstreamMach(double gamma, double mach2) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH, false, gamma, mach2).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH_F32 = NativeLibrary.bind("rm_comp_normal_shock_mach_from_downstream_mach_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes normal shock mach from downstream mach in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach2 downstream Mach number (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockMachFromDownstreamMach(float gamma, float mach2) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH_F32, true, gamma, mach2).floatValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_TEMPERATURE_RATIO = NativeLibrary.bind("rm_comp_fanno_mach_from_temperature_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno mach from temperature ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoMachFromTemperatureRatio(double gamma, double ratio) {
        return compute(H_FANNO_MACH_FROM_TEMPERATURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_TEMPERATURE_RATIO_F32 = NativeLibrary.bind("rm_comp_fanno_mach_from_temperature_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno mach from temperature ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoMachFromTemperatureRatio(float gamma, float ratio) {
        return compute(H_FANNO_MACH_FROM_TEMPERATURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_fanno_mach_from_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno mach from pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoMachFromPressureRatio(double gamma, double ratio) {
        return compute(H_FANNO_MACH_FROM_PRESSURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_fanno_mach_from_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno mach from pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoMachFromPressureRatio(float gamma, float ratio) {
        return compute(H_FANNO_MACH_FROM_PRESSURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_MACH_FROM_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_rayleigh_mach_from_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh mach from pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighMachFromPressureRatio(double gamma, double ratio) {
        return compute(H_RAYLEIGH_MACH_FROM_PRESSURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_MACH_FROM_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_rayleigh_mach_from_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh mach from pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighMachFromPressureRatio(float gamma, float ratio) {
        return compute(H_RAYLEIGH_MACH_FROM_PRESSURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_FRICTION_PARAMETER = NativeLibrary.bind("rm_comp_fanno_mach_from_friction_parameter",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno mach from friction parameter in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param value friction parameter (no unit)
     *
     * @param regime SUBSONIC or SUPERSONIC
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoMachFromFrictionParameter(double gamma, double value, int regime) {
        return compute(H_FANNO_MACH_FROM_FRICTION_PARAMETER, false, gamma, value, regime).doubleValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_FRICTION_PARAMETER_F32 = NativeLibrary.bind("rm_comp_fanno_mach_from_friction_parameter_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno mach from friction parameter in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param value friction parameter (no unit)
     *
     * @param regime SUBSONIC or SUPERSONIC
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoMachFromFrictionParameter(float gamma, float value, int regime) {
        return compute(H_FANNO_MACH_FROM_FRICTION_PARAMETER_F32, true, gamma, value, regime).floatValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_fanno_mach_from_total_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno mach from total pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @param regime SUBSONIC or SUPERSONIC
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoMachFromTotalPressureRatio(double gamma, double ratio, int regime) {
        return compute(H_FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO, false, gamma, ratio, regime).doubleValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_fanno_mach_from_total_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes fanno mach from total pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @param regime SUBSONIC or SUPERSONIC
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoMachFromTotalPressureRatio(float gamma, float ratio, int regime) {
        return compute(H_FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO_F32, true, gamma, ratio, regime).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO = NativeLibrary.bind("rm_comp_rayleigh_mach_from_total_temperature_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh mach from total temperature ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @param regime SUBSONIC or SUPERSONIC
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighMachFromTotalTemperatureRatio(double gamma, double ratio, int regime) {
        return compute(H_RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO, false, gamma, ratio, regime).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO_F32 = NativeLibrary.bind("rm_comp_rayleigh_mach_from_total_temperature_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh mach from total temperature ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @param regime SUBSONIC or SUPERSONIC
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighMachFromTotalTemperatureRatio(float gamma, float ratio, int regime) {
        return compute(H_RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO_F32, true, gamma, ratio, regime).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO = NativeLibrary.bind("rm_comp_rayleigh_mach_from_total_pressure_ratio",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh mach from total pressure ratio in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @param regime SUBSONIC or SUPERSONIC
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighMachFromTotalPressureRatio(double gamma, double ratio, int regime) {
        return compute(H_RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO, false, gamma, ratio, regime).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO_F32 = NativeLibrary.bind("rm_comp_rayleigh_mach_from_total_pressure_ratio_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes rayleigh mach from total pressure ratio in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param ratio input ratio (no unit)
     *
     * @param regime SUBSONIC or SUPERSONIC
     *
     * @return computed value (no unit)
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighMachFromTotalPressureRatio(float gamma, float ratio, int regime) {
        return compute(H_RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO_F32, true, gamma, ratio, regime).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_WAVE_ANGLE = NativeLibrary.bind("rm_comp_oblique_shock_wave_angle",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock wave angle in double precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @param theta flow deflection in radians
     *
     * @param branch WEAK or STRONG
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockWaveAngle(double gamma, double mach, double theta, int branch) {
        return compute(H_OBLIQUE_SHOCK_WAVE_ANGLE, false, gamma, mach, theta, branch).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_WAVE_ANGLE_F32 = NativeLibrary.bind("rm_comp_oblique_shock_wave_angle_f32",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));

    /**
     * Computes oblique shock wave angle in float precision.
     *
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     *
     * @param mach Mach number (no unit)
     *
     * @param theta flow deflection in radians
     *
     * @param branch WEAK or STRONG
     *
     * @return angle in radians
     *
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockWaveAngle(float gamma, float mach, float theta, int branch) {
        return compute(H_OBLIQUE_SHOCK_WAVE_ANGLE_F32, true, gamma, mach, theta, branch).floatValue();
    }

    private static final MethodHandle H_ERROR_KIND = NativeLibrary.bind("rm_comp_error_kind",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT));
    private static final MethodHandle H_ERROR_KIND_NAME = NativeLibrary.bind("rm_comp_error_kind_name",
            FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT));
    private static final MethodHandle H_STATUS_NAME = NativeLibrary.bind("rm_comp_status_name",
            FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT));
    private static final MethodHandle H_VERSION = NativeLibrary.bind("rm_comp_version",
            FunctionDescriptor.of(ValueLayout.ADDRESS));

    /** Decode a C status.
     * @param code encoded C status
     * @return the error kind */
    public static FluidCompressibleException.Kind errorKind(int code) {
        return FluidCompressibleException.Kind.fromCode((int) NativeLibrary.invoke(H_ERROR_KIND, code));
    }

    /** Get a native error name.
     * @param code encoded C status
     * @return static name copied to Java */
    public static String errorKindName(int code) {
        return NativeLibrary.string((MemorySegment) NativeLibrary.invoke(H_ERROR_KIND_NAME, code));
    }

    /** Get a native status name.
     * @param status encoded C status
     * @return static name copied to Java */
    public static String statusName(int status) {
        return NativeLibrary.string((MemorySegment) NativeLibrary.invoke(H_STATUS_NAME, status));
    }

    /** Get the native library version.
     * @return version text */
    public static String version() {
        return NativeLibrary.string((MemorySegment) NativeLibrary.invoke(H_VERSION));
    }
}

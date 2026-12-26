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

    private static final MethodHandle H_ISENTROPIC_TEMPERATURE_RATIO = NativeLibrary.bindCompute("rm_comp_isentropic_temperature_ratio", false, 2, false);

    /**
     * Computes isentropic temperature ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicTemperatureRatio(double gamma, double mach) {
        return compute(H_ISENTROPIC_TEMPERATURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_TEMPERATURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_isentropic_temperature_ratio_f32", true, 2, false);

    /**
     * Computes isentropic temperature ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicTemperatureRatio(float gamma, float mach) {
        return compute(H_ISENTROPIC_TEMPERATURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_isentropic_pressure_ratio", false, 2, false);

    /**
     * Computes isentropic pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicPressureRatio(double gamma, double mach) {
        return compute(H_ISENTROPIC_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_isentropic_pressure_ratio_f32", true, 2, false);

    /**
     * Computes isentropic pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicPressureRatio(float gamma, float mach) {
        return compute(H_ISENTROPIC_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_DENSITY_RATIO = NativeLibrary.bindCompute("rm_comp_isentropic_density_ratio", false, 2, false);

    /**
     * Computes isentropic density ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicDensityRatio(double gamma, double mach) {
        return compute(H_ISENTROPIC_DENSITY_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_DENSITY_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_isentropic_density_ratio_f32", true, 2, false);

    /**
     * Computes isentropic density ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicDensityRatio(float gamma, float mach) {
        return compute(H_ISENTROPIC_DENSITY_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_AREA_RATIO = NativeLibrary.bindCompute("rm_comp_isentropic_area_ratio", false, 2, false);

    /**
     * Computes isentropic area ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicAreaRatio(double gamma, double mach) {
        return compute(H_ISENTROPIC_AREA_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_AREA_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_isentropic_area_ratio_f32", true, 2, false);

    /**
     * Computes isentropic area ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicAreaRatio(float gamma, float mach) {
        return compute(H_ISENTROPIC_AREA_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO = NativeLibrary.bindCompute("rm_comp_isentropic_mach_from_temperature_ratio", false, 2, false);

    /**
     * Computes isentropic mach from temperature ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicMachFromTemperatureRatio(double gamma, double ratio) {
        return compute(H_ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_isentropic_mach_from_temperature_ratio_f32", true, 2, false);

    /**
     * Computes isentropic mach from temperature ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicMachFromTemperatureRatio(float gamma, float ratio) {
        return compute(H_ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_isentropic_mach_from_pressure_ratio", false, 2, false);

    /**
     * Computes isentropic mach from pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicMachFromPressureRatio(double gamma, double ratio) {
        return compute(H_ISENTROPIC_MACH_FROM_PRESSURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_isentropic_mach_from_pressure_ratio_f32", true, 2, false);

    /**
     * Computes isentropic mach from pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicMachFromPressureRatio(float gamma, float ratio) {
        return compute(H_ISENTROPIC_MACH_FROM_PRESSURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_DENSITY_RATIO = NativeLibrary.bindCompute("rm_comp_isentropic_mach_from_density_ratio", false, 2, false);

    /**
     * Computes isentropic mach from density ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicMachFromDensityRatio(double gamma, double ratio) {
        return compute(H_ISENTROPIC_MACH_FROM_DENSITY_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_DENSITY_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_isentropic_mach_from_density_ratio_f32", true, 2, false);

    /**
     * Computes isentropic mach from density ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicMachFromDensityRatio(float gamma, float ratio) {
        return compute(H_ISENTROPIC_MACH_FROM_DENSITY_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_AREA_RATIO = NativeLibrary.bindCompute("rm_comp_isentropic_mach_from_area_ratio", false, 2, true);

    /**
     * Computes isentropic mach from area ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @param regime SUBSONIC or SUPERSONIC
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicMachFromAreaRatio(double gamma, double ratio, int regime) {
        return compute(H_ISENTROPIC_MACH_FROM_AREA_RATIO, false, gamma, ratio, regime).doubleValue();
    }

    private static final MethodHandle H_ISENTROPIC_MACH_FROM_AREA_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_isentropic_mach_from_area_ratio_f32", true, 2, true);

    /**
     * Computes isentropic mach from area ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @param regime SUBSONIC or SUPERSONIC
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicMachFromAreaRatio(float gamma, float ratio, int regime) {
        return compute(H_ISENTROPIC_MACH_FROM_AREA_RATIO_F32, true, gamma, ratio, regime).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH = NativeLibrary.bindCompute("rm_comp_normal_shock_mach", false, 2, false);

    /**
     * Computes normal shock mach in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockMach(double gamma, double mach) {
        return compute(H_NORMAL_SHOCK_MACH, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_F32 = NativeLibrary.bindCompute("rm_comp_normal_shock_mach_f32", true, 2, false);

    /**
     * Computes normal shock mach in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockMach(float gamma, float mach) {
        return compute(H_NORMAL_SHOCK_MACH_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_normal_shock_pressure_ratio", false, 2, false);

    /**
     * Computes normal shock pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockPressureRatio(double gamma, double mach) {
        return compute(H_NORMAL_SHOCK_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_normal_shock_pressure_ratio_f32", true, 2, false);

    /**
     * Computes normal shock pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockPressureRatio(float gamma, float mach) {
        return compute(H_NORMAL_SHOCK_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_DENSITY_RATIO = NativeLibrary.bindCompute("rm_comp_normal_shock_density_ratio", false, 2, false);

    /**
     * Computes normal shock density ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockDensityRatio(double gamma, double mach) {
        return compute(H_NORMAL_SHOCK_DENSITY_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_DENSITY_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_normal_shock_density_ratio_f32", true, 2, false);

    /**
     * Computes normal shock density ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockDensityRatio(float gamma, float mach) {
        return compute(H_NORMAL_SHOCK_DENSITY_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_TEMPERATURE_RATIO = NativeLibrary.bindCompute("rm_comp_normal_shock_temperature_ratio", false, 2, false);

    /**
     * Computes normal shock temperature ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockTemperatureRatio(double gamma, double mach) {
        return compute(H_NORMAL_SHOCK_TEMPERATURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_TEMPERATURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_normal_shock_temperature_ratio_f32", true, 2, false);

    /**
     * Computes normal shock temperature ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockTemperatureRatio(float gamma, float mach) {
        return compute(H_NORMAL_SHOCK_TEMPERATURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_TOTAL_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_normal_shock_total_pressure_ratio", false, 2, false);

    /**
     * Computes normal shock total pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockTotalPressureRatio(double gamma, double mach) {
        return compute(H_NORMAL_SHOCK_TOTAL_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_TOTAL_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_normal_shock_total_pressure_ratio_f32", true, 2, false);

    /**
     * Computes normal shock total pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockTotalPressureRatio(float gamma, float mach) {
        return compute(H_NORMAL_SHOCK_TOTAL_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_PITOT_RATIO = NativeLibrary.bindCompute("rm_comp_normal_shock_pitot_ratio", false, 2, false);

    /**
     * Computes normal shock pitot ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockPitotRatio(double gamma, double mach) {
        return compute(H_NORMAL_SHOCK_PITOT_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_PITOT_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_normal_shock_pitot_ratio_f32", true, 2, false);

    /**
     * Computes normal shock pitot ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockPitotRatio(float gamma, float mach) {
        return compute(H_NORMAL_SHOCK_PITOT_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_DEFLECTION = NativeLibrary.bindCompute("rm_comp_oblique_shock_deflection", false, 3, false);

    /**
     * Computes oblique shock deflection in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param beta shock wave angle in radians
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockDeflection(double gamma, double mach, double beta) {
        return compute(H_OBLIQUE_SHOCK_DEFLECTION, false, gamma, mach, beta).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_DEFLECTION_F32 = NativeLibrary.bindCompute("rm_comp_oblique_shock_deflection_f32", true, 3, false);

    /**
     * Computes oblique shock deflection in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param beta shock wave angle in radians
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockDeflection(float gamma, float mach, float beta) {
        return compute(H_OBLIQUE_SHOCK_DEFLECTION_F32, true, gamma, mach, beta).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_DOWNSTREAM_MACH = NativeLibrary.bindCompute("rm_comp_oblique_shock_downstream_mach", false, 3, false);

    /**
     * Computes oblique shock downstream mach in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param beta shock wave angle in radians
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockDownstreamMach(double gamma, double mach, double beta) {
        return compute(H_OBLIQUE_SHOCK_DOWNSTREAM_MACH, false, gamma, mach, beta).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_DOWNSTREAM_MACH_F32 = NativeLibrary.bindCompute("rm_comp_oblique_shock_downstream_mach_f32", true, 3, false);

    /**
     * Computes oblique shock downstream mach in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param beta shock wave angle in radians
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockDownstreamMach(float gamma, float mach, float beta) {
        return compute(H_OBLIQUE_SHOCK_DOWNSTREAM_MACH_F32, true, gamma, mach, beta).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_MAX_DEFLECTION = NativeLibrary.bindCompute("rm_comp_oblique_shock_max_deflection", false, 2, false);

    /**
     * Computes oblique shock max deflection in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockMaxDeflection(double gamma, double mach) {
        return compute(H_OBLIQUE_SHOCK_MAX_DEFLECTION, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_MAX_DEFLECTION_F32 = NativeLibrary.bindCompute("rm_comp_oblique_shock_max_deflection_f32", true, 2, false);

    /**
     * Computes oblique shock max deflection in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockMaxDeflection(float gamma, float mach) {
        return compute(H_OBLIQUE_SHOCK_MAX_DEFLECTION_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE = NativeLibrary.bindCompute("rm_comp_oblique_shock_max_deflection_wave_angle", false, 2, false);

    /**
     * Computes oblique shock max deflection wave angle in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockMaxDeflectionWaveAngle(double gamma, double mach) {
        return compute(H_OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE_F32 = NativeLibrary.bindCompute("rm_comp_oblique_shock_max_deflection_wave_angle_f32", true, 2, false);

    /**
     * Computes oblique shock max deflection wave angle in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockMaxDeflectionWaveAngle(float gamma, float mach) {
        return compute(H_OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_SONIC_WAVE_ANGLE = NativeLibrary.bindCompute("rm_comp_oblique_shock_sonic_wave_angle", false, 2, false);

    /**
     * Computes oblique shock sonic wave angle in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockSonicWaveAngle(double gamma, double mach) {
        return compute(H_OBLIQUE_SHOCK_SONIC_WAVE_ANGLE, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_SONIC_WAVE_ANGLE_F32 = NativeLibrary.bindCompute("rm_comp_oblique_shock_sonic_wave_angle_f32", true, 2, false);

    /**
     * Computes oblique shock sonic wave angle in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockSonicWaveAngle(float gamma, float mach) {
        return compute(H_OBLIQUE_SHOCK_SONIC_WAVE_ANGLE_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_SONIC_DEFLECTION = NativeLibrary.bindCompute("rm_comp_oblique_shock_sonic_deflection", false, 2, false);

    /**
     * Computes oblique shock sonic deflection in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockSonicDeflection(double gamma, double mach) {
        return compute(H_OBLIQUE_SHOCK_SONIC_DEFLECTION, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_SONIC_DEFLECTION_F32 = NativeLibrary.bindCompute("rm_comp_oblique_shock_sonic_deflection_f32", true, 2, false);

    /**
     * Computes oblique shock sonic deflection in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float obliqueShockSonicDeflection(float gamma, float mach) {
        return compute(H_OBLIQUE_SHOCK_SONIC_DEFLECTION_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_PRANDTL_MEYER_ANGLE = NativeLibrary.bindCompute("rm_comp_prandtl_meyer_angle", false, 2, false);

    /**
     * Computes prandtl meyer angle in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double prandtlMeyerAngle(double gamma, double mach) {
        return compute(H_PRANDTL_MEYER_ANGLE, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_PRANDTL_MEYER_ANGLE_F32 = NativeLibrary.bindCompute("rm_comp_prandtl_meyer_angle_f32", true, 2, false);

    /**
     * Computes prandtl meyer angle in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float prandtlMeyerAngle(float gamma, float mach) {
        return compute(H_PRANDTL_MEYER_ANGLE_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_PRANDTL_MEYER_MAX_ANGLE = NativeLibrary.bindCompute("rm_comp_prandtl_meyer_max_angle", false, 1, false);

    /**
     * Computes prandtl meyer max angle in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double prandtlMeyerMaxAngle(double gamma) {
        return compute(H_PRANDTL_MEYER_MAX_ANGLE, false, gamma).doubleValue();
    }

    private static final MethodHandle H_PRANDTL_MEYER_MAX_ANGLE_F32 = NativeLibrary.bindCompute("rm_comp_prandtl_meyer_max_angle_f32", true, 1, false);

    /**
     * Computes prandtl meyer max angle in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float prandtlMeyerMaxAngle(float gamma) {
        return compute(H_PRANDTL_MEYER_MAX_ANGLE_F32, true, gamma).floatValue();
    }

    private static final MethodHandle H_PRANDTL_MEYER_MACH = NativeLibrary.bindCompute("rm_comp_prandtl_meyer_mach", false, 2, false);

    /**
     * Computes prandtl meyer mach in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param nu Prandtl-Meyer angle in radians
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double prandtlMeyerMach(double gamma, double nu) {
        return compute(H_PRANDTL_MEYER_MACH, false, gamma, nu).doubleValue();
    }

    private static final MethodHandle H_PRANDTL_MEYER_MACH_F32 = NativeLibrary.bindCompute("rm_comp_prandtl_meyer_mach_f32", true, 2, false);

    /**
     * Computes prandtl meyer mach in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param nu Prandtl-Meyer angle in radians
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float prandtlMeyerMach(float gamma, float nu) {
        return compute(H_PRANDTL_MEYER_MACH_F32, true, gamma, nu).floatValue();
    }

    private static final MethodHandle H_EXPANSION_FAN_MACH = NativeLibrary.bindCompute("rm_comp_expansion_fan_mach", false, 3, false);

    /**
     * Computes expansion fan mach in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param turn expansion turn in radians
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double expansionFanMach(double gamma, double mach, double turn) {
        return compute(H_EXPANSION_FAN_MACH, false, gamma, mach, turn).doubleValue();
    }

    private static final MethodHandle H_EXPANSION_FAN_MACH_F32 = NativeLibrary.bindCompute("rm_comp_expansion_fan_mach_f32", true, 3, false);

    /**
     * Computes expansion fan mach in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param turn expansion turn in radians
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float expansionFanMach(float gamma, float mach, float turn) {
        return compute(H_EXPANSION_FAN_MACH_F32, true, gamma, mach, turn).floatValue();
    }

    private static final MethodHandle H_MACH_ANGLE = NativeLibrary.bindCompute("rm_comp_mach_angle", false, 1, false);

    /**
     * Computes mach angle in double precision.
     * @param mach Mach number (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double machAngle(double mach) {
        return compute(H_MACH_ANGLE, false, mach).doubleValue();
    }

    private static final MethodHandle H_MACH_ANGLE_F32 = NativeLibrary.bindCompute("rm_comp_mach_angle_f32", true, 1, false);

    /**
     * Computes mach angle in float precision.
     * @param mach Mach number (no unit)
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float machAngle(float mach) {
        return compute(H_MACH_ANGLE_F32, true, mach).floatValue();
    }

    private static final MethodHandle H_FANNO_TEMPERATURE_RATIO = NativeLibrary.bindCompute("rm_comp_fanno_temperature_ratio", false, 2, false);

    /**
     * Computes fanno temperature ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoTemperatureRatio(double gamma, double mach) {
        return compute(H_FANNO_TEMPERATURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_FANNO_TEMPERATURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_fanno_temperature_ratio_f32", true, 2, false);

    /**
     * Computes fanno temperature ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoTemperatureRatio(float gamma, float mach) {
        return compute(H_FANNO_TEMPERATURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_FANNO_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_fanno_pressure_ratio", false, 2, false);

    /**
     * Computes fanno pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoPressureRatio(double gamma, double mach) {
        return compute(H_FANNO_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_FANNO_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_fanno_pressure_ratio_f32", true, 2, false);

    /**
     * Computes fanno pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoPressureRatio(float gamma, float mach) {
        return compute(H_FANNO_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_FANNO_DENSITY_RATIO = NativeLibrary.bindCompute("rm_comp_fanno_density_ratio", false, 2, false);

    /**
     * Computes fanno density ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoDensityRatio(double gamma, double mach) {
        return compute(H_FANNO_DENSITY_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_FANNO_DENSITY_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_fanno_density_ratio_f32", true, 2, false);

    /**
     * Computes fanno density ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoDensityRatio(float gamma, float mach) {
        return compute(H_FANNO_DENSITY_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_FANNO_VELOCITY_RATIO = NativeLibrary.bindCompute("rm_comp_fanno_velocity_ratio", false, 2, false);

    /**
     * Computes fanno velocity ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoVelocityRatio(double gamma, double mach) {
        return compute(H_FANNO_VELOCITY_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_FANNO_VELOCITY_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_fanno_velocity_ratio_f32", true, 2, false);

    /**
     * Computes fanno velocity ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoVelocityRatio(float gamma, float mach) {
        return compute(H_FANNO_VELOCITY_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_FANNO_TOTAL_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_fanno_total_pressure_ratio", false, 2, false);

    /**
     * Computes fanno total pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoTotalPressureRatio(double gamma, double mach) {
        return compute(H_FANNO_TOTAL_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_FANNO_TOTAL_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_fanno_total_pressure_ratio_f32", true, 2, false);

    /**
     * Computes fanno total pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoTotalPressureRatio(float gamma, float mach) {
        return compute(H_FANNO_TOTAL_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_FANNO_FRICTION_PARAMETER = NativeLibrary.bindCompute("rm_comp_fanno_friction_parameter", false, 2, false);

    /**
     * Computes fanno friction parameter in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoFrictionParameter(double gamma, double mach) {
        return compute(H_FANNO_FRICTION_PARAMETER, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_FANNO_FRICTION_PARAMETER_F32 = NativeLibrary.bindCompute("rm_comp_fanno_friction_parameter_f32", true, 2, false);

    /**
     * Computes fanno friction parameter in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoFrictionParameter(float gamma, float mach) {
        return compute(H_FANNO_FRICTION_PARAMETER_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_rayleigh_pressure_ratio", false, 2, false);

    /**
     * Computes rayleigh pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighPressureRatio(double gamma, double mach) {
        return compute(H_RAYLEIGH_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_rayleigh_pressure_ratio_f32", true, 2, false);

    /**
     * Computes rayleigh pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighPressureRatio(float gamma, float mach) {
        return compute(H_RAYLEIGH_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_TEMPERATURE_RATIO = NativeLibrary.bindCompute("rm_comp_rayleigh_temperature_ratio", false, 2, false);

    /**
     * Computes rayleigh temperature ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighTemperatureRatio(double gamma, double mach) {
        return compute(H_RAYLEIGH_TEMPERATURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_TEMPERATURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_rayleigh_temperature_ratio_f32", true, 2, false);

    /**
     * Computes rayleigh temperature ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighTemperatureRatio(float gamma, float mach) {
        return compute(H_RAYLEIGH_TEMPERATURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_DENSITY_RATIO = NativeLibrary.bindCompute("rm_comp_rayleigh_density_ratio", false, 2, false);

    /**
     * Computes rayleigh density ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighDensityRatio(double gamma, double mach) {
        return compute(H_RAYLEIGH_DENSITY_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_DENSITY_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_rayleigh_density_ratio_f32", true, 2, false);

    /**
     * Computes rayleigh density ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighDensityRatio(float gamma, float mach) {
        return compute(H_RAYLEIGH_DENSITY_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_VELOCITY_RATIO = NativeLibrary.bindCompute("rm_comp_rayleigh_velocity_ratio", false, 2, false);

    /**
     * Computes rayleigh velocity ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighVelocityRatio(double gamma, double mach) {
        return compute(H_RAYLEIGH_VELOCITY_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_VELOCITY_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_rayleigh_velocity_ratio_f32", true, 2, false);

    /**
     * Computes rayleigh velocity ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighVelocityRatio(float gamma, float mach) {
        return compute(H_RAYLEIGH_VELOCITY_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_TOTAL_TEMPERATURE_RATIO = NativeLibrary.bindCompute("rm_comp_rayleigh_total_temperature_ratio", false, 2, false);

    /**
     * Computes rayleigh total temperature ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighTotalTemperatureRatio(double gamma, double mach) {
        return compute(H_RAYLEIGH_TOTAL_TEMPERATURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_TOTAL_TEMPERATURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_rayleigh_total_temperature_ratio_f32", true, 2, false);

    /**
     * Computes rayleigh total temperature ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighTotalTemperatureRatio(float gamma, float mach) {
        return compute(H_RAYLEIGH_TOTAL_TEMPERATURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_TOTAL_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_rayleigh_total_pressure_ratio", false, 2, false);

    /**
     * Computes rayleigh total pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighTotalPressureRatio(double gamma, double mach) {
        return compute(H_RAYLEIGH_TOTAL_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_TOTAL_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_rayleigh_total_pressure_ratio_f32", true, 2, false);

    /**
     * Computes rayleigh total pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighTotalPressureRatio(float gamma, float mach) {
        return compute(H_RAYLEIGH_TOTAL_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_normal_shock_mach_from_pressure_ratio", false, 2, false);

    /**
     * Computes normal shock mach from pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockMachFromPressureRatio(double gamma, double ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_normal_shock_mach_from_pressure_ratio_f32", true, 2, false);

    /**
     * Computes normal shock mach from pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockMachFromPressureRatio(float gamma, float ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO = NativeLibrary.bindCompute("rm_comp_normal_shock_mach_from_density_ratio", false, 2, false);

    /**
     * Computes normal shock mach from density ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockMachFromDensityRatio(double gamma, double ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_normal_shock_mach_from_density_ratio_f32", true, 2, false);

    /**
     * Computes normal shock mach from density ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockMachFromDensityRatio(float gamma, float ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO = NativeLibrary.bindCompute("rm_comp_normal_shock_mach_from_temperature_ratio", false, 2, false);

    /**
     * Computes normal shock mach from temperature ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockMachFromTemperatureRatio(double gamma, double ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_normal_shock_mach_from_temperature_ratio_f32", true, 2, false);

    /**
     * Computes normal shock mach from temperature ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockMachFromTemperatureRatio(float gamma, float ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_normal_shock_mach_from_total_pressure_ratio", false, 2, false);

    /**
     * Computes normal shock mach from total pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockMachFromTotalPressureRatio(double gamma, double ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_normal_shock_mach_from_total_pressure_ratio_f32", true, 2, false);

    /**
     * Computes normal shock mach from total pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockMachFromTotalPressureRatio(float gamma, float ratio) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH = NativeLibrary.bindCompute("rm_comp_normal_shock_mach_from_downstream_mach", false, 2, false);

    /**
     * Computes normal shock mach from downstream mach in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach2 downstream Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double normalShockMachFromDownstreamMach(double gamma, double mach2) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH, false, gamma, mach2).doubleValue();
    }

    private static final MethodHandle H_NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH_F32 = NativeLibrary.bindCompute("rm_comp_normal_shock_mach_from_downstream_mach_f32", true, 2, false);

    /**
     * Computes normal shock mach from downstream mach in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach2 downstream Mach number (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float normalShockMachFromDownstreamMach(float gamma, float mach2) {
        return compute(H_NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH_F32, true, gamma, mach2).floatValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_TEMPERATURE_RATIO = NativeLibrary.bindCompute("rm_comp_fanno_mach_from_temperature_ratio", false, 2, false);

    /**
     * Computes fanno mach from temperature ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoMachFromTemperatureRatio(double gamma, double ratio) {
        return compute(H_FANNO_MACH_FROM_TEMPERATURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_TEMPERATURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_fanno_mach_from_temperature_ratio_f32", true, 2, false);

    /**
     * Computes fanno mach from temperature ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoMachFromTemperatureRatio(float gamma, float ratio) {
        return compute(H_FANNO_MACH_FROM_TEMPERATURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_fanno_mach_from_pressure_ratio", false, 2, false);

    /**
     * Computes fanno mach from pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoMachFromPressureRatio(double gamma, double ratio) {
        return compute(H_FANNO_MACH_FROM_PRESSURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_fanno_mach_from_pressure_ratio_f32", true, 2, false);

    /**
     * Computes fanno mach from pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoMachFromPressureRatio(float gamma, float ratio) {
        return compute(H_FANNO_MACH_FROM_PRESSURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_MACH_FROM_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_rayleigh_mach_from_pressure_ratio", false, 2, false);

    /**
     * Computes rayleigh mach from pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighMachFromPressureRatio(double gamma, double ratio) {
        return compute(H_RAYLEIGH_MACH_FROM_PRESSURE_RATIO, false, gamma, ratio).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_MACH_FROM_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_rayleigh_mach_from_pressure_ratio_f32", true, 2, false);

    /**
     * Computes rayleigh mach from pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighMachFromPressureRatio(float gamma, float ratio) {
        return compute(H_RAYLEIGH_MACH_FROM_PRESSURE_RATIO_F32, true, gamma, ratio).floatValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_FRICTION_PARAMETER = NativeLibrary.bindCompute("rm_comp_fanno_mach_from_friction_parameter", false, 2, true);

    /**
     * Computes fanno mach from friction parameter in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param value friction parameter (no unit)
     * @param regime SUBSONIC or SUPERSONIC
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoMachFromFrictionParameter(double gamma, double value, int regime) {
        return compute(H_FANNO_MACH_FROM_FRICTION_PARAMETER, false, gamma, value, regime).doubleValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_FRICTION_PARAMETER_F32 = NativeLibrary.bindCompute("rm_comp_fanno_mach_from_friction_parameter_f32", true, 2, true);

    /**
     * Computes fanno mach from friction parameter in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param value friction parameter (no unit)
     * @param regime SUBSONIC or SUPERSONIC
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoMachFromFrictionParameter(float gamma, float value, int regime) {
        return compute(H_FANNO_MACH_FROM_FRICTION_PARAMETER_F32, true, gamma, value, regime).floatValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_fanno_mach_from_total_pressure_ratio", false, 2, true);

    /**
     * Computes fanno mach from total pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @param regime SUBSONIC or SUPERSONIC
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double fannoMachFromTotalPressureRatio(double gamma, double ratio, int regime) {
        return compute(H_FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO, false, gamma, ratio, regime).doubleValue();
    }

    private static final MethodHandle H_FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_fanno_mach_from_total_pressure_ratio_f32", true, 2, true);

    /**
     * Computes fanno mach from total pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @param regime SUBSONIC or SUPERSONIC
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float fannoMachFromTotalPressureRatio(float gamma, float ratio, int regime) {
        return compute(H_FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO_F32, true, gamma, ratio, regime).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO = NativeLibrary.bindCompute("rm_comp_rayleigh_mach_from_total_temperature_ratio", false, 2, true);

    /**
     * Computes rayleigh mach from total temperature ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @param regime SUBSONIC or SUPERSONIC
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighMachFromTotalTemperatureRatio(double gamma, double ratio, int regime) {
        return compute(H_RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO, false, gamma, ratio, regime).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_rayleigh_mach_from_total_temperature_ratio_f32", true, 2, true);

    /**
     * Computes rayleigh mach from total temperature ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @param regime SUBSONIC or SUPERSONIC
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighMachFromTotalTemperatureRatio(float gamma, float ratio, int regime) {
        return compute(H_RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO_F32, true, gamma, ratio, regime).floatValue();
    }

    private static final MethodHandle H_RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_rayleigh_mach_from_total_pressure_ratio", false, 2, true);

    /**
     * Computes rayleigh mach from total pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @param regime SUBSONIC or SUPERSONIC
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double rayleighMachFromTotalPressureRatio(double gamma, double ratio, int regime) {
        return compute(H_RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO, false, gamma, ratio, regime).doubleValue();
    }

    private static final MethodHandle H_RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_rayleigh_mach_from_total_pressure_ratio_f32", true, 2, true);

    /**
     * Computes rayleigh mach from total pressure ratio in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param ratio input ratio (no unit)
     * @param regime SUBSONIC or SUPERSONIC
     * @return computed value (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float rayleighMachFromTotalPressureRatio(float gamma, float ratio, int regime) {
        return compute(H_RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO_F32, true, gamma, ratio, regime).floatValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_WAVE_ANGLE = NativeLibrary.bindCompute("rm_comp_oblique_shock_wave_angle", false, 3, true);

    /**
     * Computes oblique shock wave angle in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param theta flow deflection in radians
     * @param branch WEAK or STRONG
     * @return angle in radians
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double obliqueShockWaveAngle(double gamma, double mach, double theta, int branch) {
        return compute(H_OBLIQUE_SHOCK_WAVE_ANGLE, false, gamma, mach, theta, branch).doubleValue();
    }

    private static final MethodHandle H_OBLIQUE_SHOCK_WAVE_ANGLE_F32 = NativeLibrary.bindCompute("rm_comp_oblique_shock_wave_angle_f32", true, 3, true);

    /**
     * Computes oblique shock wave angle in float precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param theta flow deflection in radians
     * @param branch WEAK or STRONG
     * @return angle in radians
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

    private static Object computeManyRaw(MethodHandle handle, boolean single, int count, Object... inputs) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate((single ? 4L : 8L) * count, 8);
            MemorySegment detail = arena.allocate(208, 8);
            List<Object> args = new ArrayList<>(List.of(inputs));
            args.add(out);
            args.add(detail);
            int status = (int) NativeLibrary.invoke(handle, args.toArray());
            if (status != 0) throw new FluidCompressibleException(status, detail);
            if (single) return out.toArray(ValueLayout.JAVA_FLOAT);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    private static double[] computeMany(MethodHandle handle, int count, Object... inputs) {
        return (double[]) computeManyRaw(handle, false, count, inputs);
    }

    private static float[] computeMany32(MethodHandle handle, int count, Object... inputs) {
        return (float[]) computeManyRaw(handle, true, count, inputs);
    }

    private static final MethodHandle H_CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL = NativeLibrary.bindCompute("rm_comp_conical_shock_flow_taylor_maccoll", false, 3, false);
    /**
     * Computes conical shock flow taylor maccoll in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param beta shock wave angle (radian)
     * @return 3 numbers in this order: cone angle (radian), surface Mach number, pressure ratio p_cone/p1
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double[] conicalShockFlowTaylorMaccoll(double gamma, double mach, double beta) {
        return computeMany(H_CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL, 3, gamma, mach, beta);
    }
    private static final MethodHandle H_CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL_F32 = NativeLibrary.bindCompute("rm_comp_conical_shock_flow_taylor_maccoll_f32", true, 3, false);
    /**
     * Computes conical shock flow taylor maccoll in float precision. See the double form for the units.
     * @param gamma input value, as in the double form
     * @param mach input value, as in the double form
     * @param beta input value, as in the double form
     * @return computed values
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float[] conicalShockFlowTaylorMaccoll(float gamma, float mach, float beta) {
        return computeMany32(H_CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL_F32, 3, gamma, mach, beta);
    }
    private static final MethodHandle H_CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL = NativeLibrary.bindCompute("rm_comp_conical_shock_max_cone_angle_taylor_maccoll", false, 2, false);
    /**
     * Computes conical shock max cone angle taylor maccoll in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double conicalShockMaxConeAngleTaylorMaccoll(double gamma, double mach) {
        return compute(H_CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL, false, gamma, mach).doubleValue();
    }
    private static final MethodHandle H_CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL_F32 = NativeLibrary.bindCompute("rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32", true, 2, false);
    /**
     * Computes conical shock max cone angle taylor maccoll in float precision. See the double form for the units.
     * @param gamma input value, as in the double form
     * @param mach input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float conicalShockMaxConeAngleTaylorMaccoll(float gamma, float mach) {
        return compute(H_CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL_F32, true, gamma, mach).floatValue();
    }
    private static final MethodHandle H_CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL = NativeLibrary.bindCompute("rm_comp_conical_shock_wave_angle_taylor_maccoll", false, 3, true);
    /**
     * Computes conical shock wave angle taylor maccoll in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param theta cone angle (radian)
     * @param branch shock branch code, WEAK or STRONG
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double conicalShockWaveAngleTaylorMaccoll(double gamma, double mach, double theta, int branch) {
        return compute(H_CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL, false, gamma, mach, theta, branch).doubleValue();
    }
    private static final MethodHandle H_CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL_F32 = NativeLibrary.bindCompute("rm_comp_conical_shock_wave_angle_taylor_maccoll_f32", true, 3, true);
    /**
     * Computes conical shock wave angle taylor maccoll in float precision. See the double form for the units.
     * @param gamma input value, as in the double form
     * @param mach input value, as in the double form
     * @param theta input value, as in the double form
     * @param branch input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float conicalShockWaveAngleTaylorMaccoll(float gamma, float mach, float theta, int branch) {
        return compute(H_CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL_F32, true, gamma, mach, theta, branch).floatValue();
    }
    private static final MethodHandle H_SHOCK_POLAR_VELOCITY = NativeLibrary.bindCompute("rm_comp_shock_polar_velocity", false, 3, false);
    /**
     * Computes shock polar velocity in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param beta shock wave angle (radian)
     * @return 2 numbers in this order: u/V1, v/V1
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double[] shockPolarVelocity(double gamma, double mach, double beta) {
        return computeMany(H_SHOCK_POLAR_VELOCITY, 2, gamma, mach, beta);
    }
    private static final MethodHandle H_SHOCK_POLAR_VELOCITY_F32 = NativeLibrary.bindCompute("rm_comp_shock_polar_velocity_f32", true, 3, false);
    /**
     * Computes shock polar velocity in float precision. See the double form for the units.
     * @param gamma input value, as in the double form
     * @param mach input value, as in the double form
     * @param beta input value, as in the double form
     * @return computed values
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float[] shockPolarVelocity(float gamma, float mach, float beta) {
        return computeMany32(H_SHOCK_POLAR_VELOCITY_F32, 2, gamma, mach, beta);
    }
    private static final MethodHandle H_SHOCK_POLAR_PRESSURE = NativeLibrary.bindCompute("rm_comp_shock_polar_pressure", false, 3, false);
    /**
     * Computes shock polar pressure in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param beta shock wave angle (radian)
     * @return 2 numbers in this order: deflection (radian), pressure ratio p2/p1
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double[] shockPolarPressure(double gamma, double mach, double beta) {
        return computeMany(H_SHOCK_POLAR_PRESSURE, 2, gamma, mach, beta);
    }
    private static final MethodHandle H_SHOCK_POLAR_PRESSURE_F32 = NativeLibrary.bindCompute("rm_comp_shock_polar_pressure_f32", true, 3, false);
    /**
     * Computes shock polar pressure in float precision. See the double form for the units.
     * @param gamma input value, as in the double form
     * @param mach input value, as in the double form
     * @param beta input value, as in the double form
     * @return computed values
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float[] shockPolarPressure(float gamma, float mach, float beta) {
        return computeMany32(H_SHOCK_POLAR_PRESSURE_F32, 2, gamma, mach, beta);
    }
    private static final MethodHandle H_OBLIQUE_SHOCK_REGULAR_REFLECTION = NativeLibrary.bindCompute("rm_comp_oblique_shock_regular_reflection", false, 3, true);
    /**
     * Computes oblique shock regular reflection in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @param beta shock wave angle (radian)
     * @param branch shock branch code, WEAK or STRONG
     * @return 6 numbers in this order: deflection (radian), intermediate Mach number, reflected wave angle (radian), wall angle (radian), downstream Mach number, pressure ratio p3/p1
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double[] obliqueShockRegularReflection(double gamma, double mach, double beta, int branch) {
        return computeMany(H_OBLIQUE_SHOCK_REGULAR_REFLECTION, 6, gamma, mach, beta, branch);
    }
    private static final MethodHandle H_OBLIQUE_SHOCK_REGULAR_REFLECTION_F32 = NativeLibrary.bindCompute("rm_comp_oblique_shock_regular_reflection_f32", true, 3, true);
    /**
     * Computes oblique shock regular reflection in float precision. See the double form for the units.
     * @param gamma input value, as in the double form
     * @param mach input value, as in the double form
     * @param beta input value, as in the double form
     * @param branch input value, as in the double form
     * @return computed values
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float[] obliqueShockRegularReflection(float gamma, float mach, float beta, int branch) {
        return computeMany32(H_OBLIQUE_SHOCK_REGULAR_REFLECTION_F32, 6, gamma, mach, beta, branch);
    }
    private static final MethodHandle H_END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_end_wall_reflected_shock_pressure_ratio", false, 2, false);
    /**
     * Computes end wall reflected shock pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param mach Mach number (no unit)
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double endWallReflectedShockPressureRatio(double gamma, double mach) {
        return compute(H_END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO, false, gamma, mach).doubleValue();
    }
    private static final MethodHandle H_END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_end_wall_reflected_shock_pressure_ratio_f32", true, 2, false);
    /**
     * Computes end wall reflected shock pressure ratio in float precision. See the double form for the units.
     * @param gamma input value, as in the double form
     * @param mach input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float endWallReflectedShockPressureRatio(float gamma, float mach) {
        return compute(H_END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO_F32, true, gamma, mach).floatValue();
    }
    private static final MethodHandle H_VIBRATIONAL_GAMMA = NativeLibrary.bindCompute("rm_comp_vibrational_gamma", false, 3, false);
    /**
     * Computes vibrational gamma in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param thetaV vibrational temperature (K)
     * @param temperature static temperature (K)
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double vibrationalGamma(double gamma, double thetaV, double temperature) {
        return compute(H_VIBRATIONAL_GAMMA, false, gamma, thetaV, temperature).doubleValue();
    }
    private static final MethodHandle H_VIBRATIONAL_GAMMA_F32 = NativeLibrary.bindCompute("rm_comp_vibrational_gamma_f32", true, 3, false);
    /**
     * Computes vibrational gamma in float precision. See the double form for the units.
     * @param gamma input value, as in the double form
     * @param thetaV input value, as in the double form
     * @param temperature input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float vibrationalGamma(float gamma, float thetaV, float temperature) {
        return compute(H_VIBRATIONAL_GAMMA_F32, true, gamma, thetaV, temperature).floatValue();
    }
    private static final MethodHandle H_VIBRATIONAL_ISENTROPIC_MACH = NativeLibrary.bindCompute("rm_comp_vibrational_isentropic_mach", false, 4, false);
    /**
     * Computes vibrational isentropic mach in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param thetaV vibrational temperature (K)
     * @param totalTemperature total temperature (K)
     * @param temperature static temperature (K)
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double vibrationalIsentropicMach(double gamma, double thetaV, double totalTemperature, double temperature) {
        return compute(H_VIBRATIONAL_ISENTROPIC_MACH, false, gamma, thetaV, totalTemperature, temperature).doubleValue();
    }
    private static final MethodHandle H_VIBRATIONAL_ISENTROPIC_MACH_F32 = NativeLibrary.bindCompute("rm_comp_vibrational_isentropic_mach_f32", true, 4, false);
    /**
     * Computes vibrational isentropic mach in float precision. See the double form for the units.
     * @param gamma input value, as in the double form
     * @param thetaV input value, as in the double form
     * @param totalTemperature input value, as in the double form
     * @param temperature input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float vibrationalIsentropicMach(float gamma, float thetaV, float totalTemperature, float temperature) {
        return compute(H_VIBRATIONAL_ISENTROPIC_MACH_F32, true, gamma, thetaV, totalTemperature, temperature).floatValue();
    }
    private static final MethodHandle H_VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_vibrational_isentropic_pressure_ratio", false, 4, false);
    /**
     * Computes vibrational isentropic pressure ratio in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param thetaV vibrational temperature (K)
     * @param totalTemperature total temperature (K)
     * @param temperature static temperature (K)
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double vibrationalIsentropicPressureRatio(double gamma, double thetaV, double totalTemperature, double temperature) {
        return compute(H_VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO, false, gamma, thetaV, totalTemperature, temperature).doubleValue();
    }
    private static final MethodHandle H_VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_vibrational_isentropic_pressure_ratio_f32", true, 4, false);
    /**
     * Computes vibrational isentropic pressure ratio in float precision. See the double form for the units.
     * @param gamma input value, as in the double form
     * @param thetaV input value, as in the double form
     * @param totalTemperature input value, as in the double form
     * @param temperature input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float vibrationalIsentropicPressureRatio(float gamma, float thetaV, float totalTemperature, float temperature) {
        return compute(H_VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO_F32, true, gamma, thetaV, totalTemperature, temperature).floatValue();
    }
    private static final MethodHandle H_VIBRATIONAL_NORMAL_SHOCK = NativeLibrary.bindCompute("rm_comp_vibrational_normal_shock", false, 4, false);
    /**
     * Computes vibrational normal shock in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param thetaV vibrational temperature (K)
     * @param mach Mach number (no unit)
     * @param temperature static temperature (K)
     * @return 3 numbers in this order: pressure ratio, density ratio, temperature ratio
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double[] vibrationalNormalShock(double gamma, double thetaV, double mach, double temperature) {
        return computeMany(H_VIBRATIONAL_NORMAL_SHOCK, 3, gamma, thetaV, mach, temperature);
    }
    private static final MethodHandle H_VIBRATIONAL_NORMAL_SHOCK_F32 = NativeLibrary.bindCompute("rm_comp_vibrational_normal_shock_f32", true, 4, false);
    /**
     * Computes vibrational normal shock in float precision. See the double form for the units.
     * @param gamma input value, as in the double form
     * @param thetaV input value, as in the double form
     * @param mach input value, as in the double form
     * @param temperature input value, as in the double form
     * @return computed values
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float[] vibrationalNormalShock(float gamma, float thetaV, float mach, float temperature) {
        return computeMany32(H_VIBRATIONAL_NORMAL_SHOCK_F32, 3, gamma, thetaV, mach, temperature);
    }
    private static final MethodHandle H_ISOTHERMAL_CHOKE_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_isothermal_choke_pressure_ratio", false, 1, false);
    /**
     * Computes isothermal choke pressure ratio in double precision.
     * @param loss friction loss f L / D (no unit)
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isothermalChokePressureRatio(double loss) {
        return compute(H_ISOTHERMAL_CHOKE_PRESSURE_RATIO, false, loss).doubleValue();
    }
    private static final MethodHandle H_ISOTHERMAL_CHOKE_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_isothermal_choke_pressure_ratio_f32", true, 1, false);
    /**
     * Computes isothermal choke pressure ratio in float precision. See the double form for the units.
     * @param loss input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isothermalChokePressureRatio(float loss) {
        return compute(H_ISOTHERMAL_CHOKE_PRESSURE_RATIO_F32, true, loss).floatValue();
    }
    private static final MethodHandle H_ISOTHERMAL_MASS_FLUX = NativeLibrary.bindCompute("rm_comp_isothermal_mass_flux", false, 7, false);
    /**
     * Computes isothermal mass flux in double precision.
     * @param p1 inlet pressure (Pa)
     * @param p2 outlet pressure (Pa)
     * @param temperature static temperature (K)
     * @param gasConstant gas constant (J/(kg K))
     * @param frictionFactor Darcy friction factor (no unit)
     * @param length pipe length (m)
     * @param diameter pipe inner diameter (m)
     * @return 3 numbers in this order: mass flux (kg/(m^2 s)), outlet pressure (Pa), choked (1.0 or 0.0)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double[] isothermalMassFlux(double p1, double p2, double temperature, double gasConstant, double frictionFactor, double length, double diameter) {
        return computeMany(H_ISOTHERMAL_MASS_FLUX, 3, p1, p2, temperature, gasConstant, frictionFactor, length, diameter);
    }
    private static final MethodHandle H_ISOTHERMAL_MASS_FLUX_F32 = NativeLibrary.bindCompute("rm_comp_isothermal_mass_flux_f32", true, 7, false);
    /**
     * Computes isothermal mass flux in float precision. See the double form for the units.
     * @param p1 input value, as in the double form
     * @param p2 input value, as in the double form
     * @param temperature input value, as in the double form
     * @param gasConstant input value, as in the double form
     * @param frictionFactor input value, as in the double form
     * @param length input value, as in the double form
     * @param diameter input value, as in the double form
     * @return computed values
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float[] isothermalMassFlux(float p1, float p2, float temperature, float gasConstant, float frictionFactor, float length, float diameter) {
        return computeMany32(H_ISOTHERMAL_MASS_FLUX_F32, 3, p1, p2, temperature, gasConstant, frictionFactor, length, diameter);
    }
    private static final MethodHandle H_ISOTHERMAL_OUTLET_PRESSURE = NativeLibrary.bindCompute("rm_comp_isothermal_outlet_pressure", false, 7, false);
    /**
     * Computes isothermal outlet pressure in double precision.
     * @param p1 inlet pressure (Pa)
     * @param massFlux mass flux (kg/(m^2 s))
     * @param temperature static temperature (K)
     * @param gasConstant gas constant (J/(kg K))
     * @param frictionFactor Darcy friction factor (no unit)
     * @param length pipe length (m)
     * @param diameter pipe inner diameter (m)
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isothermalOutletPressure(double p1, double massFlux, double temperature, double gasConstant, double frictionFactor, double length, double diameter) {
        return compute(H_ISOTHERMAL_OUTLET_PRESSURE, false, p1, massFlux, temperature, gasConstant, frictionFactor, length, diameter).doubleValue();
    }
    private static final MethodHandle H_ISOTHERMAL_OUTLET_PRESSURE_F32 = NativeLibrary.bindCompute("rm_comp_isothermal_outlet_pressure_f32", true, 7, false);
    /**
     * Computes isothermal outlet pressure in float precision. See the double form for the units.
     * @param p1 input value, as in the double form
     * @param massFlux input value, as in the double form
     * @param temperature input value, as in the double form
     * @param gasConstant input value, as in the double form
     * @param frictionFactor input value, as in the double form
     * @param length input value, as in the double form
     * @param diameter input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isothermalOutletPressure(float p1, float massFlux, float temperature, float gasConstant, float frictionFactor, float length, float diameter) {
        return compute(H_ISOTHERMAL_OUTLET_PRESSURE_F32, true, p1, massFlux, temperature, gasConstant, frictionFactor, length, diameter).floatValue();
    }
    private static final MethodHandle H_ISOTHERMAL_INLET_PRESSURE = NativeLibrary.bindCompute("rm_comp_isothermal_inlet_pressure", false, 7, false);
    /**
     * Computes isothermal inlet pressure in double precision.
     * @param p2 outlet pressure (Pa)
     * @param massFlux mass flux (kg/(m^2 s))
     * @param temperature static temperature (K)
     * @param gasConstant gas constant (J/(kg K))
     * @param frictionFactor Darcy friction factor (no unit)
     * @param length pipe length (m)
     * @param diameter pipe inner diameter (m)
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isothermalInletPressure(double p2, double massFlux, double temperature, double gasConstant, double frictionFactor, double length, double diameter) {
        return compute(H_ISOTHERMAL_INLET_PRESSURE, false, p2, massFlux, temperature, gasConstant, frictionFactor, length, diameter).doubleValue();
    }
    private static final MethodHandle H_ISOTHERMAL_INLET_PRESSURE_F32 = NativeLibrary.bindCompute("rm_comp_isothermal_inlet_pressure_f32", true, 7, false);
    /**
     * Computes isothermal inlet pressure in float precision. See the double form for the units.
     * @param p2 input value, as in the double form
     * @param massFlux input value, as in the double form
     * @param temperature input value, as in the double form
     * @param gasConstant input value, as in the double form
     * @param frictionFactor input value, as in the double form
     * @param length input value, as in the double form
     * @param diameter input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isothermalInletPressure(float p2, float massFlux, float temperature, float gasConstant, float frictionFactor, float length, float diameter) {
        return compute(H_ISOTHERMAL_INLET_PRESSURE_F32, true, p2, massFlux, temperature, gasConstant, frictionFactor, length, diameter).floatValue();
    }
    private static final MethodHandle H_ADIABATIC_MASS_FLUX = NativeLibrary.bindCompute("rm_comp_adiabatic_mass_flux", false, 6, false);
    /**
     * Computes adiabatic mass flux in double precision.
     * @param gamma ratio of specific heats, finite and greater than one (no unit)
     * @param p1 inlet pressure (Pa)
     * @param t1 inlet temperature (K)
     * @param p2 outlet pressure (Pa)
     * @param gasConstant gas constant (J/(kg K))
     * @param loss friction loss f L / D (no unit)
     * @return 6 numbers in this order: mass flux (kg/(m^2 s)), Mach 1, Mach 2, outlet temperature (K), outlet pressure (Pa), choked (1.0 or 0.0)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double[] adiabaticMassFlux(double gamma, double p1, double t1, double p2, double gasConstant, double loss) {
        return computeMany(H_ADIABATIC_MASS_FLUX, 6, gamma, p1, t1, p2, gasConstant, loss);
    }
    private static final MethodHandle H_ADIABATIC_MASS_FLUX_F32 = NativeLibrary.bindCompute("rm_comp_adiabatic_mass_flux_f32", true, 6, false);
    /**
     * Computes adiabatic mass flux in float precision. See the double form for the units.
     * @param gamma input value, as in the double form
     * @param p1 input value, as in the double form
     * @param t1 input value, as in the double form
     * @param p2 input value, as in the double form
     * @param gasConstant input value, as in the double form
     * @param loss input value, as in the double form
     * @return computed values
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float[] adiabaticMassFlux(float gamma, float p1, float t1, float p2, float gasConstant, float loss) {
        return computeMany32(H_ADIABATIC_MASS_FLUX_F32, 6, gamma, p1, t1, p2, gasConstant, loss);
    }
    private static final MethodHandle H_VOLUMETRIC_FLOW_AT_REFERENCE = NativeLibrary.bindCompute("rm_comp_volumetric_flow_at_reference", false, 4, false);
    /**
     * Computes volumetric flow at reference in double precision.
     * @param massFlow mass flow (kg/s)
     * @param gasConstant gas constant (J/(kg K))
     * @param referencePressure reference pressure (Pa)
     * @param referenceTemperature reference temperature (K)
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double volumetricFlowAtReference(double massFlow, double gasConstant, double referencePressure, double referenceTemperature) {
        return compute(H_VOLUMETRIC_FLOW_AT_REFERENCE, false, massFlow, gasConstant, referencePressure, referenceTemperature).doubleValue();
    }
    private static final MethodHandle H_VOLUMETRIC_FLOW_AT_REFERENCE_F32 = NativeLibrary.bindCompute("rm_comp_volumetric_flow_at_reference_f32", true, 4, false);
    /**
     * Computes volumetric flow at reference in float precision. See the double form for the units.
     * @param massFlow input value, as in the double form
     * @param gasConstant input value, as in the double form
     * @param referencePressure input value, as in the double form
     * @param referenceTemperature input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float volumetricFlowAtReference(float massFlow, float gasConstant, float referencePressure, float referenceTemperature) {
        return compute(H_VOLUMETRIC_FLOW_AT_REFERENCE_F32, true, massFlow, gasConstant, referencePressure, referenceTemperature).floatValue();
    }
    // BEGIN GENERATED UNCERTAIN (tools/capi/gen_java_uncertain.py; do not edit by hand)

    private static FluidCompressibleException bad(int status, String field, String reason) {
        return new FluidCompressibleException(status, field, reason);
    }

    private static Uncertain[] propagateRecord(MethodHandle handle, String[] outputs, String[] inputs,
            double[] values, double[] stdDevs, double[][] correlation, boolean branch, int code) {
        int n = inputs.length;
        int k = outputs.length;
        if (values == null || stdDevs == null) {
            throw bad(4, values == null ? "values" : "std_devs", "the array is null");
        }
        if (values.length != n) {
            throw bad(1, "values", "expected " + n + " values, found " + values.length);
        }
        if (stdDevs.length != n) {
            throw bad(1, "std_devs", "expected " + n + " standard deviations, found " + stdDevs.length);
        }
        double[] flat = null;
        if (correlation != null) {
            flat = new double[n * n];
            if (correlation.length != n) {
                throw bad(8, "correlation", "expected " + n + " rows, found " + correlation.length);
            }
            for (int i = 0; i < n; i++) {
                if (correlation[i] == null || correlation[i].length != n) {
                    throw bad(8, "correlation", "row " + i + " must have " + n + " numbers");
                }
                System.arraycopy(correlation[i], 0, flat, i * n, n);
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, values);
            MemorySegment s = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDevs);
            MemorySegment r = flat == null ? MemorySegment.NULL
                    : arena.allocateFrom(ValueLayout.JAVA_DOUBLE, flat);
            MemorySegment out = arena.allocate(24L * k, 8);
            MemorySegment grad = arena.allocate(8L * k * n, 8);
            MemorySegment cov = arena.allocate(8L * k * k, 8);
            MemorySegment detail = arena.allocate(208, 8);
            List<Object> args = new ArrayList<>(List.of(v, s, r));
            if (branch) args.add(code);
            args.add(out);
            args.add(grad);
            args.add(cov);
            args.add(detail);
            int status = (int) NativeLibrary.invoke(handle, args.toArray());
            if (status != 0) throw new FluidCompressibleException(status, detail);
            double[] g = grad.toArray(ValueLayout.JAVA_DOUBLE);
            Uncertain[] result = new Uncertain[k];
            for (int a = 0; a < k; a++) {
                long base = 24L * a;
                result[a] = UncertainSupport.decode(outputs[a],
                        out.get(ValueLayout.JAVA_DOUBLE, base), out.get(ValueLayout.JAVA_DOUBLE, base + 8),
                        out.get(ValueLayout.JAVA_INT, base + 16), inputs,
                        java.util.Arrays.copyOfRange(g, a * n, (a + 1) * n));
            }
            return result;
        }
    }

    private static Uncertain propagate(MethodHandle handle, String output, String[] inputs,
            double[] values, double[] stdDevs, double[][] correlation, boolean branch, int code) {
        int n = inputs.length;
        if (values == null || stdDevs == null) {
            throw bad(4, values == null ? "values" : "std_devs", "the array is null");
        }
        if (values.length != n) {
            throw bad(1, "values", "expected " + n + " values, found " + values.length);
        }
        if (stdDevs.length != n) {
            throw bad(1, "std_devs", "expected " + n + " standard deviations, found " + stdDevs.length);
        }
        double[] flat = null;
        if (correlation != null) {
            flat = new double[n * n];
            if (correlation.length != n) {
                throw bad(8, "correlation", "expected " + n + " rows, found " + correlation.length);
            }
            for (int i = 0; i < n; i++) {
                if (correlation[i] == null || correlation[i].length != n) {
                    throw bad(8, "correlation", "row " + i + " must have " + n + " numbers");
                }
                System.arraycopy(correlation[i], 0, flat, i * n, n);
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, values);
            MemorySegment s = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDevs);
            MemorySegment r = flat == null ? MemorySegment.NULL
                    : arena.allocateFrom(ValueLayout.JAVA_DOUBLE, flat);
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment grad = arena.allocate(8L * n, 8);
            MemorySegment detail = arena.allocate(208, 8);
            List<Object> args = new ArrayList<>(List.of(v, s, r));
            if (branch) args.add(code);
            args.add(out);
            args.add(grad);
            args.add(detail);
            int status = (int) NativeLibrary.invoke(handle, args.toArray());
            if (status != 0) throw new FluidCompressibleException(status, detail);
            Uncertain result = UncertainSupport.decode(output,
                    out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8),
                    out.get(ValueLayout.JAVA_INT, 16), inputs, grad.toArray(ValueLayout.JAVA_DOUBLE));
            if (!result.isAvailable()) throw bad(9, output, result.reason());
            return result;
        }
    }

    private static final MethodHandle HP_ISENTROPIC_TEMPERATURE_RATIO = NativeLibrary.bindPropagate("rm_comp_isentropic_temperature_ratio_propagate", false);
    private static final String[] HP_ISENTROPIC_TEMPERATURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes isentropicTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain isentropicTemperatureRatio(Measured gamma, Measured mach) {
        return isentropicTemperatureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes isentropicTemperatureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain isentropicTemperatureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_ISENTROPIC_TEMPERATURE_RATIO, "isentropicTemperatureRatio", HP_ISENTROPIC_TEMPERATURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_ISENTROPIC_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_isentropic_pressure_ratio_propagate", false);
    private static final String[] HP_ISENTROPIC_PRESSURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes isentropicPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain isentropicPressureRatio(Measured gamma, Measured mach) {
        return isentropicPressureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes isentropicPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain isentropicPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_ISENTROPIC_PRESSURE_RATIO, "isentropicPressureRatio", HP_ISENTROPIC_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_ISENTROPIC_DENSITY_RATIO = NativeLibrary.bindPropagate("rm_comp_isentropic_density_ratio_propagate", false);
    private static final String[] HP_ISENTROPIC_DENSITY_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes isentropicDensityRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain isentropicDensityRatio(Measured gamma, Measured mach) {
        return isentropicDensityRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes isentropicDensityRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain isentropicDensityRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_ISENTROPIC_DENSITY_RATIO, "isentropicDensityRatio", HP_ISENTROPIC_DENSITY_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_ISENTROPIC_AREA_RATIO = NativeLibrary.bindPropagate("rm_comp_isentropic_area_ratio_propagate", false);
    private static final String[] HP_ISENTROPIC_AREA_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes isentropicAreaRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain isentropicAreaRatio(Measured gamma, Measured mach) {
        return isentropicAreaRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes isentropicAreaRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain isentropicAreaRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_ISENTROPIC_AREA_RATIO, "isentropicAreaRatio", HP_ISENTROPIC_AREA_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO = NativeLibrary.bindPropagate("rm_comp_isentropic_mach_from_temperature_ratio_propagate", false);
    private static final String[] HP_ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes isentropicMachFromTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain isentropicMachFromTemperatureRatio(Measured gamma, Measured ratio) {
        return isentropicMachFromTemperatureRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null);
    }

    /**
     * Computes isentropicMachFromTemperatureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain isentropicMachFromTemperatureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO, "isentropicMachFromTemperatureRatio", HP_ISENTROPIC_MACH_FROM_TEMPERATURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_ISENTROPIC_MACH_FROM_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_isentropic_mach_from_pressure_ratio_propagate", false);
    private static final String[] HP_ISENTROPIC_MACH_FROM_PRESSURE_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes isentropicMachFromPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain isentropicMachFromPressureRatio(Measured gamma, Measured ratio) {
        return isentropicMachFromPressureRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null);
    }

    /**
     * Computes isentropicMachFromPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain isentropicMachFromPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_ISENTROPIC_MACH_FROM_PRESSURE_RATIO, "isentropicMachFromPressureRatio", HP_ISENTROPIC_MACH_FROM_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_ISENTROPIC_MACH_FROM_DENSITY_RATIO = NativeLibrary.bindPropagate("rm_comp_isentropic_mach_from_density_ratio_propagate", false);
    private static final String[] HP_ISENTROPIC_MACH_FROM_DENSITY_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes isentropicMachFromDensityRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain isentropicMachFromDensityRatio(Measured gamma, Measured ratio) {
        return isentropicMachFromDensityRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null);
    }

    /**
     * Computes isentropicMachFromDensityRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain isentropicMachFromDensityRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_ISENTROPIC_MACH_FROM_DENSITY_RATIO, "isentropicMachFromDensityRatio", HP_ISENTROPIC_MACH_FROM_DENSITY_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_ISENTROPIC_MACH_FROM_AREA_RATIO = NativeLibrary.bindPropagate("rm_comp_isentropic_mach_from_area_ratio_propagate", true);
    private static final String[] HP_ISENTROPIC_MACH_FROM_AREA_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes isentropicMachFromAreaRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @param regime explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain isentropicMachFromAreaRatio(Measured gamma, Measured ratio, int regime) {
        return isentropicMachFromAreaRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null, regime);
    }

    /**
     * Computes isentropicMachFromAreaRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @param regime explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain isentropicMachFromAreaRatioPropagate(double[] values, double[] stdDevs, double[][] correlation, int regime) {
        return propagate(HP_ISENTROPIC_MACH_FROM_AREA_RATIO, "isentropicMachFromAreaRatio", HP_ISENTROPIC_MACH_FROM_AREA_RATIO_INPUTS, values, stdDevs, correlation, true, regime);
    }

    private static final MethodHandle HP_NORMAL_SHOCK_MACH = NativeLibrary.bindPropagate("rm_comp_normal_shock_mach_propagate", false);
    private static final String[] HP_NORMAL_SHOCK_MACH_INPUTS = {"gamma", "mach"};

    /**
     * Computes normalShockMach from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain normalShockMach(Measured gamma, Measured mach) {
        return normalShockMachPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes normalShockMach from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain normalShockMachPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_NORMAL_SHOCK_MACH, "normalShockMach", HP_NORMAL_SHOCK_MACH_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_NORMAL_SHOCK_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_normal_shock_pressure_ratio_propagate", false);
    private static final String[] HP_NORMAL_SHOCK_PRESSURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes normalShockPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain normalShockPressureRatio(Measured gamma, Measured mach) {
        return normalShockPressureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes normalShockPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain normalShockPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_NORMAL_SHOCK_PRESSURE_RATIO, "normalShockPressureRatio", HP_NORMAL_SHOCK_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_NORMAL_SHOCK_DENSITY_RATIO = NativeLibrary.bindPropagate("rm_comp_normal_shock_density_ratio_propagate", false);
    private static final String[] HP_NORMAL_SHOCK_DENSITY_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes normalShockDensityRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain normalShockDensityRatio(Measured gamma, Measured mach) {
        return normalShockDensityRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes normalShockDensityRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain normalShockDensityRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_NORMAL_SHOCK_DENSITY_RATIO, "normalShockDensityRatio", HP_NORMAL_SHOCK_DENSITY_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_NORMAL_SHOCK_TEMPERATURE_RATIO = NativeLibrary.bindPropagate("rm_comp_normal_shock_temperature_ratio_propagate", false);
    private static final String[] HP_NORMAL_SHOCK_TEMPERATURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes normalShockTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain normalShockTemperatureRatio(Measured gamma, Measured mach) {
        return normalShockTemperatureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes normalShockTemperatureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain normalShockTemperatureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_NORMAL_SHOCK_TEMPERATURE_RATIO, "normalShockTemperatureRatio", HP_NORMAL_SHOCK_TEMPERATURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_NORMAL_SHOCK_TOTAL_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_normal_shock_total_pressure_ratio_propagate", false);
    private static final String[] HP_NORMAL_SHOCK_TOTAL_PRESSURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes normalShockTotalPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain normalShockTotalPressureRatio(Measured gamma, Measured mach) {
        return normalShockTotalPressureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes normalShockTotalPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain normalShockTotalPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_NORMAL_SHOCK_TOTAL_PRESSURE_RATIO, "normalShockTotalPressureRatio", HP_NORMAL_SHOCK_TOTAL_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_NORMAL_SHOCK_PITOT_RATIO = NativeLibrary.bindPropagate("rm_comp_normal_shock_pitot_ratio_propagate", false);
    private static final String[] HP_NORMAL_SHOCK_PITOT_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes normalShockPitotRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain normalShockPitotRatio(Measured gamma, Measured mach) {
        return normalShockPitotRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes normalShockPitotRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain normalShockPitotRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_NORMAL_SHOCK_PITOT_RATIO, "normalShockPitotRatio", HP_NORMAL_SHOCK_PITOT_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_OBLIQUE_SHOCK_DEFLECTION = NativeLibrary.bindPropagate("rm_comp_oblique_shock_deflection_propagate", false);
    private static final String[] HP_OBLIQUE_SHOCK_DEFLECTION_INPUTS = {"gamma", "mach", "beta"};

    /**
     * Computes obliqueShockDeflection from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @param beta measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain obliqueShockDeflection(Measured gamma, Measured mach, Measured beta) {
        return obliqueShockDeflectionPropagate(new double[] {gamma.value(), mach.value(), beta.value()}, new double[] {gamma.stdDev(), mach.stdDev(), beta.stdDev()}, null);
    }

    /**
     * Computes obliqueShockDeflection from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain obliqueShockDeflectionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_OBLIQUE_SHOCK_DEFLECTION, "obliqueShockDeflection", HP_OBLIQUE_SHOCK_DEFLECTION_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_OBLIQUE_SHOCK_DOWNSTREAM_MACH = NativeLibrary.bindPropagate("rm_comp_oblique_shock_downstream_mach_propagate", false);
    private static final String[] HP_OBLIQUE_SHOCK_DOWNSTREAM_MACH_INPUTS = {"gamma", "mach", "beta"};

    /**
     * Computes obliqueShockDownstreamMach from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @param beta measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain obliqueShockDownstreamMach(Measured gamma, Measured mach, Measured beta) {
        return obliqueShockDownstreamMachPropagate(new double[] {gamma.value(), mach.value(), beta.value()}, new double[] {gamma.stdDev(), mach.stdDev(), beta.stdDev()}, null);
    }

    /**
     * Computes obliqueShockDownstreamMach from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain obliqueShockDownstreamMachPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_OBLIQUE_SHOCK_DOWNSTREAM_MACH, "obliqueShockDownstreamMach", HP_OBLIQUE_SHOCK_DOWNSTREAM_MACH_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_OBLIQUE_SHOCK_MAX_DEFLECTION = NativeLibrary.bindPropagate("rm_comp_oblique_shock_max_deflection_propagate", false);
    private static final String[] HP_OBLIQUE_SHOCK_MAX_DEFLECTION_INPUTS = {"gamma", "mach"};

    /**
     * Computes obliqueShockMaxDeflection from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain obliqueShockMaxDeflection(Measured gamma, Measured mach) {
        return obliqueShockMaxDeflectionPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes obliqueShockMaxDeflection from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain obliqueShockMaxDeflectionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_OBLIQUE_SHOCK_MAX_DEFLECTION, "obliqueShockMaxDeflection", HP_OBLIQUE_SHOCK_MAX_DEFLECTION_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE = NativeLibrary.bindPropagate("rm_comp_oblique_shock_max_deflection_wave_angle_propagate", false);
    private static final String[] HP_OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE_INPUTS = {"gamma", "mach"};

    /**
     * Computes obliqueShockMaxDeflectionWaveAngle from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain obliqueShockMaxDeflectionWaveAngle(Measured gamma, Measured mach) {
        return obliqueShockMaxDeflectionWaveAnglePropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes obliqueShockMaxDeflectionWaveAngle from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain obliqueShockMaxDeflectionWaveAnglePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE, "obliqueShockMaxDeflectionWaveAngle", HP_OBLIQUE_SHOCK_MAX_DEFLECTION_WAVE_ANGLE_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_OBLIQUE_SHOCK_SONIC_WAVE_ANGLE = NativeLibrary.bindPropagate("rm_comp_oblique_shock_sonic_wave_angle_propagate", false);
    private static final String[] HP_OBLIQUE_SHOCK_SONIC_WAVE_ANGLE_INPUTS = {"gamma", "mach"};

    /**
     * Computes obliqueShockSonicWaveAngle from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain obliqueShockSonicWaveAngle(Measured gamma, Measured mach) {
        return obliqueShockSonicWaveAnglePropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes obliqueShockSonicWaveAngle from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain obliqueShockSonicWaveAnglePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_OBLIQUE_SHOCK_SONIC_WAVE_ANGLE, "obliqueShockSonicWaveAngle", HP_OBLIQUE_SHOCK_SONIC_WAVE_ANGLE_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_OBLIQUE_SHOCK_SONIC_DEFLECTION = NativeLibrary.bindPropagate("rm_comp_oblique_shock_sonic_deflection_propagate", false);
    private static final String[] HP_OBLIQUE_SHOCK_SONIC_DEFLECTION_INPUTS = {"gamma", "mach"};

    /**
     * Computes obliqueShockSonicDeflection from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain obliqueShockSonicDeflection(Measured gamma, Measured mach) {
        return obliqueShockSonicDeflectionPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes obliqueShockSonicDeflection from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain obliqueShockSonicDeflectionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_OBLIQUE_SHOCK_SONIC_DEFLECTION, "obliqueShockSonicDeflection", HP_OBLIQUE_SHOCK_SONIC_DEFLECTION_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_PRANDTL_MEYER_ANGLE = NativeLibrary.bindPropagate("rm_comp_prandtl_meyer_angle_propagate", false);
    private static final String[] HP_PRANDTL_MEYER_ANGLE_INPUTS = {"gamma", "mach"};

    /**
     * Computes prandtlMeyerAngle from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain prandtlMeyerAngle(Measured gamma, Measured mach) {
        return prandtlMeyerAnglePropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes prandtlMeyerAngle from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain prandtlMeyerAnglePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_PRANDTL_MEYER_ANGLE, "prandtlMeyerAngle", HP_PRANDTL_MEYER_ANGLE_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_PRANDTL_MEYER_MAX_ANGLE = NativeLibrary.bindPropagate("rm_comp_prandtl_meyer_max_angle_propagate", false);
    private static final String[] HP_PRANDTL_MEYER_MAX_ANGLE_INPUTS = {"gamma"};

    /**
     * Computes prandtlMeyerMaxAngle from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain prandtlMeyerMaxAngle(Measured gamma) {
        return prandtlMeyerMaxAnglePropagate(new double[] {gamma.value()}, new double[] {gamma.stdDev()}, null);
    }

    /**
     * Computes prandtlMeyerMaxAngle from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain prandtlMeyerMaxAnglePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_PRANDTL_MEYER_MAX_ANGLE, "prandtlMeyerMaxAngle", HP_PRANDTL_MEYER_MAX_ANGLE_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_PRANDTL_MEYER_MACH = NativeLibrary.bindPropagate("rm_comp_prandtl_meyer_mach_propagate", false);
    private static final String[] HP_PRANDTL_MEYER_MACH_INPUTS = {"gamma", "nu"};

    /**
     * Computes prandtlMeyerMach from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param nu measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain prandtlMeyerMach(Measured gamma, Measured nu) {
        return prandtlMeyerMachPropagate(new double[] {gamma.value(), nu.value()}, new double[] {gamma.stdDev(), nu.stdDev()}, null);
    }

    /**
     * Computes prandtlMeyerMach from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain prandtlMeyerMachPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_PRANDTL_MEYER_MACH, "prandtlMeyerMach", HP_PRANDTL_MEYER_MACH_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_EXPANSION_FAN_MACH = NativeLibrary.bindPropagate("rm_comp_expansion_fan_mach_propagate", false);
    private static final String[] HP_EXPANSION_FAN_MACH_INPUTS = {"gamma", "mach", "turn"};

    /**
     * Computes expansionFanMach from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @param turn measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain expansionFanMach(Measured gamma, Measured mach, Measured turn) {
        return expansionFanMachPropagate(new double[] {gamma.value(), mach.value(), turn.value()}, new double[] {gamma.stdDev(), mach.stdDev(), turn.stdDev()}, null);
    }

    /**
     * Computes expansionFanMach from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain expansionFanMachPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_EXPANSION_FAN_MACH, "expansionFanMach", HP_EXPANSION_FAN_MACH_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_MACH_ANGLE = NativeLibrary.bindPropagate("rm_comp_mach_angle_propagate", false);
    private static final String[] HP_MACH_ANGLE_INPUTS = {"mach"};

    /**
     * Computes machAngle from measured inputs with native uncertainty propagation; independent inputs.
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain machAngle(Measured mach) {
        return machAnglePropagate(new double[] {mach.value()}, new double[] {mach.stdDev()}, null);
    }

    /**
     * Computes machAngle from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain machAnglePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_MACH_ANGLE, "machAngle", HP_MACH_ANGLE_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_FANNO_TEMPERATURE_RATIO = NativeLibrary.bindPropagate("rm_comp_fanno_temperature_ratio_propagate", false);
    private static final String[] HP_FANNO_TEMPERATURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes fannoTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain fannoTemperatureRatio(Measured gamma, Measured mach) {
        return fannoTemperatureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes fannoTemperatureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain fannoTemperatureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_FANNO_TEMPERATURE_RATIO, "fannoTemperatureRatio", HP_FANNO_TEMPERATURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_FANNO_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_fanno_pressure_ratio_propagate", false);
    private static final String[] HP_FANNO_PRESSURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes fannoPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain fannoPressureRatio(Measured gamma, Measured mach) {
        return fannoPressureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes fannoPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain fannoPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_FANNO_PRESSURE_RATIO, "fannoPressureRatio", HP_FANNO_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_FANNO_DENSITY_RATIO = NativeLibrary.bindPropagate("rm_comp_fanno_density_ratio_propagate", false);
    private static final String[] HP_FANNO_DENSITY_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes fannoDensityRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain fannoDensityRatio(Measured gamma, Measured mach) {
        return fannoDensityRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes fannoDensityRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain fannoDensityRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_FANNO_DENSITY_RATIO, "fannoDensityRatio", HP_FANNO_DENSITY_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_FANNO_VELOCITY_RATIO = NativeLibrary.bindPropagate("rm_comp_fanno_velocity_ratio_propagate", false);
    private static final String[] HP_FANNO_VELOCITY_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes fannoVelocityRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain fannoVelocityRatio(Measured gamma, Measured mach) {
        return fannoVelocityRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes fannoVelocityRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain fannoVelocityRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_FANNO_VELOCITY_RATIO, "fannoVelocityRatio", HP_FANNO_VELOCITY_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_FANNO_TOTAL_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_fanno_total_pressure_ratio_propagate", false);
    private static final String[] HP_FANNO_TOTAL_PRESSURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes fannoTotalPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain fannoTotalPressureRatio(Measured gamma, Measured mach) {
        return fannoTotalPressureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes fannoTotalPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain fannoTotalPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_FANNO_TOTAL_PRESSURE_RATIO, "fannoTotalPressureRatio", HP_FANNO_TOTAL_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_FANNO_FRICTION_PARAMETER = NativeLibrary.bindPropagate("rm_comp_fanno_friction_parameter_propagate", false);
    private static final String[] HP_FANNO_FRICTION_PARAMETER_INPUTS = {"gamma", "mach"};

    /**
     * Computes fannoFrictionParameter from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain fannoFrictionParameter(Measured gamma, Measured mach) {
        return fannoFrictionParameterPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes fannoFrictionParameter from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain fannoFrictionParameterPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_FANNO_FRICTION_PARAMETER, "fannoFrictionParameter", HP_FANNO_FRICTION_PARAMETER_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_RAYLEIGH_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_rayleigh_pressure_ratio_propagate", false);
    private static final String[] HP_RAYLEIGH_PRESSURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes rayleighPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain rayleighPressureRatio(Measured gamma, Measured mach) {
        return rayleighPressureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes rayleighPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain rayleighPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_RAYLEIGH_PRESSURE_RATIO, "rayleighPressureRatio", HP_RAYLEIGH_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_RAYLEIGH_TEMPERATURE_RATIO = NativeLibrary.bindPropagate("rm_comp_rayleigh_temperature_ratio_propagate", false);
    private static final String[] HP_RAYLEIGH_TEMPERATURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes rayleighTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain rayleighTemperatureRatio(Measured gamma, Measured mach) {
        return rayleighTemperatureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes rayleighTemperatureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain rayleighTemperatureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_RAYLEIGH_TEMPERATURE_RATIO, "rayleighTemperatureRatio", HP_RAYLEIGH_TEMPERATURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_RAYLEIGH_DENSITY_RATIO = NativeLibrary.bindPropagate("rm_comp_rayleigh_density_ratio_propagate", false);
    private static final String[] HP_RAYLEIGH_DENSITY_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes rayleighDensityRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain rayleighDensityRatio(Measured gamma, Measured mach) {
        return rayleighDensityRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes rayleighDensityRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain rayleighDensityRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_RAYLEIGH_DENSITY_RATIO, "rayleighDensityRatio", HP_RAYLEIGH_DENSITY_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_RAYLEIGH_VELOCITY_RATIO = NativeLibrary.bindPropagate("rm_comp_rayleigh_velocity_ratio_propagate", false);
    private static final String[] HP_RAYLEIGH_VELOCITY_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes rayleighVelocityRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain rayleighVelocityRatio(Measured gamma, Measured mach) {
        return rayleighVelocityRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes rayleighVelocityRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain rayleighVelocityRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_RAYLEIGH_VELOCITY_RATIO, "rayleighVelocityRatio", HP_RAYLEIGH_VELOCITY_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_RAYLEIGH_TOTAL_TEMPERATURE_RATIO = NativeLibrary.bindPropagate("rm_comp_rayleigh_total_temperature_ratio_propagate", false);
    private static final String[] HP_RAYLEIGH_TOTAL_TEMPERATURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes rayleighTotalTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain rayleighTotalTemperatureRatio(Measured gamma, Measured mach) {
        return rayleighTotalTemperatureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes rayleighTotalTemperatureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain rayleighTotalTemperatureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_RAYLEIGH_TOTAL_TEMPERATURE_RATIO, "rayleighTotalTemperatureRatio", HP_RAYLEIGH_TOTAL_TEMPERATURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_RAYLEIGH_TOTAL_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_rayleigh_total_pressure_ratio_propagate", false);
    private static final String[] HP_RAYLEIGH_TOTAL_PRESSURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes rayleighTotalPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain rayleighTotalPressureRatio(Measured gamma, Measured mach) {
        return rayleighTotalPressureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes rayleighTotalPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain rayleighTotalPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_RAYLEIGH_TOTAL_PRESSURE_RATIO, "rayleighTotalPressureRatio", HP_RAYLEIGH_TOTAL_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_normal_shock_mach_from_pressure_ratio_propagate", false);
    private static final String[] HP_NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes normalShockMachFromPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain normalShockMachFromPressureRatio(Measured gamma, Measured ratio) {
        return normalShockMachFromPressureRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null);
    }

    /**
     * Computes normalShockMachFromPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain normalShockMachFromPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO, "normalShockMachFromPressureRatio", HP_NORMAL_SHOCK_MACH_FROM_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO = NativeLibrary.bindPropagate("rm_comp_normal_shock_mach_from_density_ratio_propagate", false);
    private static final String[] HP_NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes normalShockMachFromDensityRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain normalShockMachFromDensityRatio(Measured gamma, Measured ratio) {
        return normalShockMachFromDensityRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null);
    }

    /**
     * Computes normalShockMachFromDensityRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain normalShockMachFromDensityRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO, "normalShockMachFromDensityRatio", HP_NORMAL_SHOCK_MACH_FROM_DENSITY_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO = NativeLibrary.bindPropagate("rm_comp_normal_shock_mach_from_temperature_ratio_propagate", false);
    private static final String[] HP_NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes normalShockMachFromTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain normalShockMachFromTemperatureRatio(Measured gamma, Measured ratio) {
        return normalShockMachFromTemperatureRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null);
    }

    /**
     * Computes normalShockMachFromTemperatureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain normalShockMachFromTemperatureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO, "normalShockMachFromTemperatureRatio", HP_NORMAL_SHOCK_MACH_FROM_TEMPERATURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_normal_shock_mach_from_total_pressure_ratio_propagate", false);
    private static final String[] HP_NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes normalShockMachFromTotalPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain normalShockMachFromTotalPressureRatio(Measured gamma, Measured ratio) {
        return normalShockMachFromTotalPressureRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null);
    }

    /**
     * Computes normalShockMachFromTotalPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain normalShockMachFromTotalPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO, "normalShockMachFromTotalPressureRatio", HP_NORMAL_SHOCK_MACH_FROM_TOTAL_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH = NativeLibrary.bindPropagate("rm_comp_normal_shock_mach_from_downstream_mach_propagate", false);
    private static final String[] HP_NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH_INPUTS = {"gamma", "mach2"};

    /**
     * Computes normalShockMachFromDownstreamMach from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach2 measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain normalShockMachFromDownstreamMach(Measured gamma, Measured mach2) {
        return normalShockMachFromDownstreamMachPropagate(new double[] {gamma.value(), mach2.value()}, new double[] {gamma.stdDev(), mach2.stdDev()}, null);
    }

    /**
     * Computes normalShockMachFromDownstreamMach from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain normalShockMachFromDownstreamMachPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH, "normalShockMachFromDownstreamMach", HP_NORMAL_SHOCK_MACH_FROM_DOWNSTREAM_MACH_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_FANNO_MACH_FROM_TEMPERATURE_RATIO = NativeLibrary.bindPropagate("rm_comp_fanno_mach_from_temperature_ratio_propagate", false);
    private static final String[] HP_FANNO_MACH_FROM_TEMPERATURE_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes fannoMachFromTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain fannoMachFromTemperatureRatio(Measured gamma, Measured ratio) {
        return fannoMachFromTemperatureRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null);
    }

    /**
     * Computes fannoMachFromTemperatureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain fannoMachFromTemperatureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_FANNO_MACH_FROM_TEMPERATURE_RATIO, "fannoMachFromTemperatureRatio", HP_FANNO_MACH_FROM_TEMPERATURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_FANNO_MACH_FROM_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_fanno_mach_from_pressure_ratio_propagate", false);
    private static final String[] HP_FANNO_MACH_FROM_PRESSURE_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes fannoMachFromPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain fannoMachFromPressureRatio(Measured gamma, Measured ratio) {
        return fannoMachFromPressureRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null);
    }

    /**
     * Computes fannoMachFromPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain fannoMachFromPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_FANNO_MACH_FROM_PRESSURE_RATIO, "fannoMachFromPressureRatio", HP_FANNO_MACH_FROM_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_RAYLEIGH_MACH_FROM_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_rayleigh_mach_from_pressure_ratio_propagate", false);
    private static final String[] HP_RAYLEIGH_MACH_FROM_PRESSURE_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes rayleighMachFromPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain rayleighMachFromPressureRatio(Measured gamma, Measured ratio) {
        return rayleighMachFromPressureRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null);
    }

    /**
     * Computes rayleighMachFromPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain rayleighMachFromPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_RAYLEIGH_MACH_FROM_PRESSURE_RATIO, "rayleighMachFromPressureRatio", HP_RAYLEIGH_MACH_FROM_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_FANNO_MACH_FROM_FRICTION_PARAMETER = NativeLibrary.bindPropagate("rm_comp_fanno_mach_from_friction_parameter_propagate", true);
    private static final String[] HP_FANNO_MACH_FROM_FRICTION_PARAMETER_INPUTS = {"gamma", "value"};

    /**
     * Computes fannoMachFromFrictionParameter from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param value measured input, same position as in the plain call
     * @param regime explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain fannoMachFromFrictionParameter(Measured gamma, Measured value, int regime) {
        return fannoMachFromFrictionParameterPropagate(new double[] {gamma.value(), value.value()}, new double[] {gamma.stdDev(), value.stdDev()}, null, regime);
    }

    /**
     * Computes fannoMachFromFrictionParameter from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @param regime explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain fannoMachFromFrictionParameterPropagate(double[] values, double[] stdDevs, double[][] correlation, int regime) {
        return propagate(HP_FANNO_MACH_FROM_FRICTION_PARAMETER, "fannoMachFromFrictionParameter", HP_FANNO_MACH_FROM_FRICTION_PARAMETER_INPUTS, values, stdDevs, correlation, true, regime);
    }

    private static final MethodHandle HP_FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_fanno_mach_from_total_pressure_ratio_propagate", true);
    private static final String[] HP_FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes fannoMachFromTotalPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @param regime explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain fannoMachFromTotalPressureRatio(Measured gamma, Measured ratio, int regime) {
        return fannoMachFromTotalPressureRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null, regime);
    }

    /**
     * Computes fannoMachFromTotalPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @param regime explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain fannoMachFromTotalPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation, int regime) {
        return propagate(HP_FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO, "fannoMachFromTotalPressureRatio", HP_FANNO_MACH_FROM_TOTAL_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, true, regime);
    }

    private static final MethodHandle HP_RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO = NativeLibrary.bindPropagate("rm_comp_rayleigh_mach_from_total_temperature_ratio_propagate", true);
    private static final String[] HP_RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes rayleighMachFromTotalTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @param regime explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain rayleighMachFromTotalTemperatureRatio(Measured gamma, Measured ratio, int regime) {
        return rayleighMachFromTotalTemperatureRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null, regime);
    }

    /**
     * Computes rayleighMachFromTotalTemperatureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @param regime explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain rayleighMachFromTotalTemperatureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation, int regime) {
        return propagate(HP_RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO, "rayleighMachFromTotalTemperatureRatio", HP_RAYLEIGH_MACH_FROM_TOTAL_TEMPERATURE_RATIO_INPUTS, values, stdDevs, correlation, true, regime);
    }

    private static final MethodHandle HP_RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_rayleigh_mach_from_total_pressure_ratio_propagate", true);
    private static final String[] HP_RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO_INPUTS = {"gamma", "ratio"};

    /**
     * Computes rayleighMachFromTotalPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param ratio measured input, same position as in the plain call
     * @param regime explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain rayleighMachFromTotalPressureRatio(Measured gamma, Measured ratio, int regime) {
        return rayleighMachFromTotalPressureRatioPropagate(new double[] {gamma.value(), ratio.value()}, new double[] {gamma.stdDev(), ratio.stdDev()}, null, regime);
    }

    /**
     * Computes rayleighMachFromTotalPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @param regime explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain rayleighMachFromTotalPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation, int regime) {
        return propagate(HP_RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO, "rayleighMachFromTotalPressureRatio", HP_RAYLEIGH_MACH_FROM_TOTAL_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, true, regime);
    }

    private static final MethodHandle HP_OBLIQUE_SHOCK_WAVE_ANGLE = NativeLibrary.bindPropagate("rm_comp_oblique_shock_wave_angle_propagate", true);
    private static final String[] HP_OBLIQUE_SHOCK_WAVE_ANGLE_INPUTS = {"gamma", "mach", "theta"};

    /**
     * Computes obliqueShockWaveAngle from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @param theta measured input, same position as in the plain call
     * @param branch explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain obliqueShockWaveAngle(Measured gamma, Measured mach, Measured theta, int branch) {
        return obliqueShockWaveAnglePropagate(new double[] {gamma.value(), mach.value(), theta.value()}, new double[] {gamma.stdDev(), mach.stdDev(), theta.stdDev()}, null, branch);
    }

    /**
     * Computes obliqueShockWaveAngle from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @param branch explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain obliqueShockWaveAnglePropagate(double[] values, double[] stdDevs, double[][] correlation, int branch) {
        return propagate(HP_OBLIQUE_SHOCK_WAVE_ANGLE, "obliqueShockWaveAngle", HP_OBLIQUE_SHOCK_WAVE_ANGLE_INPUTS, values, stdDevs, correlation, true, branch);
    }

    private static final MethodHandle HP_CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL = NativeLibrary.bindPropagateRecord("rm_comp_conical_shock_flow_taylor_maccoll_propagate", false);
    private static final String[] HP_CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL_INPUTS = {"gamma", "mach", "beta"};
    private static final String[] HP_CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL_OUTPUTS = {"cone_angle", "surface_mach", "surface_pressure_ratio"};

    /**
     * Computes conicalShockFlowTaylorMaccoll from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @param beta measured input, same position as in the plain call
     * @return 3 values in the order of the plain result (cone_angle, surface_mach, surface_pressure_ratio), each with standard deviation, gradient and warnings
     * @throws FluidCompressibleException if the native call fails
     */
    public static Uncertain[] conicalShockFlowTaylorMaccoll(Measured gamma, Measured mach, Measured beta) {
        return conicalShockFlowTaylorMaccollPropagate(new double[] {gamma.value(), mach.value(), beta.value()}, new double[] {gamma.stdDev(), mach.stdDev(), beta.stdDev()}, null);
    }

    /**
     * Computes conicalShockFlowTaylorMaccoll from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return 3 values in the order of the plain result, each with standard deviation, gradient and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain[] conicalShockFlowTaylorMaccollPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagateRecord(HP_CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL, HP_CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL_OUTPUTS, HP_CONICAL_SHOCK_FLOW_TAYLOR_MACCOLL_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL = NativeLibrary.bindPropagate("rm_comp_conical_shock_max_cone_angle_taylor_maccoll_propagate", false);
    private static final String[] HP_CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL_INPUTS = {"gamma", "mach"};

    /**
     * Computes conicalShockMaxConeAngleTaylorMaccoll from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain conicalShockMaxConeAngleTaylorMaccoll(Measured gamma, Measured mach) {
        return conicalShockMaxConeAngleTaylorMaccollPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes conicalShockMaxConeAngleTaylorMaccoll from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain conicalShockMaxConeAngleTaylorMaccollPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL, "conicalShockMaxConeAngleTaylorMaccoll", HP_CONICAL_SHOCK_MAX_CONE_ANGLE_TAYLOR_MACCOLL_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL = NativeLibrary.bindPropagate("rm_comp_conical_shock_wave_angle_taylor_maccoll_propagate", true);
    private static final String[] HP_CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL_INPUTS = {"gamma", "mach", "theta"};

    /**
     * Computes conicalShockWaveAngleTaylorMaccoll from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @param theta measured input, same position as in the plain call
     * @param branch explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain conicalShockWaveAngleTaylorMaccoll(Measured gamma, Measured mach, Measured theta, int branch) {
        return conicalShockWaveAngleTaylorMaccollPropagate(new double[] {gamma.value(), mach.value(), theta.value()}, new double[] {gamma.stdDev(), mach.stdDev(), theta.stdDev()}, null, branch);
    }

    /**
     * Computes conicalShockWaveAngleTaylorMaccoll from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @param branch explicit branch or regime code, as in the plain call (never uncertain)
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain conicalShockWaveAngleTaylorMaccollPropagate(double[] values, double[] stdDevs, double[][] correlation, int branch) {
        return propagate(HP_CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL, "conicalShockWaveAngleTaylorMaccoll", HP_CONICAL_SHOCK_WAVE_ANGLE_TAYLOR_MACCOLL_INPUTS, values, stdDevs, correlation, true, branch);
    }

    private static final MethodHandle HP_SHOCK_POLAR_VELOCITY = NativeLibrary.bindPropagateRecord("rm_comp_shock_polar_velocity_propagate", false);
    private static final String[] HP_SHOCK_POLAR_VELOCITY_INPUTS = {"gamma", "mach", "beta"};
    private static final String[] HP_SHOCK_POLAR_VELOCITY_OUTPUTS = {"u", "v"};

    /**
     * Computes shockPolarVelocity from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @param beta measured input, same position as in the plain call
     * @return 2 values in the order of the plain result (u, v), each with standard deviation, gradient and warnings
     * @throws FluidCompressibleException if the native call fails
     */
    public static Uncertain[] shockPolarVelocity(Measured gamma, Measured mach, Measured beta) {
        return shockPolarVelocityPropagate(new double[] {gamma.value(), mach.value(), beta.value()}, new double[] {gamma.stdDev(), mach.stdDev(), beta.stdDev()}, null);
    }

    /**
     * Computes shockPolarVelocity from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return 2 values in the order of the plain result, each with standard deviation, gradient and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain[] shockPolarVelocityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagateRecord(HP_SHOCK_POLAR_VELOCITY, HP_SHOCK_POLAR_VELOCITY_OUTPUTS, HP_SHOCK_POLAR_VELOCITY_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_SHOCK_POLAR_PRESSURE = NativeLibrary.bindPropagateRecord("rm_comp_shock_polar_pressure_propagate", false);
    private static final String[] HP_SHOCK_POLAR_PRESSURE_INPUTS = {"gamma", "mach", "beta"};
    private static final String[] HP_SHOCK_POLAR_PRESSURE_OUTPUTS = {"deflection", "pressure_ratio"};

    /**
     * Computes shockPolarPressure from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @param beta measured input, same position as in the plain call
     * @return 2 values in the order of the plain result (deflection, pressure_ratio), each with standard deviation, gradient and warnings
     * @throws FluidCompressibleException if the native call fails
     */
    public static Uncertain[] shockPolarPressure(Measured gamma, Measured mach, Measured beta) {
        return shockPolarPressurePropagate(new double[] {gamma.value(), mach.value(), beta.value()}, new double[] {gamma.stdDev(), mach.stdDev(), beta.stdDev()}, null);
    }

    /**
     * Computes shockPolarPressure from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return 2 values in the order of the plain result, each with standard deviation, gradient and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain[] shockPolarPressurePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagateRecord(HP_SHOCK_POLAR_PRESSURE, HP_SHOCK_POLAR_PRESSURE_OUTPUTS, HP_SHOCK_POLAR_PRESSURE_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_OBLIQUE_SHOCK_REGULAR_REFLECTION = NativeLibrary.bindPropagateRecord("rm_comp_oblique_shock_regular_reflection_propagate", true);
    private static final String[] HP_OBLIQUE_SHOCK_REGULAR_REFLECTION_INPUTS = {"gamma", "mach", "beta"};
    private static final String[] HP_OBLIQUE_SHOCK_REGULAR_REFLECTION_OUTPUTS = {"deflection", "intermediate_mach", "reflected_wave_angle", "wall_angle", "downstream_mach", "pressure_ratio"};

    /**
     * Computes obliqueShockRegularReflection from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @param beta measured input, same position as in the plain call
     * @param branch explicit branch or regime code, as in the plain call (never uncertain)
     * @return 6 values in the order of the plain result (deflection, intermediate_mach, reflected_wave_angle, wall_angle, downstream_mach, pressure_ratio), each with standard deviation, gradient and warnings
     * @throws FluidCompressibleException if the native call fails
     */
    public static Uncertain[] obliqueShockRegularReflection(Measured gamma, Measured mach, Measured beta, int branch) {
        return obliqueShockRegularReflectionPropagate(new double[] {gamma.value(), mach.value(), beta.value()}, new double[] {gamma.stdDev(), mach.stdDev(), beta.stdDev()}, null, branch);
    }

    /**
     * Computes obliqueShockRegularReflection from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @param branch explicit branch or regime code, as in the plain call (never uncertain)
     * @return 6 values in the order of the plain result, each with standard deviation, gradient and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain[] obliqueShockRegularReflectionPropagate(double[] values, double[] stdDevs, double[][] correlation, int branch) {
        return propagateRecord(HP_OBLIQUE_SHOCK_REGULAR_REFLECTION, HP_OBLIQUE_SHOCK_REGULAR_REFLECTION_OUTPUTS, HP_OBLIQUE_SHOCK_REGULAR_REFLECTION_INPUTS, values, stdDevs, correlation, true, branch);
    }

    private static final MethodHandle HP_END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_end_wall_reflected_shock_pressure_ratio_propagate", false);
    private static final String[] HP_END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO_INPUTS = {"gamma", "mach"};

    /**
     * Computes endWallReflectedShockPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain endWallReflectedShockPressureRatio(Measured gamma, Measured mach) {
        return endWallReflectedShockPressureRatioPropagate(new double[] {gamma.value(), mach.value()}, new double[] {gamma.stdDev(), mach.stdDev()}, null);
    }

    /**
     * Computes endWallReflectedShockPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain endWallReflectedShockPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO, "endWallReflectedShockPressureRatio", HP_END_WALL_REFLECTED_SHOCK_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_VIBRATIONAL_GAMMA = NativeLibrary.bindPropagate("rm_comp_vibrational_gamma_propagate", false);
    private static final String[] HP_VIBRATIONAL_GAMMA_INPUTS = {"gamma", "theta_v", "temperature"};

    /**
     * Computes vibrationalGamma from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param theta_v measured input, same position as in the plain call
     * @param temperature measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain vibrationalGamma(Measured gamma, Measured theta_v, Measured temperature) {
        return vibrationalGammaPropagate(new double[] {gamma.value(), theta_v.value(), temperature.value()}, new double[] {gamma.stdDev(), theta_v.stdDev(), temperature.stdDev()}, null);
    }

    /**
     * Computes vibrationalGamma from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain vibrationalGammaPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_VIBRATIONAL_GAMMA, "vibrationalGamma", HP_VIBRATIONAL_GAMMA_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_VIBRATIONAL_ISENTROPIC_MACH = NativeLibrary.bindPropagate("rm_comp_vibrational_isentropic_mach_propagate", false);
    private static final String[] HP_VIBRATIONAL_ISENTROPIC_MACH_INPUTS = {"gamma", "theta_v", "total_temperature", "temperature"};

    /**
     * Computes vibrationalIsentropicMach from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param theta_v measured input, same position as in the plain call
     * @param total_temperature measured input, same position as in the plain call
     * @param temperature measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain vibrationalIsentropicMach(Measured gamma, Measured theta_v, Measured total_temperature, Measured temperature) {
        return vibrationalIsentropicMachPropagate(new double[] {gamma.value(), theta_v.value(), total_temperature.value(), temperature.value()}, new double[] {gamma.stdDev(), theta_v.stdDev(), total_temperature.stdDev(), temperature.stdDev()}, null);
    }

    /**
     * Computes vibrationalIsentropicMach from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain vibrationalIsentropicMachPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_VIBRATIONAL_ISENTROPIC_MACH, "vibrationalIsentropicMach", HP_VIBRATIONAL_ISENTROPIC_MACH_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO = NativeLibrary.bindPropagate("rm_comp_vibrational_isentropic_pressure_ratio_propagate", false);
    private static final String[] HP_VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO_INPUTS = {"gamma", "theta_v", "total_temperature", "temperature"};

    /**
     * Computes vibrationalIsentropicPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param theta_v measured input, same position as in the plain call
     * @param total_temperature measured input, same position as in the plain call
     * @param temperature measured input, same position as in the plain call
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
     */
    public static Uncertain vibrationalIsentropicPressureRatio(Measured gamma, Measured theta_v, Measured total_temperature, Measured temperature) {
        return vibrationalIsentropicPressureRatioPropagate(new double[] {gamma.value(), theta_v.value(), total_temperature.value(), temperature.value()}, new double[] {gamma.stdDev(), theta_v.stdDev(), total_temperature.stdDev(), temperature.stdDev()}, null);
    }

    /**
     * Computes vibrationalIsentropicPressureRatio from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return value, standard deviation, gradient in input order and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain vibrationalIsentropicPressureRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(HP_VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO, "vibrationalIsentropicPressureRatio", HP_VIBRATIONAL_ISENTROPIC_PRESSURE_RATIO_INPUTS, values, stdDevs, correlation, false, 0);
    }

    private static final MethodHandle HP_VIBRATIONAL_NORMAL_SHOCK = NativeLibrary.bindPropagateRecord("rm_comp_vibrational_normal_shock_propagate", false);
    private static final String[] HP_VIBRATIONAL_NORMAL_SHOCK_INPUTS = {"gamma", "theta_v", "mach", "temperature"};
    private static final String[] HP_VIBRATIONAL_NORMAL_SHOCK_OUTPUTS = {"pressure_ratio", "density_ratio", "temperature_ratio"};

    /**
     * Computes vibrationalNormalShock from measured inputs with native uncertainty propagation; independent inputs.
     * @param gamma measured input, same position as in the plain call
     * @param theta_v measured input, same position as in the plain call
     * @param mach measured input, same position as in the plain call
     * @param temperature measured input, same position as in the plain call
     * @return 3 values in the order of the plain result (pressure_ratio, density_ratio, temperature_ratio), each with standard deviation, gradient and warnings
     * @throws FluidCompressibleException if the native call fails
     */
    public static Uncertain[] vibrationalNormalShock(Measured gamma, Measured theta_v, Measured mach, Measured temperature) {
        return vibrationalNormalShockPropagate(new double[] {gamma.value(), theta_v.value(), mach.value(), temperature.value()}, new double[] {gamma.stdDev(), theta_v.stdDev(), mach.stdDev(), temperature.stdDev()}, null);
    }

    /**
     * Computes vibrationalNormalShock from arrays with native uncertainty propagation.
     * @param values nominal inputs in plain-call order
     * @param stdDevs standard deviations of the inputs, same order
     * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
     * @return 3 values in the order of the plain result, each with standard deviation, gradient and warnings
     * @throws FluidCompressibleException if an array is invalid or the native call fails
     */
    public static Uncertain[] vibrationalNormalShockPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return propagateRecord(HP_VIBRATIONAL_NORMAL_SHOCK, HP_VIBRATIONAL_NORMAL_SHOCK_OUTPUTS, HP_VIBRATIONAL_NORMAL_SHOCK_INPUTS, values, stdDevs, correlation, false, 0);
    }

    // END GENERATED UNCERTAIN

    // BEGIN GENERATED nozzle-pipeline (tools/capi/gen_nozzle_pipeline_bindings.py)

    private static MethodHandle pipelineHandle(String symbol, boolean single, boolean hasFormula, boolean hasQ) {
        java.lang.foreign.MemoryLayout number = single ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
        List<java.lang.foreign.MemoryLayout> layouts = new ArrayList<>();
        if (hasFormula) layouts.add(ValueLayout.JAVA_INT);
        layouts.add(ValueLayout.ADDRESS);
        if (hasQ) layouts.add(number);
        layouts.add(ValueLayout.ADDRESS);
        layouts.add(ValueLayout.ADDRESS);
        return NativeLibrary.bind(symbol, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts.toArray(new java.lang.foreign.MemoryLayout[0])));
    }

    private static Object pipelineCall(MethodHandle handle, boolean single, int count, Integer formula,
            double[] fields, Double q) {
        try (Arena arena = Arena.ofConfined()) {
            long width = single ? 4L : 8L;
            MemorySegment input = arena.allocate(width * fields.length, 8);
            for (int i = 0; i < fields.length; i++) {
                if (single) input.setAtIndex(ValueLayout.JAVA_FLOAT, i, (float) fields[i]);
                else input.setAtIndex(ValueLayout.JAVA_DOUBLE, i, fields[i]);
            }
            MemorySegment out = arena.allocate(width * count, 8);
            MemorySegment detail = arena.allocate(208, 8);
            List<Object> args = new ArrayList<>();
            if (formula != null) args.add(formula);
            args.add(input);
            if (q != null) args.add(single ? (Object) (float) q.doubleValue() : (Object) q);
            args.add(out);
            args.add(detail);
            int status = (int) NativeLibrary.invoke(handle, args.toArray());
            if (status != 0) throw new FluidCompressibleException(status, detail);
            return single ? out.toArray(ValueLayout.JAVA_FLOAT) : out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    private static int computeInt(MethodHandle handle, Object... inputs) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.JAVA_INT);
            MemorySegment detail = arena.allocate(208, 8);
            List<Object> args = new ArrayList<>(List.of(inputs));
            args.add(out);
            args.add(detail);
            int status = (int) NativeLibrary.invoke(handle, args.toArray());
            if (status != 0) throw new FluidCompressibleException(status, detail);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    private static final MethodHandle H_NOZZLE_MASS_FLOW_PARAMETER = NativeLibrary.bindCompute("rm_comp_nozzle_mass_flow_parameter", false, 2, false);
    /**
     * Computes nozzle mass flow parameter in double precision.
     * @param mach the flow speed divided by the speed of sound; finite and at least 0 (no unit)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @return the mass flow parameter at the Mach number (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double nozzleMassFlowParameter(double mach, double k) {
        return compute(H_NOZZLE_MASS_FLOW_PARAMETER, false, mach, k).doubleValue();
    }
    private static final MethodHandle H_NOZZLE_MASS_FLOW_PARAMETER_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_mass_flow_parameter_f32", true, 2, false);
    /**
     * Computes nozzle mass flow parameter in float precision. See the double form for the units.
     * @param mach input value, as in the double form
     * @param k input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float nozzleMassFlowParameter(float mach, float k) {
        return compute(H_NOZZLE_MASS_FLOW_PARAMETER_F32, true, mach, k).floatValue();
    }
    private static final MethodHandle H_NOZZLE_CHOKED_FLOW_PARAMETER = NativeLibrary.bindCompute("rm_comp_nozzle_choked_flow_parameter", false, 1, false);
    /**
     * Computes nozzle choked flow parameter in double precision.
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @return the mass flow parameter at Mach 1 (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double nozzleChokedFlowParameter(double k) {
        return compute(H_NOZZLE_CHOKED_FLOW_PARAMETER, false, k).doubleValue();
    }
    private static final MethodHandle H_NOZZLE_CHOKED_FLOW_PARAMETER_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_choked_flow_parameter_f32", true, 1, false);
    /**
     * Computes nozzle choked flow parameter in float precision. See the double form for the units.
     * @param k input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float nozzleChokedFlowParameter(float k) {
        return compute(H_NOZZLE_CHOKED_FLOW_PARAMETER_F32, true, k).floatValue();
    }
    private static final MethodHandle H_NOZZLE_MASS_FLOW = NativeLibrary.bindCompute("rm_comp_nozzle_mass_flow", false, 6, false);
    /**
     * Computes nozzle mass flow in double precision.
     * @param area the flow area (m^2)
     * @param mach the flow speed divided by the speed of sound; finite and at least 0 (no unit)
     * @param p0 the stagnation pressure (Pa)
     * @param t0 the stagnation temperature (K)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @param r the specific gas constant (J/(kg K))
     * @return the mass flow (kg/s)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double nozzleMassFlow(double area, double mach, double p0, double t0, double k, double r) {
        return compute(H_NOZZLE_MASS_FLOW, false, area, mach, p0, t0, k, r).doubleValue();
    }
    private static final MethodHandle H_NOZZLE_MASS_FLOW_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_mass_flow_f32", true, 6, false);
    /**
     * Computes nozzle mass flow in float precision. See the double form for the units.
     * @param area input value, as in the double form
     * @param mach input value, as in the double form
     * @param p0 input value, as in the double form
     * @param t0 input value, as in the double form
     * @param k input value, as in the double form
     * @param r input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float nozzleMassFlow(float area, float mach, float p0, float t0, float k, float r) {
        return compute(H_NOZZLE_MASS_FLOW_F32, true, area, mach, p0, t0, k, r).floatValue();
    }
    private static final MethodHandle H_NOZZLE_CHOKED_MASS_FLOW = NativeLibrary.bindCompute("rm_comp_nozzle_choked_mass_flow", false, 5, false);
    /**
     * Computes nozzle choked mass flow in double precision.
     * @param throatArea the throat area (m^2)
     * @param p0 the stagnation pressure (Pa)
     * @param t0 the stagnation temperature (K)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @param r the specific gas constant (J/(kg K))
     * @return the mass flow of the choked throat (kg/s)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double nozzleChokedMassFlow(double throatArea, double p0, double t0, double k, double r) {
        return compute(H_NOZZLE_CHOKED_MASS_FLOW, false, throatArea, p0, t0, k, r).doubleValue();
    }
    private static final MethodHandle H_NOZZLE_CHOKED_MASS_FLOW_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_choked_mass_flow_f32", true, 5, false);
    /**
     * Computes nozzle choked mass flow in float precision. See the double form for the units.
     * @param throatArea input value, as in the double form
     * @param p0 input value, as in the double form
     * @param t0 input value, as in the double form
     * @param k input value, as in the double form
     * @param r input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float nozzleChokedMassFlow(float throatArea, float p0, float t0, float k, float r) {
        return compute(H_NOZZLE_CHOKED_MASS_FLOW_F32, true, throatArea, p0, t0, k, r).floatValue();
    }
    private static final MethodHandle H_NOZZLE_THROAT_AREA_FOR_MASS_FLOW = NativeLibrary.bindCompute("rm_comp_nozzle_throat_area_for_mass_flow", false, 5, false);
    /**
     * Computes nozzle throat area for mass flow in double precision.
     * @param mdot the mass flow (kg/s)
     * @param p0 the stagnation pressure (Pa)
     * @param t0 the stagnation temperature (K)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @param r the specific gas constant (J/(kg K))
     * @return the throat area that passes the mass flow when choked (m^2)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double nozzleThroatAreaForMassFlow(double mdot, double p0, double t0, double k, double r) {
        return compute(H_NOZZLE_THROAT_AREA_FOR_MASS_FLOW, false, mdot, p0, t0, k, r).doubleValue();
    }
    private static final MethodHandle H_NOZZLE_THROAT_AREA_FOR_MASS_FLOW_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_throat_area_for_mass_flow_f32", true, 5, false);
    /**
     * Computes nozzle throat area for mass flow in float precision. See the double form for the units.
     * @param mdot input value, as in the double form
     * @param p0 input value, as in the double form
     * @param t0 input value, as in the double form
     * @param k input value, as in the double form
     * @param r input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float nozzleThroatAreaForMassFlow(float mdot, float p0, float t0, float k, float r) {
        return compute(H_NOZZLE_THROAT_AREA_FOR_MASS_FLOW_F32, true, mdot, p0, t0, k, r).floatValue();
    }
    private static final MethodHandle H_NOZZLE_CRITICAL_PRESSURE_RATIO = NativeLibrary.bindCompute("rm_comp_nozzle_critical_pressure_ratio", false, 1, false);
    /**
     * Computes nozzle critical pressure ratio in double precision.
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @return the critical pressure ratio, the throat pressure over the stagnation pressure at which the throat chokes (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double nozzleCriticalPressureRatio(double k) {
        return compute(H_NOZZLE_CRITICAL_PRESSURE_RATIO, false, k).doubleValue();
    }
    private static final MethodHandle H_NOZZLE_CRITICAL_PRESSURE_RATIO_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_critical_pressure_ratio_f32", true, 1, false);
    /**
     * Computes nozzle critical pressure ratio in float precision. See the double form for the units.
     * @param k input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float nozzleCriticalPressureRatio(float k) {
        return compute(H_NOZZLE_CRITICAL_PRESSURE_RATIO_F32, true, k).floatValue();
    }
    private static final MethodHandle H_NOZZLE_THRUST_COEFFICIENT = NativeLibrary.bindCompute("rm_comp_nozzle_thrust_coefficient", false, 3, false);
    /**
     * Computes nozzle thrust coefficient in double precision.
     * @param areaRatio the exit area over the throat area (no unit)
     * @param ambientPressureRatio the ambient pressure over the stagnation pressure (no unit)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @return the thrust coefficient (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double nozzleThrustCoefficient(double areaRatio, double ambientPressureRatio, double k) {
        return compute(H_NOZZLE_THRUST_COEFFICIENT, false, areaRatio, ambientPressureRatio, k).doubleValue();
    }
    private static final MethodHandle H_NOZZLE_THRUST_COEFFICIENT_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_thrust_coefficient_f32", true, 3, false);
    /**
     * Computes nozzle thrust coefficient in float precision. See the double form for the units.
     * @param areaRatio input value, as in the double form
     * @param ambientPressureRatio input value, as in the double form
     * @param k input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float nozzleThrustCoefficient(float areaRatio, float ambientPressureRatio, float k) {
        return compute(H_NOZZLE_THRUST_COEFFICIENT_F32, true, areaRatio, ambientPressureRatio, k).floatValue();
    }
    private static final MethodHandle H_NOZZLE_THRUST = NativeLibrary.bindCompute("rm_comp_nozzle_thrust", false, 3, false);
    /**
     * Computes nozzle thrust in double precision.
     * @param throatArea the throat area (m^2)
     * @param p0 the stagnation pressure (Pa)
     * @param coefficient the thrust coefficient (no unit)
     * @return the thrust (N)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double nozzleThrust(double throatArea, double p0, double coefficient) {
        return compute(H_NOZZLE_THRUST, false, throatArea, p0, coefficient).doubleValue();
    }
    private static final MethodHandle H_NOZZLE_THRUST_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_thrust_f32", true, 3, false);
    /**
     * Computes nozzle thrust in float precision. See the double form for the units.
     * @param throatArea input value, as in the double form
     * @param p0 input value, as in the double form
     * @param coefficient input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float nozzleThrust(float throatArea, float p0, float coefficient) {
        return compute(H_NOZZLE_THRUST_F32, true, throatArea, p0, coefficient).floatValue();
    }
    private static final MethodHandle H_NOZZLE_CHARACTERISTIC_VELOCITY = NativeLibrary.bindCompute("rm_comp_nozzle_characteristic_velocity", false, 3, false);
    /**
     * Computes nozzle characteristic velocity in double precision.
     * @param t0 the stagnation temperature (K)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @param r the specific gas constant (J/(kg K))
     * @return the characteristic velocity (m/s)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double nozzleCharacteristicVelocity(double t0, double k, double r) {
        return compute(H_NOZZLE_CHARACTERISTIC_VELOCITY, false, t0, k, r).doubleValue();
    }
    private static final MethodHandle H_NOZZLE_CHARACTERISTIC_VELOCITY_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_characteristic_velocity_f32", true, 3, false);
    /**
     * Computes nozzle characteristic velocity in float precision. See the double form for the units.
     * @param t0 input value, as in the double form
     * @param k input value, as in the double form
     * @param r input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float nozzleCharacteristicVelocity(float t0, float k, float r) {
        return compute(H_NOZZLE_CHARACTERISTIC_VELOCITY_F32, true, t0, k, r).floatValue();
    }
    private static final MethodHandle H_NOZZLE_SPECIFIC_IMPULSE = NativeLibrary.bindCompute("rm_comp_nozzle_specific_impulse", false, 2, false);
    /**
     * Computes nozzle specific impulse in double precision.
     * @param thrustCoefficient the thrust coefficient (no unit)
     * @param characteristicVelocity the characteristic velocity (m/s)
     * @return the specific impulse (s)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double nozzleSpecificImpulse(double thrustCoefficient, double characteristicVelocity) {
        return compute(H_NOZZLE_SPECIFIC_IMPULSE, false, thrustCoefficient, characteristicVelocity).doubleValue();
    }
    private static final MethodHandle H_NOZZLE_SPECIFIC_IMPULSE_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_specific_impulse_f32", true, 2, false);
    /**
     * Computes nozzle specific impulse in float precision. See the double form for the units.
     * @param thrustCoefficient input value, as in the double form
     * @param characteristicVelocity input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float nozzleSpecificImpulse(float thrustCoefficient, float characteristicVelocity) {
        return compute(H_NOZZLE_SPECIFIC_IMPULSE_F32, true, thrustCoefficient, characteristicVelocity).floatValue();
    }
    private static final MethodHandle H_NOZZLE_DISCHARGE_MASS_FLOW = NativeLibrary.bindCompute("rm_comp_nozzle_discharge_mass_flow", false, 7, false);
    /**
     * Computes nozzle discharge mass flow in double precision.
     * @param area the flow area (m^2)
     * @param p0 the stagnation pressure (Pa)
     * @param t0 the stagnation temperature (K)
     * @param backPressure the pressure outside the exit plane (Pa)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @param r the specific gas constant (J/(kg K))
     * @param dischargeCoefficient the discharge coefficient (no unit)
     * @return 2 numbers in this order: mass flow (kg/s), choked flag (1.0 or 0.0)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double[] nozzleDischargeMassFlow(double area, double p0, double t0, double backPressure, double k, double r, double dischargeCoefficient) {
        return computeMany(H_NOZZLE_DISCHARGE_MASS_FLOW, 2, area, p0, t0, backPressure, k, r, dischargeCoefficient);
    }
    private static final MethodHandle H_NOZZLE_DISCHARGE_MASS_FLOW_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_discharge_mass_flow_f32", true, 7, false);
    /**
     * Computes nozzle discharge mass flow in float precision. See the double form for the units.
     * @param area input value, as in the double form
     * @param p0 input value, as in the double form
     * @param t0 input value, as in the double form
     * @param backPressure input value, as in the double form
     * @param k input value, as in the double form
     * @param r input value, as in the double form
     * @param dischargeCoefficient input value, as in the double form
     * @return computed values
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float[] nozzleDischargeMassFlow(float area, float p0, float t0, float backPressure, float k, float r, float dischargeCoefficient) {
        return computeMany32(H_NOZZLE_DISCHARGE_MASS_FLOW_F32, 2, area, p0, t0, backPressure, k, r, dischargeCoefficient);
    }
    private static final MethodHandle H_NOZZLE_PRESSURE_RATIOS = NativeLibrary.bindCompute("rm_comp_nozzle_pressure_ratios", false, 2, false);
    /**
     * Computes nozzle pressure ratios in double precision.
     * @param areaRatio the exit area over the throat area (no unit)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @return 3 numbers in this order: r1, r2, r3, the exit pressure ratios p/p0 (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double[] nozzlePressureRatios(double areaRatio, double k) {
        return computeMany(H_NOZZLE_PRESSURE_RATIOS, 3, areaRatio, k);
    }
    private static final MethodHandle H_NOZZLE_PRESSURE_RATIOS_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_pressure_ratios_f32", true, 2, false);
    /**
     * Computes nozzle pressure ratios in float precision. See the double form for the units.
     * @param areaRatio input value, as in the double form
     * @param k input value, as in the double form
     * @return computed values
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float[] nozzlePressureRatios(float areaRatio, float k) {
        return computeMany32(H_NOZZLE_PRESSURE_RATIOS_F32, 3, areaRatio, k);
    }
    private static final MethodHandle H_NOZZLE_SHOCK_LOCATION = NativeLibrary.bindCompute("rm_comp_nozzle_shock_location", false, 3, false);
    /**
     * Computes nozzle shock location in double precision.
     * @param areaRatio the exit area over the throat area (no unit)
     * @param backPressureRatio the back pressure over the stagnation pressure (no unit)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @return 4 numbers in this order: shock Mach number, shock area ratio, exit Mach number, total pressure ratio
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double[] nozzleShockLocation(double areaRatio, double backPressureRatio, double k) {
        return computeMany(H_NOZZLE_SHOCK_LOCATION, 4, areaRatio, backPressureRatio, k);
    }
    private static final MethodHandle H_NOZZLE_SHOCK_LOCATION_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_shock_location_f32", true, 3, false);
    /**
     * Computes nozzle shock location in float precision. See the double form for the units.
     * @param areaRatio input value, as in the double form
     * @param backPressureRatio input value, as in the double form
     * @param k input value, as in the double form
     * @return computed values
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float[] nozzleShockLocation(float areaRatio, float backPressureRatio, float k) {
        return computeMany32(H_NOZZLE_SHOCK_LOCATION_F32, 4, areaRatio, backPressureRatio, k);
    }
    private static final MethodHandle H_ISOTHERMAL_WORK_COMPRESSION = NativeLibrary.bindCompute("rm_comp_isothermal_work_compression", false, 4, false);
    /**
     * Computes isothermal work compression in double precision.
     * @param p1 the inlet pressure (Pa)
     * @param p2 the outlet pressure (Pa)
     * @param t the gas temperature (K)
     * @param z the compressibility factor (no unit)
     * @return the isothermal work per mole (J/mol)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isothermalWorkCompression(double p1, double p2, double t, double z) {
        return compute(H_ISOTHERMAL_WORK_COMPRESSION, false, p1, p2, t, z).doubleValue();
    }
    private static final MethodHandle H_ISOTHERMAL_WORK_COMPRESSION_F32 = NativeLibrary.bindCompute("rm_comp_isothermal_work_compression_f32", true, 4, false);
    /**
     * Computes isothermal work compression in float precision. See the double form for the units.
     * @param p1 input value, as in the double form
     * @param p2 input value, as in the double form
     * @param t input value, as in the double form
     * @param z input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isothermalWorkCompression(float p1, float p2, float t, float z) {
        return compute(H_ISOTHERMAL_WORK_COMPRESSION_F32, true, p1, p2, t, z).floatValue();
    }
    private static final MethodHandle H_ISENTROPIC_WORK_COMPRESSION = NativeLibrary.bindCompute("rm_comp_isentropic_work_compression", false, 6, false);
    /**
     * Computes isentropic work compression in double precision.
     * @param t1 the inlet temperature (K)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @param p1 the inlet pressure (Pa)
     * @param p2 the outlet pressure (Pa)
     * @param z the compressibility factor (no unit)
     * @param eta the isentropic efficiency (no unit)
     * @return the isentropic work per mole (J/mol)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicWorkCompression(double t1, double k, double p1, double p2, double z, double eta) {
        return compute(H_ISENTROPIC_WORK_COMPRESSION, false, t1, k, p1, p2, z, eta).doubleValue();
    }
    private static final MethodHandle H_ISENTROPIC_WORK_COMPRESSION_F32 = NativeLibrary.bindCompute("rm_comp_isentropic_work_compression_f32", true, 6, false);
    /**
     * Computes isentropic work compression in float precision. See the double form for the units.
     * @param t1 input value, as in the double form
     * @param k input value, as in the double form
     * @param p1 input value, as in the double form
     * @param p2 input value, as in the double form
     * @param z input value, as in the double form
     * @param eta input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicWorkCompression(float t1, float k, float p1, float p2, float z, float eta) {
        return compute(H_ISENTROPIC_WORK_COMPRESSION_F32, true, t1, k, p1, p2, z, eta).floatValue();
    }
    private static final MethodHandle H_ISENTROPIC_T_RISE_COMPRESSION = NativeLibrary.bindCompute("rm_comp_isentropic_t_rise_compression", false, 5, false);
    /**
     * Computes isentropic t rise compression in double precision.
     * @param t1 the inlet temperature (K)
     * @param p1 the inlet pressure (Pa)
     * @param p2 the outlet pressure (Pa)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @param eta the isentropic efficiency (no unit)
     * @return the temperature rise (K)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicTRiseCompression(double t1, double p1, double p2, double k, double eta) {
        return compute(H_ISENTROPIC_T_RISE_COMPRESSION, false, t1, p1, p2, k, eta).doubleValue();
    }
    private static final MethodHandle H_ISENTROPIC_T_RISE_COMPRESSION_F32 = NativeLibrary.bindCompute("rm_comp_isentropic_t_rise_compression_f32", true, 5, false);
    /**
     * Computes isentropic t rise compression in float precision. See the double form for the units.
     * @param t1 input value, as in the double form
     * @param p1 input value, as in the double form
     * @param p2 input value, as in the double form
     * @param k input value, as in the double form
     * @param eta input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicTRiseCompression(float t1, float p1, float p2, float k, float eta) {
        return compute(H_ISENTROPIC_T_RISE_COMPRESSION_F32, true, t1, p1, p2, k, eta).floatValue();
    }
    private static final MethodHandle H_POLYTROPIC_EXPONENT = NativeLibrary.bindCompute("rm_comp_polytropic_exponent", false, 2, false);
    /**
     * Computes polytropic exponent in double precision.
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @param etaP the polytropic efficiency (no unit)
     * @return the polytropic exponent (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double polytropicExponent(double k, double etaP) {
        return compute(H_POLYTROPIC_EXPONENT, false, k, etaP).doubleValue();
    }
    private static final MethodHandle H_POLYTROPIC_EXPONENT_F32 = NativeLibrary.bindCompute("rm_comp_polytropic_exponent_f32", true, 2, false);
    /**
     * Computes polytropic exponent in float precision. See the double form for the units.
     * @param k input value, as in the double form
     * @param etaP input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float polytropicExponent(float k, float etaP) {
        return compute(H_POLYTROPIC_EXPONENT_F32, true, k, etaP).floatValue();
    }
    private static final MethodHandle H_POLYTROPIC_EFFICIENCY_FROM_EXPONENT = NativeLibrary.bindCompute("rm_comp_polytropic_efficiency_from_exponent", false, 2, false);
    /**
     * Computes polytropic efficiency from exponent in double precision.
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @param n the polytropic exponent (no unit)
     * @return the polytropic efficiency (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double polytropicEfficiencyFromExponent(double k, double n) {
        return compute(H_POLYTROPIC_EFFICIENCY_FROM_EXPONENT, false, k, n).doubleValue();
    }
    private static final MethodHandle H_POLYTROPIC_EFFICIENCY_FROM_EXPONENT_F32 = NativeLibrary.bindCompute("rm_comp_polytropic_efficiency_from_exponent_f32", true, 2, false);
    /**
     * Computes polytropic efficiency from exponent in float precision. See the double form for the units.
     * @param k input value, as in the double form
     * @param n input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float polytropicEfficiencyFromExponent(float k, float n) {
        return compute(H_POLYTROPIC_EFFICIENCY_FROM_EXPONENT_F32, true, k, n).floatValue();
    }
    private static final MethodHandle H_ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC = NativeLibrary.bindCompute("rm_comp_isentropic_efficiency_from_polytropic", false, 3, false);
    /**
     * Computes isentropic efficiency from polytropic in double precision.
     * @param pressureRatio the pressure ratio p2/p1 (no unit)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @param etaP the polytropic efficiency (no unit)
     * @return the isentropic efficiency (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double isentropicEfficiencyFromPolytropic(double pressureRatio, double k, double etaP) {
        return compute(H_ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC, false, pressureRatio, k, etaP).doubleValue();
    }
    private static final MethodHandle H_ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC_F32 = NativeLibrary.bindCompute("rm_comp_isentropic_efficiency_from_polytropic_f32", true, 3, false);
    /**
     * Computes isentropic efficiency from polytropic in float precision. See the double form for the units.
     * @param pressureRatio input value, as in the double form
     * @param k input value, as in the double form
     * @param etaP input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float isentropicEfficiencyFromPolytropic(float pressureRatio, float k, float etaP) {
        return compute(H_ISENTROPIC_EFFICIENCY_FROM_POLYTROPIC_F32, true, pressureRatio, k, etaP).floatValue();
    }
    private static final MethodHandle H_POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC = NativeLibrary.bindCompute("rm_comp_polytropic_efficiency_from_isentropic", false, 3, false);
    /**
     * Computes polytropic efficiency from isentropic in double precision.
     * @param pressureRatio the pressure ratio p2/p1 (no unit)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @param etaS the isentropic efficiency (no unit)
     * @return the polytropic efficiency (no unit)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double polytropicEfficiencyFromIsentropic(double pressureRatio, double k, double etaS) {
        return compute(H_POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC, false, pressureRatio, k, etaS).doubleValue();
    }
    private static final MethodHandle H_POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC_F32 = NativeLibrary.bindCompute("rm_comp_polytropic_efficiency_from_isentropic_f32", true, 3, false);
    /**
     * Computes polytropic efficiency from isentropic in float precision. See the double form for the units.
     * @param pressureRatio input value, as in the double form
     * @param k input value, as in the double form
     * @param etaS input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float polytropicEfficiencyFromIsentropic(float pressureRatio, float k, float etaS) {
        return compute(H_POLYTROPIC_EFFICIENCY_FROM_ISENTROPIC_F32, true, pressureRatio, k, etaS).floatValue();
    }
    private static final MethodHandle H_COMPRESSION_POWER = NativeLibrary.bindCompute("rm_comp_compression_power", false, 2, false);
    /**
     * Computes compression power in double precision.
     * @param workPerMol the work per mole of gas (J/mol)
     * @param molarFlow the molar flow (mol/s)
     * @return the power (W)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double compressionPower(double workPerMol, double molarFlow) {
        return compute(H_COMPRESSION_POWER, false, workPerMol, molarFlow).doubleValue();
    }
    private static final MethodHandle H_COMPRESSION_POWER_F32 = NativeLibrary.bindCompute("rm_comp_compression_power_f32", true, 2, false);
    /**
     * Computes compression power in float precision. See the double form for the units.
     * @param workPerMol input value, as in the double form
     * @param molarFlow input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float compressionPower(float workPerMol, float molarFlow) {
        return compute(H_COMPRESSION_POWER_F32, true, workPerMol, molarFlow).floatValue();
    }
    private static final MethodHandle H_COMPRESSION_POWER_MASS = NativeLibrary.bindCompute("rm_comp_compression_power_mass", false, 3, false);
    /**
     * Computes compression power mass in double precision.
     * @param workPerMol the work per mole of gas (J/mol)
     * @param molarMass the molar mass (kg/mol)
     * @param massFlow the mass flow (kg/s)
     * @return the power (W)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double compressionPowerMass(double workPerMol, double molarMass, double massFlow) {
        return compute(H_COMPRESSION_POWER_MASS, false, workPerMol, molarMass, massFlow).doubleValue();
    }
    private static final MethodHandle H_COMPRESSION_POWER_MASS_F32 = NativeLibrary.bindCompute("rm_comp_compression_power_mass_f32", true, 3, false);
    /**
     * Computes compression power mass in float precision. See the double form for the units.
     * @param workPerMol input value, as in the double form
     * @param molarMass input value, as in the double form
     * @param massFlow input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float compressionPowerMass(float workPerMol, float molarMass, float massFlow) {
        return compute(H_COMPRESSION_POWER_MASS_F32, true, workPerMol, molarMass, massFlow).floatValue();
    }
    private static final MethodHandle H_NOZZLE_REGIME = NativeLibrary.bindCompute("rm_comp_nozzle_regime", false, 3, false);
    /**
     * Computes nozzle regime in double precision.
     * @param areaRatio the exit area over the throat area (no unit)
     * @param backPressureRatio the back pressure over the stagnation pressure (no unit)
     * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
     * @return an int code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static int nozzleRegime(double areaRatio, double backPressureRatio, double k) {
        return computeInt(H_NOZZLE_REGIME, areaRatio, backPressureRatio, k);
    }
    private static final MethodHandle H_NOZZLE_REGIME_F32 = NativeLibrary.bindCompute("rm_comp_nozzle_regime_f32", true, 3, false);
    /**
     * Computes nozzle regime in float precision. See the double form for the units.
     * @param areaRatio input value, as in the double form
     * @param backPressureRatio input value, as in the double form
     * @param k input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static int nozzleRegime(float areaRatio, float backPressureRatio, float k) {
        return computeInt(H_NOZZLE_REGIME_F32, areaRatio, backPressureRatio, k);
    }
    private static final MethodHandle H_PIPELINE_FLOW = pipelineHandle("rm_comp_pipeline_flow", false, true, false);
    /**
     * Computes pipeline flow in double precision.
     * @param formula the formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high pressure, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT (code)
     * @param input the pipeline input record with the gas, the pipe and the standard state (see the record)
     * @return the volume flow at the standard state (m^3/s)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double pipelineFlow(int formula, PipelineInput input) {
        return ((double[]) pipelineCall(H_PIPELINE_FLOW, false, 1, Integer.valueOf(formula), input.fields(), null))[0];
    }
    private static final MethodHandle H_PIPELINE_FLOW_F32 = pipelineHandle("rm_comp_pipeline_flow_f32", true, true, false);
    /**
     * Computes pipeline flow in float precision. See the double form for the units.
     * @param formula input value, as in the double form
     * @param input input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float pipelineFlow(int formula, PipelineInputF32 input) {
        return ((float[]) pipelineCall(H_PIPELINE_FLOW_F32, true, 1, Integer.valueOf(formula), input.fields(), null))[0];
    }
    private static final MethodHandle H_PIPELINE_FLOW_ALL = pipelineHandle("rm_comp_pipeline_flow_all", false, false, false);
    /**
     * Computes pipeline flow all in double precision.
     * @param input the pipeline input record with the gas, the pipe and the standard state (see the record)
     * @return 8 flows (m^3/s) in the order of the formula codes 0 to 7
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double[] pipelineFlowAll(PipelineInput input) {
        return (double[]) pipelineCall(H_PIPELINE_FLOW_ALL, false, 8, null, input.fields(), null);
    }
    private static final MethodHandle H_PIPELINE_FLOW_ALL_F32 = pipelineHandle("rm_comp_pipeline_flow_all_f32", true, false, false);
    /**
     * Computes pipeline flow all in float precision. See the double form for the units.
     * @param input input value, as in the double form
     * @return computed values
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float[] pipelineFlowAll(PipelineInputF32 input) {
        return (float[]) pipelineCall(H_PIPELINE_FLOW_ALL_F32, true, 8, null, input.fields(), null);
    }
    private static final MethodHandle H_PIPELINE_INLET_PRESSURE = pipelineHandle("rm_comp_pipeline_inlet_pressure", false, true, true);
    /**
     * Computes pipeline inlet pressure in double precision.
     * @param formula the formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high pressure, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT (code)
     * @param input the pipeline input record with the gas, the pipe and the standard state (see the record)
     * @param q the volume flow at the standard state (m^3/s)
     * @return the inlet pressure (Pa)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double pipelineInletPressure(int formula, PipelineInput input, double q) {
        return ((double[]) pipelineCall(H_PIPELINE_INLET_PRESSURE, false, 1, Integer.valueOf(formula), input.fields(), Double.valueOf(q)))[0];
    }
    private static final MethodHandle H_PIPELINE_INLET_PRESSURE_F32 = pipelineHandle("rm_comp_pipeline_inlet_pressure_f32", true, true, true);
    /**
     * Computes pipeline inlet pressure in float precision. See the double form for the units.
     * @param formula input value, as in the double form
     * @param input input value, as in the double form
     * @param q input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float pipelineInletPressure(int formula, PipelineInputF32 input, float q) {
        return ((float[]) pipelineCall(H_PIPELINE_INLET_PRESSURE_F32, true, 1, Integer.valueOf(formula), input.fields(), Double.valueOf(q)))[0];
    }
    private static final MethodHandle H_PIPELINE_OUTLET_PRESSURE = pipelineHandle("rm_comp_pipeline_outlet_pressure", false, true, true);
    /**
     * Computes pipeline outlet pressure in double precision.
     * @param formula the formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high pressure, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT (code)
     * @param input the pipeline input record with the gas, the pipe and the standard state (see the record)
     * @param q the volume flow at the standard state (m^3/s)
     * @return the outlet pressure (Pa)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double pipelineOutletPressure(int formula, PipelineInput input, double q) {
        return ((double[]) pipelineCall(H_PIPELINE_OUTLET_PRESSURE, false, 1, Integer.valueOf(formula), input.fields(), Double.valueOf(q)))[0];
    }
    private static final MethodHandle H_PIPELINE_OUTLET_PRESSURE_F32 = pipelineHandle("rm_comp_pipeline_outlet_pressure_f32", true, true, true);
    /**
     * Computes pipeline outlet pressure in float precision. See the double form for the units.
     * @param formula input value, as in the double form
     * @param input input value, as in the double form
     * @param q input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float pipelineOutletPressure(int formula, PipelineInputF32 input, float q) {
        return ((float[]) pipelineCall(H_PIPELINE_OUTLET_PRESSURE_F32, true, 1, Integer.valueOf(formula), input.fields(), Double.valueOf(q)))[0];
    }
    private static final MethodHandle H_PIPELINE_LENGTH = pipelineHandle("rm_comp_pipeline_length", false, true, true);
    /**
     * Computes pipeline length in double precision.
     * @param formula the formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high pressure, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT (code)
     * @param input the pipeline input record with the gas, the pipe and the standard state (see the record)
     * @param q the volume flow at the standard state (m^3/s)
     * @return the pipe length (m)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double pipelineLength(int formula, PipelineInput input, double q) {
        return ((double[]) pipelineCall(H_PIPELINE_LENGTH, false, 1, Integer.valueOf(formula), input.fields(), Double.valueOf(q)))[0];
    }
    private static final MethodHandle H_PIPELINE_LENGTH_F32 = pipelineHandle("rm_comp_pipeline_length_f32", true, true, true);
    /**
     * Computes pipeline length in float precision. See the double form for the units.
     * @param formula input value, as in the double form
     * @param input input value, as in the double form
     * @param q input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float pipelineLength(int formula, PipelineInputF32 input, float q) {
        return ((float[]) pipelineCall(H_PIPELINE_LENGTH_F32, true, 1, Integer.valueOf(formula), input.fields(), Double.valueOf(q)))[0];
    }
    private static final MethodHandle H_PIPELINE_DIAMETER = pipelineHandle("rm_comp_pipeline_diameter", false, true, true);
    /**
     * Computes pipeline diameter in double precision.
     * @param formula the formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high pressure, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT (code)
     * @param input the pipeline input record with the gas, the pipe and the standard state (see the record)
     * @param q the volume flow at the standard state (m^3/s)
     * @return the pipe inner diameter (m)
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static double pipelineDiameter(int formula, PipelineInput input, double q) {
        return ((double[]) pipelineCall(H_PIPELINE_DIAMETER, false, 1, Integer.valueOf(formula), input.fields(), Double.valueOf(q)))[0];
    }
    private static final MethodHandle H_PIPELINE_DIAMETER_F32 = pipelineHandle("rm_comp_pipeline_diameter_f32", true, true, true);
    /**
     * Computes pipeline diameter in float precision. See the double form for the units.
     * @param formula input value, as in the double form
     * @param input input value, as in the double form
     * @param q input value, as in the double form
     * @return computed value
     * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
     */
    public static float pipelineDiameter(int formula, PipelineInputF32 input, float q) {
        return ((float[]) pipelineCall(H_PIPELINE_DIAMETER_F32, true, 1, Integer.valueOf(formula), input.fields(), Double.valueOf(q)))[0];
    }

    // END GENERATED nozzle-pipeline

}

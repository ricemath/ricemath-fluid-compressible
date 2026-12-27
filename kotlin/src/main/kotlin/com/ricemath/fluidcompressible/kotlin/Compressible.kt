// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
@file:JvmName("Compressible")

package com.ricemath.fluidcompressible.kotlin

import com.ricemath.fluidcompressible.FluidCompressible as J

import com.ricemath.fluidcompressible.FluidCompressibleException as JException

import com.ricemath.fluidcompressible.Measured as JMeasured

import com.ricemath.fluidcompressible.PipelineInput as JPipelineInput

import com.ricemath.fluidcompressible.PipelineInputF32 as JPipelineInputF32

import com.ricemath.fluidcompressible.Uncertain as JUncertain

import com.ricemath.fluidcompressible.Warning as JWarning

/** A measured number: a value and its standard deviation. */
typealias Measured = JMeasured

/** A result with its standard deviation, gradient and warnings. */
typealias Uncertain = JUncertain

/** A note on a result that is still complete. */
typealias Warning = JWarning

/** The error of a call that fails. */
typealias FluidCompressibleException = JException

/** The pipeline input in double precision. */
typealias PipelineInput = JPipelineInput

/** The pipeline input in float precision. */
typealias PipelineInputF32 = JPipelineInputF32

/** Subsonic inverse solution. */
const val SUBSONIC: Int = 0

/** Supersonic inverse solution. */
const val SUPERSONIC: Int = 1

/** Weak oblique shock. */
const val WEAK: Int = 0

/** Strong oblique shock. */
const val STRONG: Int = 1

/**
 * The 6 results of [adiabaticMassFlux], each with its own field name.
 * @property massFlux result number 1
 * @property mach1 result number 2
 * @property mach2 result number 3
 * @property outletTemperature result number 4
 * @property outletPressure result number 5
 * @property choked result number 6
 * @param T the number type: Double, Float or Uncertain
 */
data class AdiabaticMassFluxResult<T>(val massFlux: T, val mach1: T, val mach2: T, val outletTemperature: T, val outletPressure: T, val choked: T)

/**
 * The 3 results of [conicalShockFlowTaylorMaccoll], each with its own field name.
 * @property coneAngle result number 1
 * @property surfaceMach result number 2
 * @property surfacePressureRatio result number 3
 * @param T the number type: Double, Float or Uncertain
 */
data class ConicalShockFlowTaylorMaccollResult<T>(val coneAngle: T, val surfaceMach: T, val surfacePressureRatio: T)

/**
 * The 3 results of [isothermalMassFlux], each with its own field name.
 * @property massFlux result number 1
 * @property outletPressure result number 2
 * @property choked result number 3
 * @param T the number type: Double, Float or Uncertain
 */
data class IsothermalMassFluxResult<T>(val massFlux: T, val outletPressure: T, val choked: T)

/**
 * The 2 results of [nozzleDischargeMassFlow], each with its own field name.
 * @property massFlow result number 1
 * @property choked result number 2
 * @param T the number type: Double, Float or Uncertain
 */
data class NozzleDischargeMassFlowResult<T>(val massFlow: T, val choked: T)

/**
 * The 3 results of [nozzlePressureRatios], each with its own field name.
 * @property r1 result number 1
 * @property r2 result number 2
 * @property r3 result number 3
 * @param T the number type: Double, Float or Uncertain
 */
data class NozzlePressureRatiosResult<T>(val r1: T, val r2: T, val r3: T)

/**
 * The 4 results of [nozzleShockLocation], each with its own field name.
 * @property shockMach result number 1
 * @property shockAreaRatio result number 2
 * @property exitMach result number 3
 * @property totalPressureRatio result number 4
 * @param T the number type: Double, Float or Uncertain
 */
data class NozzleShockLocationResult<T>(val shockMach: T, val shockAreaRatio: T, val exitMach: T, val totalPressureRatio: T)

/**
 * The 6 results of [obliqueShockRegularReflection], each with its own field name.
 * @property deflection result number 1
 * @property intermediateMach result number 2
 * @property reflectedWaveAngle result number 3
 * @property wallAngle result number 4
 * @property downstreamMach result number 5
 * @property pressureRatio result number 6
 * @param T the number type: Double, Float or Uncertain
 */
data class ObliqueShockRegularReflectionResult<T>(val deflection: T, val intermediateMach: T, val reflectedWaveAngle: T, val wallAngle: T, val downstreamMach: T, val pressureRatio: T)

/**
 * The 8 results of [pipelineFlowAll], each with its own field name.
 * @property weymouth result number 1
 * @property panhandleA result number 2
 * @property panhandleB result number 3
 * @property spitzglassHighPressure result number 4
 * @property oliphant result number 5
 * @property fritzsche result number 6
 * @property muller result number 7
 * @property igt result number 8
 * @param T the number type: Double, Float or Uncertain
 */
data class PipelineFlowAllResult<T>(val weymouth: T, val panhandleA: T, val panhandleB: T, val spitzglassHighPressure: T, val oliphant: T, val fritzsche: T, val muller: T, val igt: T)

/**
 * The 2 results of [shockPolarPressure], each with its own field name.
 * @property deflection result number 1
 * @property pressureRatio result number 2
 * @param T the number type: Double, Float or Uncertain
 */
data class ShockPolarPressureResult<T>(val deflection: T, val pressureRatio: T)

/**
 * The 2 results of [shockPolarVelocity], each with its own field name.
 * @property u result number 1
 * @property v result number 2
 * @param T the number type: Double, Float or Uncertain
 */
data class ShockPolarVelocityResult<T>(val u: T, val v: T)

/**
 * The 3 results of [vibrationalNormalShock], each with its own field name.
 * @property pressureRatio result number 1
 * @property densityRatio result number 2
 * @property temperatureRatio result number 3
 * @param T the number type: Double, Float or Uncertain
 */
data class VibrationalNormalShockResult<T>(val pressureRatio: T, val densityRatio: T, val temperatureRatio: T)

/**
 * Make a pipeline input in double precision, in SI units.
 * @param sg gas specific gravity (no unit)
 * @param tAvg average gas temperature (K)
 * @param length pipe length (m)
 * @param diameter pipe inner diameter (m)
 * @param p1 inlet pressure (Pa, absolute)
 * @param p2 outlet pressure (Pa, absolute)
 * @param zAvg average compressibility factor (no unit), default 1
 * @param efficiency pipeline efficiency (no unit), default 1
 * @param viscosity gas viscosity (Pa s), default 1e-5
 * @param tStd standard temperature (K), default 288.7
 * @param pStd standard pressure (Pa), default 101325
 * @return the input record
 */
fun pipelineInput(
    sg: Double, tAvg: Double, length: Double, diameter: Double,
    p1: Double, p2: Double, zAvg: Double = 1.0, efficiency: Double = 1.0,
    viscosity: Double = 1.0e-5,
    tStd: Double = 288.7, pStd: Double = 101325.0,
): PipelineInput =
    PipelineInput(
        sg, tAvg, length, diameter, p1, p2, zAvg, efficiency, viscosity, tStd, pStd,
    )

/**
 * Make a pipeline input in float precision, in SI units.
 * @param sg gas specific gravity (no unit)
 * @param tAvg average gas temperature (K)
 * @param length pipe length (m)
 * @param diameter pipe inner diameter (m)
 * @param p1 inlet pressure (Pa, absolute)
 * @param p2 outlet pressure (Pa, absolute)
 * @param zAvg average compressibility factor (no unit), default 1
 * @param efficiency pipeline efficiency (no unit), default 1
 * @param viscosity gas viscosity (Pa s), default 1e-5
 * @param tStd standard temperature (K), default 288.7
 * @param pStd standard pressure (Pa), default 101325
 * @return the input record
 */
fun pipelineInputF32(
    sg: Float, tAvg: Float, length: Float, diameter: Float,
    p1: Float, p2: Float, zAvg: Float = 1.0f, efficiency: Float = 1.0f,
    viscosity: Float = 1.0e-5f,
    tStd: Float = 288.7f, pStd: Float = 101325.0f,
): PipelineInputF32 =
    PipelineInputF32(
        sg, tAvg, length, diameter, p1, p2, zAvg, efficiency, viscosity, tStd, pStd,
    )

/**
 * Computes isentropic temperature ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicTemperatureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.isentropicTemperatureRatio(gamma, mach)
}

/**
 * Computes isentropic temperature ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicTemperatureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.isentropicTemperatureRatio(gamma, mach)
}

/**
 * Computes isentropic pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicPressureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.isentropicPressureRatio(gamma, mach)
}

/**
 * Computes isentropic pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicPressureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.isentropicPressureRatio(gamma, mach)
}

/**
 * Computes isentropic density ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicDensityRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.isentropicDensityRatio(gamma, mach)
}

/**
 * Computes isentropic density ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicDensityRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.isentropicDensityRatio(gamma, mach)
}

/**
 * Computes isentropic area ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicAreaRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.isentropicAreaRatio(gamma, mach)
}

/**
 * Computes isentropic area ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicAreaRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.isentropicAreaRatio(gamma, mach)
}

/**
 * Computes isentropic mach from temperature ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicMachFromTemperatureRatio(gamma: Double = 1.4, ratio: Double): Double {
    return J.isentropicMachFromTemperatureRatio(gamma, ratio)
}

/**
 * Computes isentropic mach from temperature ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicMachFromTemperatureRatio(gamma: Float = 1.4f, ratio: Float): Float {
    return J.isentropicMachFromTemperatureRatio(gamma, ratio)
}

/**
 * Computes isentropic mach from pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicMachFromPressureRatio(gamma: Double = 1.4, ratio: Double): Double {
    return J.isentropicMachFromPressureRatio(gamma, ratio)
}

/**
 * Computes isentropic mach from pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicMachFromPressureRatio(gamma: Float = 1.4f, ratio: Float): Float {
    return J.isentropicMachFromPressureRatio(gamma, ratio)
}

/**
 * Computes isentropic mach from density ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicMachFromDensityRatio(gamma: Double = 1.4, ratio: Double): Double {
    return J.isentropicMachFromDensityRatio(gamma, ratio)
}

/**
 * Computes isentropic mach from density ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicMachFromDensityRatio(gamma: Float = 1.4f, ratio: Float): Float {
    return J.isentropicMachFromDensityRatio(gamma, ratio)
}

/**
 * Computes isentropic mach from area ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @param regime SUBSONIC or SUPERSONIC
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicMachFromAreaRatio(gamma: Double = 1.4, ratio: Double, regime: Int): Double {
    return J.isentropicMachFromAreaRatio(gamma, ratio, regime)
}

/**
 * Computes isentropic mach from area ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @param regime SUBSONIC or SUPERSONIC
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicMachFromAreaRatio(gamma: Float = 1.4f, ratio: Float, regime: Int): Float {
    return J.isentropicMachFromAreaRatio(gamma, ratio, regime)
}

/**
 * Computes normal shock mach in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockMach(gamma: Double = 1.4, mach: Double): Double {
    return J.normalShockMach(gamma, mach)
}

/**
 * Computes normal shock mach in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockMach(gamma: Float = 1.4f, mach: Float): Float {
    return J.normalShockMach(gamma, mach)
}

/**
 * Computes normal shock pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockPressureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.normalShockPressureRatio(gamma, mach)
}

/**
 * Computes normal shock pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockPressureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.normalShockPressureRatio(gamma, mach)
}

/**
 * Computes normal shock density ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockDensityRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.normalShockDensityRatio(gamma, mach)
}

/**
 * Computes normal shock density ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockDensityRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.normalShockDensityRatio(gamma, mach)
}

/**
 * Computes normal shock temperature ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockTemperatureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.normalShockTemperatureRatio(gamma, mach)
}

/**
 * Computes normal shock temperature ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockTemperatureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.normalShockTemperatureRatio(gamma, mach)
}

/**
 * Computes normal shock total pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockTotalPressureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.normalShockTotalPressureRatio(gamma, mach)
}

/**
 * Computes normal shock total pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockTotalPressureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.normalShockTotalPressureRatio(gamma, mach)
}

/**
 * Computes normal shock pitot ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockPitotRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.normalShockPitotRatio(gamma, mach)
}

/**
 * Computes normal shock pitot ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockPitotRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.normalShockPitotRatio(gamma, mach)
}

/**
 * Computes oblique shock deflection in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param beta shock wave angle in radians
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockDeflection(gamma: Double = 1.4, mach: Double, beta: Double): Double {
    return J.obliqueShockDeflection(gamma, mach, beta)
}

/**
 * Computes oblique shock deflection in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param beta shock wave angle in radians
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockDeflection(gamma: Float = 1.4f, mach: Float, beta: Float): Float {
    return J.obliqueShockDeflection(gamma, mach, beta)
}

/**
 * Computes oblique shock downstream mach in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param beta shock wave angle in radians
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockDownstreamMach(gamma: Double = 1.4, mach: Double, beta: Double): Double {
    return J.obliqueShockDownstreamMach(gamma, mach, beta)
}

/**
 * Computes oblique shock downstream mach in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param beta shock wave angle in radians
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockDownstreamMach(gamma: Float = 1.4f, mach: Float, beta: Float): Float {
    return J.obliqueShockDownstreamMach(gamma, mach, beta)
}

/**
 * Computes oblique shock max deflection in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockMaxDeflection(gamma: Double = 1.4, mach: Double): Double {
    return J.obliqueShockMaxDeflection(gamma, mach)
}

/**
 * Computes oblique shock max deflection in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockMaxDeflection(gamma: Float = 1.4f, mach: Float): Float {
    return J.obliqueShockMaxDeflection(gamma, mach)
}

/**
 * Computes oblique shock max deflection wave angle in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockMaxDeflectionWaveAngle(gamma: Double = 1.4, mach: Double): Double {
    return J.obliqueShockMaxDeflectionWaveAngle(gamma, mach)
}

/**
 * Computes oblique shock max deflection wave angle in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockMaxDeflectionWaveAngle(gamma: Float = 1.4f, mach: Float): Float {
    return J.obliqueShockMaxDeflectionWaveAngle(gamma, mach)
}

/**
 * Computes oblique shock sonic wave angle in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockSonicWaveAngle(gamma: Double = 1.4, mach: Double): Double {
    return J.obliqueShockSonicWaveAngle(gamma, mach)
}

/**
 * Computes oblique shock sonic wave angle in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockSonicWaveAngle(gamma: Float = 1.4f, mach: Float): Float {
    return J.obliqueShockSonicWaveAngle(gamma, mach)
}

/**
 * Computes oblique shock sonic deflection in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockSonicDeflection(gamma: Double = 1.4, mach: Double): Double {
    return J.obliqueShockSonicDeflection(gamma, mach)
}

/**
 * Computes oblique shock sonic deflection in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockSonicDeflection(gamma: Float = 1.4f, mach: Float): Float {
    return J.obliqueShockSonicDeflection(gamma, mach)
}

/**
 * Computes prandtl meyer angle in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun prandtlMeyerAngle(gamma: Double = 1.4, mach: Double): Double {
    return J.prandtlMeyerAngle(gamma, mach)
}

/**
 * Computes prandtl meyer angle in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun prandtlMeyerAngle(gamma: Float = 1.4f, mach: Float): Float {
    return J.prandtlMeyerAngle(gamma, mach)
}

/**
 * Computes prandtl meyer max angle in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun prandtlMeyerMaxAngle(gamma: Double = 1.4): Double {
    return J.prandtlMeyerMaxAngle(gamma)
}

/**
 * Computes prandtl meyer max angle in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun prandtlMeyerMaxAngle(gamma: Float = 1.4f): Float {
    return J.prandtlMeyerMaxAngle(gamma)
}

/**
 * Computes prandtl meyer mach in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param nu Prandtl-Meyer angle in radians
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun prandtlMeyerMach(gamma: Double = 1.4, nu: Double): Double {
    return J.prandtlMeyerMach(gamma, nu)
}

/**
 * Computes prandtl meyer mach in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param nu Prandtl-Meyer angle in radians
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun prandtlMeyerMach(gamma: Float = 1.4f, nu: Float): Float {
    return J.prandtlMeyerMach(gamma, nu)
}

/**
 * Computes expansion fan mach in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param turn expansion turn in radians
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun expansionFanMach(gamma: Double = 1.4, mach: Double, turn: Double): Double {
    return J.expansionFanMach(gamma, mach, turn)
}

/**
 * Computes expansion fan mach in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param turn expansion turn in radians
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun expansionFanMach(gamma: Float = 1.4f, mach: Float, turn: Float): Float {
    return J.expansionFanMach(gamma, mach, turn)
}

/**
 * Computes mach angle in double precision.
 * @param mach Mach number (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun machAngle(mach: Double): Double {
    return J.machAngle(mach)
}

/**
 * Computes mach angle in float precision.
 * @param mach Mach number (no unit)
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun machAngle(mach: Float): Float {
    return J.machAngle(mach)
}

/**
 * Computes fanno temperature ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoTemperatureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.fannoTemperatureRatio(gamma, mach)
}

/**
 * Computes fanno temperature ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoTemperatureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.fannoTemperatureRatio(gamma, mach)
}

/**
 * Computes fanno pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoPressureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.fannoPressureRatio(gamma, mach)
}

/**
 * Computes fanno pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoPressureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.fannoPressureRatio(gamma, mach)
}

/**
 * Computes fanno density ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoDensityRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.fannoDensityRatio(gamma, mach)
}

/**
 * Computes fanno density ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoDensityRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.fannoDensityRatio(gamma, mach)
}

/**
 * Computes fanno velocity ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoVelocityRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.fannoVelocityRatio(gamma, mach)
}

/**
 * Computes fanno velocity ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoVelocityRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.fannoVelocityRatio(gamma, mach)
}

/**
 * Computes fanno total pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoTotalPressureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.fannoTotalPressureRatio(gamma, mach)
}

/**
 * Computes fanno total pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoTotalPressureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.fannoTotalPressureRatio(gamma, mach)
}

/**
 * Computes fanno friction parameter in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoFrictionParameter(gamma: Double = 1.4, mach: Double): Double {
    return J.fannoFrictionParameter(gamma, mach)
}

/**
 * Computes fanno friction parameter in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoFrictionParameter(gamma: Float = 1.4f, mach: Float): Float {
    return J.fannoFrictionParameter(gamma, mach)
}

/**
 * Computes rayleigh pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighPressureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.rayleighPressureRatio(gamma, mach)
}

/**
 * Computes rayleigh pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighPressureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.rayleighPressureRatio(gamma, mach)
}

/**
 * Computes rayleigh temperature ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighTemperatureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.rayleighTemperatureRatio(gamma, mach)
}

/**
 * Computes rayleigh temperature ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighTemperatureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.rayleighTemperatureRatio(gamma, mach)
}

/**
 * Computes rayleigh density ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighDensityRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.rayleighDensityRatio(gamma, mach)
}

/**
 * Computes rayleigh density ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighDensityRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.rayleighDensityRatio(gamma, mach)
}

/**
 * Computes rayleigh velocity ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighVelocityRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.rayleighVelocityRatio(gamma, mach)
}

/**
 * Computes rayleigh velocity ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighVelocityRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.rayleighVelocityRatio(gamma, mach)
}

/**
 * Computes rayleigh total temperature ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighTotalTemperatureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.rayleighTotalTemperatureRatio(gamma, mach)
}

/**
 * Computes rayleigh total temperature ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighTotalTemperatureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.rayleighTotalTemperatureRatio(gamma, mach)
}

/**
 * Computes rayleigh total pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighTotalPressureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.rayleighTotalPressureRatio(gamma, mach)
}

/**
 * Computes rayleigh total pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighTotalPressureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.rayleighTotalPressureRatio(gamma, mach)
}

/**
 * Computes normal shock mach from pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockMachFromPressureRatio(gamma: Double = 1.4, ratio: Double): Double {
    return J.normalShockMachFromPressureRatio(gamma, ratio)
}

/**
 * Computes normal shock mach from pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockMachFromPressureRatio(gamma: Float = 1.4f, ratio: Float): Float {
    return J.normalShockMachFromPressureRatio(gamma, ratio)
}

/**
 * Computes normal shock mach from density ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockMachFromDensityRatio(gamma: Double = 1.4, ratio: Double): Double {
    return J.normalShockMachFromDensityRatio(gamma, ratio)
}

/**
 * Computes normal shock mach from density ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockMachFromDensityRatio(gamma: Float = 1.4f, ratio: Float): Float {
    return J.normalShockMachFromDensityRatio(gamma, ratio)
}

/**
 * Computes normal shock mach from temperature ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockMachFromTemperatureRatio(gamma: Double = 1.4, ratio: Double): Double {
    return J.normalShockMachFromTemperatureRatio(gamma, ratio)
}

/**
 * Computes normal shock mach from temperature ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockMachFromTemperatureRatio(gamma: Float = 1.4f, ratio: Float): Float {
    return J.normalShockMachFromTemperatureRatio(gamma, ratio)
}

/**
 * Computes normal shock mach from total pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockMachFromTotalPressureRatio(gamma: Double = 1.4, ratio: Double): Double {
    return J.normalShockMachFromTotalPressureRatio(gamma, ratio)
}

/**
 * Computes normal shock mach from total pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockMachFromTotalPressureRatio(gamma: Float = 1.4f, ratio: Float): Float {
    return J.normalShockMachFromTotalPressureRatio(gamma, ratio)
}

/**
 * Computes normal shock mach from downstream mach in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach2 downstream Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockMachFromDownstreamMach(gamma: Double = 1.4, mach2: Double): Double {
    return J.normalShockMachFromDownstreamMach(gamma, mach2)
}

/**
 * Computes normal shock mach from downstream mach in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach2 downstream Mach number (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun normalShockMachFromDownstreamMach(gamma: Float = 1.4f, mach2: Float): Float {
    return J.normalShockMachFromDownstreamMach(gamma, mach2)
}

/**
 * Computes fanno mach from temperature ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoMachFromTemperatureRatio(gamma: Double = 1.4, ratio: Double): Double {
    return J.fannoMachFromTemperatureRatio(gamma, ratio)
}

/**
 * Computes fanno mach from temperature ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoMachFromTemperatureRatio(gamma: Float = 1.4f, ratio: Float): Float {
    return J.fannoMachFromTemperatureRatio(gamma, ratio)
}

/**
 * Computes fanno mach from pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoMachFromPressureRatio(gamma: Double = 1.4, ratio: Double): Double {
    return J.fannoMachFromPressureRatio(gamma, ratio)
}

/**
 * Computes fanno mach from pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoMachFromPressureRatio(gamma: Float = 1.4f, ratio: Float): Float {
    return J.fannoMachFromPressureRatio(gamma, ratio)
}

/**
 * Computes rayleigh mach from pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighMachFromPressureRatio(gamma: Double = 1.4, ratio: Double): Double {
    return J.rayleighMachFromPressureRatio(gamma, ratio)
}

/**
 * Computes rayleigh mach from pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighMachFromPressureRatio(gamma: Float = 1.4f, ratio: Float): Float {
    return J.rayleighMachFromPressureRatio(gamma, ratio)
}

/**
 * Computes fanno mach from friction parameter in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param value friction parameter (no unit)
 * @param regime SUBSONIC or SUPERSONIC
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoMachFromFrictionParameter(gamma: Double = 1.4, value: Double, regime: Int): Double {
    return J.fannoMachFromFrictionParameter(gamma, value, regime)
}

/**
 * Computes fanno mach from friction parameter in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param value friction parameter (no unit)
 * @param regime SUBSONIC or SUPERSONIC
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoMachFromFrictionParameter(gamma: Float = 1.4f, value: Float, regime: Int): Float {
    return J.fannoMachFromFrictionParameter(gamma, value, regime)
}

/**
 * Computes fanno mach from total pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @param regime SUBSONIC or SUPERSONIC
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoMachFromTotalPressureRatio(gamma: Double = 1.4, ratio: Double, regime: Int): Double {
    return J.fannoMachFromTotalPressureRatio(gamma, ratio, regime)
}

/**
 * Computes fanno mach from total pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @param regime SUBSONIC or SUPERSONIC
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun fannoMachFromTotalPressureRatio(gamma: Float = 1.4f, ratio: Float, regime: Int): Float {
    return J.fannoMachFromTotalPressureRatio(gamma, ratio, regime)
}

/**
 * Computes rayleigh mach from total temperature ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @param regime SUBSONIC or SUPERSONIC
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighMachFromTotalTemperatureRatio(gamma: Double = 1.4, ratio: Double, regime: Int): Double {
    return J.rayleighMachFromTotalTemperatureRatio(gamma, ratio, regime)
}

/**
 * Computes rayleigh mach from total temperature ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @param regime SUBSONIC or SUPERSONIC
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighMachFromTotalTemperatureRatio(gamma: Float = 1.4f, ratio: Float, regime: Int): Float {
    return J.rayleighMachFromTotalTemperatureRatio(gamma, ratio, regime)
}

/**
 * Computes rayleigh mach from total pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @param regime SUBSONIC or SUPERSONIC
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighMachFromTotalPressureRatio(gamma: Double = 1.4, ratio: Double, regime: Int): Double {
    return J.rayleighMachFromTotalPressureRatio(gamma, ratio, regime)
}

/**
 * Computes rayleigh mach from total pressure ratio in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param ratio input ratio (no unit)
 * @param regime SUBSONIC or SUPERSONIC
 * @return computed value (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun rayleighMachFromTotalPressureRatio(gamma: Float = 1.4f, ratio: Float, regime: Int): Float {
    return J.rayleighMachFromTotalPressureRatio(gamma, ratio, regime)
}

/**
 * Computes oblique shock wave angle in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param theta flow deflection in radians
 * @param branch WEAK or STRONG
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockWaveAngle(gamma: Double = 1.4, mach: Double, theta: Double, branch: Int): Double {
    return J.obliqueShockWaveAngle(gamma, mach, theta, branch)
}

/**
 * Computes oblique shock wave angle in float precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param theta flow deflection in radians
 * @param branch WEAK or STRONG
 * @return angle in radians
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockWaveAngle(gamma: Float = 1.4f, mach: Float, theta: Float, branch: Int): Float {
    return J.obliqueShockWaveAngle(gamma, mach, theta, branch)
}

/**
 * Decode a C status.
 * @param code encoded C status
 * @return the error kind
 */
fun errorKind(code: Int): com.ricemath.fluidcompressible.FluidCompressibleException.Kind {
    return J.errorKind(code)
}

/**
 * Get a native error name.
 * @param code encoded C status
 * @return static name copied to Java
 */
fun errorKindName(code: Int): String {
    return J.errorKindName(code)
}

/**
 * Get a native status name.
 * @param status encoded C status
 * @return static name copied to Java
 */
fun statusName(status: Int): String {
    return J.statusName(status)
}

/**
 * Get the native library version.
 * @return version text
 */
fun version(): String {
    return J.version()
}

/**
 * Computes conical shock flow taylor maccoll in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param beta shock wave angle (radian)
 * @return 3 numbers in this order: cone angle (radian), surface Mach number, pressure ratio p_cone/p1
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun conicalShockFlowTaylorMaccoll(gamma: Double = 1.4, mach: Double, beta: Double): ConicalShockFlowTaylorMaccollResult<Double> {
    val r = J.conicalShockFlowTaylorMaccoll(gamma, mach, beta)
    return ConicalShockFlowTaylorMaccollResult<Double>(r[0], r[1], r[2])
}

/**
 * Computes conical shock flow taylor maccoll in float precision. See the double form for the units.
 * @param gamma input value, as in the double form
 * @param mach input value, as in the double form
 * @param beta input value, as in the double form
 * @return computed values
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun conicalShockFlowTaylorMaccoll(gamma: Float = 1.4f, mach: Float, beta: Float): ConicalShockFlowTaylorMaccollResult<Float> {
    val r = J.conicalShockFlowTaylorMaccoll(gamma, mach, beta)
    return ConicalShockFlowTaylorMaccollResult<Float>(r[0], r[1], r[2])
}

/**
 * Computes conical shock max cone angle taylor maccoll in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun conicalShockMaxConeAngleTaylorMaccoll(gamma: Double = 1.4, mach: Double): Double {
    return J.conicalShockMaxConeAngleTaylorMaccoll(gamma, mach)
}

/**
 * Computes conical shock max cone angle taylor maccoll in float precision. See the double form for the units.
 * @param gamma input value, as in the double form
 * @param mach input value, as in the double form
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun conicalShockMaxConeAngleTaylorMaccoll(gamma: Float = 1.4f, mach: Float): Float {
    return J.conicalShockMaxConeAngleTaylorMaccoll(gamma, mach)
}

/**
 * Computes conical shock wave angle taylor maccoll in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param theta cone angle (radian)
 * @param branch shock branch code, WEAK or STRONG
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun conicalShockWaveAngleTaylorMaccoll(gamma: Double = 1.4, mach: Double, theta: Double, branch: Int): Double {
    return J.conicalShockWaveAngleTaylorMaccoll(gamma, mach, theta, branch)
}

/**
 * Computes conical shock wave angle taylor maccoll in float precision. See the double form for the units.
 * @param gamma input value, as in the double form
 * @param mach input value, as in the double form
 * @param theta input value, as in the double form
 * @param branch input value, as in the double form
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun conicalShockWaveAngleTaylorMaccoll(gamma: Float = 1.4f, mach: Float, theta: Float, branch: Int): Float {
    return J.conicalShockWaveAngleTaylorMaccoll(gamma, mach, theta, branch)
}

/**
 * Computes shock polar velocity in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param beta shock wave angle (radian)
 * @return 2 numbers in this order: u/V1, v/V1
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun shockPolarVelocity(gamma: Double = 1.4, mach: Double, beta: Double): ShockPolarVelocityResult<Double> {
    val r = J.shockPolarVelocity(gamma, mach, beta)
    return ShockPolarVelocityResult<Double>(r[0], r[1])
}

/**
 * Computes shock polar velocity in float precision. See the double form for the units.
 * @param gamma input value, as in the double form
 * @param mach input value, as in the double form
 * @param beta input value, as in the double form
 * @return computed values
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun shockPolarVelocity(gamma: Float = 1.4f, mach: Float, beta: Float): ShockPolarVelocityResult<Float> {
    val r = J.shockPolarVelocity(gamma, mach, beta)
    return ShockPolarVelocityResult<Float>(r[0], r[1])
}

/**
 * Computes shock polar pressure in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param beta shock wave angle (radian)
 * @return 2 numbers in this order: deflection (radian), pressure ratio p2/p1
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun shockPolarPressure(gamma: Double = 1.4, mach: Double, beta: Double): ShockPolarPressureResult<Double> {
    val r = J.shockPolarPressure(gamma, mach, beta)
    return ShockPolarPressureResult<Double>(r[0], r[1])
}

/**
 * Computes shock polar pressure in float precision. See the double form for the units.
 * @param gamma input value, as in the double form
 * @param mach input value, as in the double form
 * @param beta input value, as in the double form
 * @return computed values
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun shockPolarPressure(gamma: Float = 1.4f, mach: Float, beta: Float): ShockPolarPressureResult<Float> {
    val r = J.shockPolarPressure(gamma, mach, beta)
    return ShockPolarPressureResult<Float>(r[0], r[1])
}

/**
 * Computes oblique shock regular reflection in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @param beta shock wave angle (radian)
 * @param branch shock branch code, WEAK or STRONG
 * @return 6 numbers in this order: deflection (radian), intermediate Mach number, reflected wave angle (radian), wall angle (radian), downstream Mach number, pressure ratio p3/p1
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockRegularReflection(gamma: Double = 1.4, mach: Double, beta: Double, branch: Int): ObliqueShockRegularReflectionResult<Double> {
    val r = J.obliqueShockRegularReflection(gamma, mach, beta, branch)
    return ObliqueShockRegularReflectionResult<Double>(r[0], r[1], r[2], r[3], r[4], r[5])
}

/**
 * Computes oblique shock regular reflection in float precision. See the double form for the units.
 * @param gamma input value, as in the double form
 * @param mach input value, as in the double form
 * @param beta input value, as in the double form
 * @param branch input value, as in the double form
 * @return computed values
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun obliqueShockRegularReflection(gamma: Float = 1.4f, mach: Float, beta: Float, branch: Int): ObliqueShockRegularReflectionResult<Float> {
    val r = J.obliqueShockRegularReflection(gamma, mach, beta, branch)
    return ObliqueShockRegularReflectionResult<Float>(r[0], r[1], r[2], r[3], r[4], r[5])
}

/**
 * Computes end wall reflected shock pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param mach Mach number (no unit)
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun endWallReflectedShockPressureRatio(gamma: Double = 1.4, mach: Double): Double {
    return J.endWallReflectedShockPressureRatio(gamma, mach)
}

/**
 * Computes end wall reflected shock pressure ratio in float precision. See the double form for the units.
 * @param gamma input value, as in the double form
 * @param mach input value, as in the double form
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun endWallReflectedShockPressureRatio(gamma: Float = 1.4f, mach: Float): Float {
    return J.endWallReflectedShockPressureRatio(gamma, mach)
}

/**
 * Computes vibrational gamma in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param thetaV vibrational temperature (K)
 * @param temperature static temperature (K)
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun vibrationalGamma(gamma: Double = 1.4, thetaV: Double, temperature: Double): Double {
    return J.vibrationalGamma(gamma, thetaV, temperature)
}

/**
 * Computes vibrational gamma in float precision. See the double form for the units.
 * @param gamma input value, as in the double form
 * @param thetaV input value, as in the double form
 * @param temperature input value, as in the double form
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun vibrationalGamma(gamma: Float = 1.4f, thetaV: Float, temperature: Float): Float {
    return J.vibrationalGamma(gamma, thetaV, temperature)
}

/**
 * Computes vibrational isentropic mach in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param thetaV vibrational temperature (K)
 * @param totalTemperature total temperature (K)
 * @param temperature static temperature (K)
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun vibrationalIsentropicMach(gamma: Double = 1.4, thetaV: Double, totalTemperature: Double, temperature: Double): Double {
    return J.vibrationalIsentropicMach(gamma, thetaV, totalTemperature, temperature)
}

/**
 * Computes vibrational isentropic mach in float precision. See the double form for the units.
 * @param gamma input value, as in the double form
 * @param thetaV input value, as in the double form
 * @param totalTemperature input value, as in the double form
 * @param temperature input value, as in the double form
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun vibrationalIsentropicMach(gamma: Float = 1.4f, thetaV: Float, totalTemperature: Float, temperature: Float): Float {
    return J.vibrationalIsentropicMach(gamma, thetaV, totalTemperature, temperature)
}

/**
 * Computes vibrational isentropic pressure ratio in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param thetaV vibrational temperature (K)
 * @param totalTemperature total temperature (K)
 * @param temperature static temperature (K)
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun vibrationalIsentropicPressureRatio(gamma: Double = 1.4, thetaV: Double, totalTemperature: Double, temperature: Double): Double {
    return J.vibrationalIsentropicPressureRatio(gamma, thetaV, totalTemperature, temperature)
}

/**
 * Computes vibrational isentropic pressure ratio in float precision. See the double form for the units.
 * @param gamma input value, as in the double form
 * @param thetaV input value, as in the double form
 * @param totalTemperature input value, as in the double form
 * @param temperature input value, as in the double form
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun vibrationalIsentropicPressureRatio(gamma: Float = 1.4f, thetaV: Float, totalTemperature: Float, temperature: Float): Float {
    return J.vibrationalIsentropicPressureRatio(gamma, thetaV, totalTemperature, temperature)
}

/**
 * Computes vibrational normal shock in double precision.
 * @param gamma ratio of specific heats, finite and greater than one (no unit)
 * @param thetaV vibrational temperature (K)
 * @param mach Mach number (no unit)
 * @param temperature static temperature (K)
 * @return 3 numbers in this order: pressure ratio, density ratio, temperature ratio
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun vibrationalNormalShock(gamma: Double = 1.4, thetaV: Double, mach: Double, temperature: Double): VibrationalNormalShockResult<Double> {
    val r = J.vibrationalNormalShock(gamma, thetaV, mach, temperature)
    return VibrationalNormalShockResult<Double>(r[0], r[1], r[2])
}

/**
 * Computes vibrational normal shock in float precision. See the double form for the units.
 * @param gamma input value, as in the double form
 * @param thetaV input value, as in the double form
 * @param mach input value, as in the double form
 * @param temperature input value, as in the double form
 * @return computed values
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun vibrationalNormalShock(gamma: Float = 1.4f, thetaV: Float, mach: Float, temperature: Float): VibrationalNormalShockResult<Float> {
    val r = J.vibrationalNormalShock(gamma, thetaV, mach, temperature)
    return VibrationalNormalShockResult<Float>(r[0], r[1], r[2])
}

/**
 * Computes isothermal choke pressure ratio in double precision.
 * @param loss friction loss f L / D (no unit)
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isothermalChokePressureRatio(loss: Double): Double {
    return J.isothermalChokePressureRatio(loss)
}

/**
 * Computes isothermal choke pressure ratio in float precision. See the double form for the units.
 * @param loss input value, as in the double form
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isothermalChokePressureRatio(loss: Float): Float {
    return J.isothermalChokePressureRatio(loss)
}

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
fun isothermalMassFlux(p1: Double, p2: Double, temperature: Double, gasConstant: Double, frictionFactor: Double, length: Double, diameter: Double): IsothermalMassFluxResult<Double> {
    val r = J.isothermalMassFlux(p1, p2, temperature, gasConstant, frictionFactor, length, diameter)
    return IsothermalMassFluxResult<Double>(r[0], r[1], r[2])
}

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
fun isothermalMassFlux(p1: Float, p2: Float, temperature: Float, gasConstant: Float, frictionFactor: Float, length: Float, diameter: Float): IsothermalMassFluxResult<Float> {
    val r = J.isothermalMassFlux(p1, p2, temperature, gasConstant, frictionFactor, length, diameter)
    return IsothermalMassFluxResult<Float>(r[0], r[1], r[2])
}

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
fun isothermalOutletPressure(p1: Double, massFlux: Double, temperature: Double, gasConstant: Double, frictionFactor: Double, length: Double, diameter: Double): Double {
    return J.isothermalOutletPressure(p1, massFlux, temperature, gasConstant, frictionFactor, length, diameter)
}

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
fun isothermalOutletPressure(p1: Float, massFlux: Float, temperature: Float, gasConstant: Float, frictionFactor: Float, length: Float, diameter: Float): Float {
    return J.isothermalOutletPressure(p1, massFlux, temperature, gasConstant, frictionFactor, length, diameter)
}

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
fun isothermalInletPressure(p2: Double, massFlux: Double, temperature: Double, gasConstant: Double, frictionFactor: Double, length: Double, diameter: Double): Double {
    return J.isothermalInletPressure(p2, massFlux, temperature, gasConstant, frictionFactor, length, diameter)
}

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
fun isothermalInletPressure(p2: Float, massFlux: Float, temperature: Float, gasConstant: Float, frictionFactor: Float, length: Float, diameter: Float): Float {
    return J.isothermalInletPressure(p2, massFlux, temperature, gasConstant, frictionFactor, length, diameter)
}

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
fun adiabaticMassFlux(gamma: Double = 1.4, p1: Double, t1: Double, p2: Double, gasConstant: Double, loss: Double): AdiabaticMassFluxResult<Double> {
    val r = J.adiabaticMassFlux(gamma, p1, t1, p2, gasConstant, loss)
    return AdiabaticMassFluxResult<Double>(r[0], r[1], r[2], r[3], r[4], r[5])
}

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
fun adiabaticMassFlux(gamma: Float = 1.4f, p1: Float, t1: Float, p2: Float, gasConstant: Float, loss: Float): AdiabaticMassFluxResult<Float> {
    val r = J.adiabaticMassFlux(gamma, p1, t1, p2, gasConstant, loss)
    return AdiabaticMassFluxResult<Float>(r[0], r[1], r[2], r[3], r[4], r[5])
}

/**
 * Computes volumetric flow at reference in double precision.
 * @param massFlow mass flow (kg/s)
 * @param gasConstant gas constant (J/(kg K))
 * @param referencePressure reference pressure (Pa)
 * @param referenceTemperature reference temperature (K)
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun volumetricFlowAtReference(massFlow: Double, gasConstant: Double, referencePressure: Double, referenceTemperature: Double): Double {
    return J.volumetricFlowAtReference(massFlow, gasConstant, referencePressure, referenceTemperature)
}

/**
 * Computes volumetric flow at reference in float precision. See the double form for the units.
 * @param massFlow input value, as in the double form
 * @param gasConstant input value, as in the double form
 * @param referencePressure input value, as in the double form
 * @param referenceTemperature input value, as in the double form
 * @return computed value
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun volumetricFlowAtReference(massFlow: Float, gasConstant: Float, referencePressure: Float, referenceTemperature: Float): Float {
    return J.volumetricFlowAtReference(massFlow, gasConstant, referencePressure, referenceTemperature)
}

/**
 * Computes isentropicTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun isentropicTemperatureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.isentropicTemperatureRatio(gamma, mach)
}

/**
 * Computes isentropicTemperatureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun isentropicTemperatureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.isentropicTemperatureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes isentropicPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun isentropicPressureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.isentropicPressureRatio(gamma, mach)
}

/**
 * Computes isentropicPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun isentropicPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.isentropicPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes isentropicDensityRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun isentropicDensityRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.isentropicDensityRatio(gamma, mach)
}

/**
 * Computes isentropicDensityRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun isentropicDensityRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.isentropicDensityRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes isentropicAreaRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun isentropicAreaRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.isentropicAreaRatio(gamma, mach)
}

/**
 * Computes isentropicAreaRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun isentropicAreaRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.isentropicAreaRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes isentropicMachFromTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun isentropicMachFromTemperatureRatio(gamma: Measured, ratio: Measured): Uncertain {
    return J.isentropicMachFromTemperatureRatio(gamma, ratio)
}

/**
 * Computes isentropicMachFromTemperatureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun isentropicMachFromTemperatureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.isentropicMachFromTemperatureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes isentropicMachFromPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun isentropicMachFromPressureRatio(gamma: Measured, ratio: Measured): Uncertain {
    return J.isentropicMachFromPressureRatio(gamma, ratio)
}

/**
 * Computes isentropicMachFromPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun isentropicMachFromPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.isentropicMachFromPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes isentropicMachFromDensityRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun isentropicMachFromDensityRatio(gamma: Measured, ratio: Measured): Uncertain {
    return J.isentropicMachFromDensityRatio(gamma, ratio)
}

/**
 * Computes isentropicMachFromDensityRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun isentropicMachFromDensityRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.isentropicMachFromDensityRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes isentropicMachFromAreaRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @param regime explicit branch or regime code, as in the plain call (never uncertain)
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun isentropicMachFromAreaRatio(gamma: Measured, ratio: Measured, regime: Int): Uncertain {
    return J.isentropicMachFromAreaRatio(gamma, ratio, regime)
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
fun isentropicMachFromAreaRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null, regime: Int): Uncertain {
    return J.isentropicMachFromAreaRatioPropagate(values, stdDevs, correlation, regime)
}

/**
 * Computes normalShockMach from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun normalShockMach(gamma: Measured, mach: Measured): Uncertain {
    return J.normalShockMach(gamma, mach)
}

/**
 * Computes normalShockMach from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun normalShockMachPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.normalShockMachPropagate(values, stdDevs, correlation)
}

/**
 * Computes normalShockPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun normalShockPressureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.normalShockPressureRatio(gamma, mach)
}

/**
 * Computes normalShockPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun normalShockPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.normalShockPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes normalShockDensityRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun normalShockDensityRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.normalShockDensityRatio(gamma, mach)
}

/**
 * Computes normalShockDensityRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun normalShockDensityRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.normalShockDensityRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes normalShockTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun normalShockTemperatureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.normalShockTemperatureRatio(gamma, mach)
}

/**
 * Computes normalShockTemperatureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun normalShockTemperatureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.normalShockTemperatureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes normalShockTotalPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun normalShockTotalPressureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.normalShockTotalPressureRatio(gamma, mach)
}

/**
 * Computes normalShockTotalPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun normalShockTotalPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.normalShockTotalPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes normalShockPitotRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun normalShockPitotRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.normalShockPitotRatio(gamma, mach)
}

/**
 * Computes normalShockPitotRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun normalShockPitotRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.normalShockPitotRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes obliqueShockDeflection from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @param beta measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun obliqueShockDeflection(gamma: Measured, mach: Measured, beta: Measured): Uncertain {
    return J.obliqueShockDeflection(gamma, mach, beta)
}

/**
 * Computes obliqueShockDeflection from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun obliqueShockDeflectionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.obliqueShockDeflectionPropagate(values, stdDevs, correlation)
}

/**
 * Computes obliqueShockDownstreamMach from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @param beta measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun obliqueShockDownstreamMach(gamma: Measured, mach: Measured, beta: Measured): Uncertain {
    return J.obliqueShockDownstreamMach(gamma, mach, beta)
}

/**
 * Computes obliqueShockDownstreamMach from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun obliqueShockDownstreamMachPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.obliqueShockDownstreamMachPropagate(values, stdDevs, correlation)
}

/**
 * Computes obliqueShockMaxDeflection from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun obliqueShockMaxDeflection(gamma: Measured, mach: Measured): Uncertain {
    return J.obliqueShockMaxDeflection(gamma, mach)
}

/**
 * Computes obliqueShockMaxDeflection from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun obliqueShockMaxDeflectionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.obliqueShockMaxDeflectionPropagate(values, stdDevs, correlation)
}

/**
 * Computes obliqueShockMaxDeflectionWaveAngle from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun obliqueShockMaxDeflectionWaveAngle(gamma: Measured, mach: Measured): Uncertain {
    return J.obliqueShockMaxDeflectionWaveAngle(gamma, mach)
}

/**
 * Computes obliqueShockMaxDeflectionWaveAngle from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun obliqueShockMaxDeflectionWaveAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.obliqueShockMaxDeflectionWaveAnglePropagate(values, stdDevs, correlation)
}

/**
 * Computes obliqueShockSonicWaveAngle from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun obliqueShockSonicWaveAngle(gamma: Measured, mach: Measured): Uncertain {
    return J.obliqueShockSonicWaveAngle(gamma, mach)
}

/**
 * Computes obliqueShockSonicWaveAngle from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun obliqueShockSonicWaveAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.obliqueShockSonicWaveAnglePropagate(values, stdDevs, correlation)
}

/**
 * Computes obliqueShockSonicDeflection from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun obliqueShockSonicDeflection(gamma: Measured, mach: Measured): Uncertain {
    return J.obliqueShockSonicDeflection(gamma, mach)
}

/**
 * Computes obliqueShockSonicDeflection from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun obliqueShockSonicDeflectionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.obliqueShockSonicDeflectionPropagate(values, stdDevs, correlation)
}

/**
 * Computes prandtlMeyerAngle from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun prandtlMeyerAngle(gamma: Measured, mach: Measured): Uncertain {
    return J.prandtlMeyerAngle(gamma, mach)
}

/**
 * Computes prandtlMeyerAngle from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun prandtlMeyerAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.prandtlMeyerAnglePropagate(values, stdDevs, correlation)
}

/**
 * Computes prandtlMeyerMaxAngle from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun prandtlMeyerMaxAngle(gamma: Measured): Uncertain {
    return J.prandtlMeyerMaxAngle(gamma)
}

/**
 * Computes prandtlMeyerMaxAngle from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun prandtlMeyerMaxAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.prandtlMeyerMaxAnglePropagate(values, stdDevs, correlation)
}

/**
 * Computes prandtlMeyerMach from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param nu measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun prandtlMeyerMach(gamma: Measured, nu: Measured): Uncertain {
    return J.prandtlMeyerMach(gamma, nu)
}

/**
 * Computes prandtlMeyerMach from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun prandtlMeyerMachPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.prandtlMeyerMachPropagate(values, stdDevs, correlation)
}

/**
 * Computes expansionFanMach from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @param turn measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun expansionFanMach(gamma: Measured, mach: Measured, turn: Measured): Uncertain {
    return J.expansionFanMach(gamma, mach, turn)
}

/**
 * Computes expansionFanMach from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun expansionFanMachPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.expansionFanMachPropagate(values, stdDevs, correlation)
}

/**
 * Computes machAngle from measured inputs with native uncertainty propagation; independent inputs.
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun machAngle(mach: Measured): Uncertain {
    return J.machAngle(mach)
}

/**
 * Computes machAngle from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun machAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.machAnglePropagate(values, stdDevs, correlation)
}

/**
 * Computes fannoTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun fannoTemperatureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.fannoTemperatureRatio(gamma, mach)
}

/**
 * Computes fannoTemperatureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun fannoTemperatureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.fannoTemperatureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes fannoPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun fannoPressureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.fannoPressureRatio(gamma, mach)
}

/**
 * Computes fannoPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun fannoPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.fannoPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes fannoDensityRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun fannoDensityRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.fannoDensityRatio(gamma, mach)
}

/**
 * Computes fannoDensityRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun fannoDensityRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.fannoDensityRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes fannoVelocityRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun fannoVelocityRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.fannoVelocityRatio(gamma, mach)
}

/**
 * Computes fannoVelocityRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun fannoVelocityRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.fannoVelocityRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes fannoTotalPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun fannoTotalPressureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.fannoTotalPressureRatio(gamma, mach)
}

/**
 * Computes fannoTotalPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun fannoTotalPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.fannoTotalPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes fannoFrictionParameter from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun fannoFrictionParameter(gamma: Measured, mach: Measured): Uncertain {
    return J.fannoFrictionParameter(gamma, mach)
}

/**
 * Computes fannoFrictionParameter from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun fannoFrictionParameterPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.fannoFrictionParameterPropagate(values, stdDevs, correlation)
}

/**
 * Computes rayleighPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun rayleighPressureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.rayleighPressureRatio(gamma, mach)
}

/**
 * Computes rayleighPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun rayleighPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.rayleighPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes rayleighTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun rayleighTemperatureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.rayleighTemperatureRatio(gamma, mach)
}

/**
 * Computes rayleighTemperatureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun rayleighTemperatureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.rayleighTemperatureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes rayleighDensityRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun rayleighDensityRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.rayleighDensityRatio(gamma, mach)
}

/**
 * Computes rayleighDensityRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun rayleighDensityRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.rayleighDensityRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes rayleighVelocityRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun rayleighVelocityRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.rayleighVelocityRatio(gamma, mach)
}

/**
 * Computes rayleighVelocityRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun rayleighVelocityRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.rayleighVelocityRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes rayleighTotalTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun rayleighTotalTemperatureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.rayleighTotalTemperatureRatio(gamma, mach)
}

/**
 * Computes rayleighTotalTemperatureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun rayleighTotalTemperatureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.rayleighTotalTemperatureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes rayleighTotalPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun rayleighTotalPressureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.rayleighTotalPressureRatio(gamma, mach)
}

/**
 * Computes rayleighTotalPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun rayleighTotalPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.rayleighTotalPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes normalShockMachFromPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun normalShockMachFromPressureRatio(gamma: Measured, ratio: Measured): Uncertain {
    return J.normalShockMachFromPressureRatio(gamma, ratio)
}

/**
 * Computes normalShockMachFromPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun normalShockMachFromPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.normalShockMachFromPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes normalShockMachFromDensityRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun normalShockMachFromDensityRatio(gamma: Measured, ratio: Measured): Uncertain {
    return J.normalShockMachFromDensityRatio(gamma, ratio)
}

/**
 * Computes normalShockMachFromDensityRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun normalShockMachFromDensityRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.normalShockMachFromDensityRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes normalShockMachFromTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun normalShockMachFromTemperatureRatio(gamma: Measured, ratio: Measured): Uncertain {
    return J.normalShockMachFromTemperatureRatio(gamma, ratio)
}

/**
 * Computes normalShockMachFromTemperatureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun normalShockMachFromTemperatureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.normalShockMachFromTemperatureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes normalShockMachFromTotalPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun normalShockMachFromTotalPressureRatio(gamma: Measured, ratio: Measured): Uncertain {
    return J.normalShockMachFromTotalPressureRatio(gamma, ratio)
}

/**
 * Computes normalShockMachFromTotalPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun normalShockMachFromTotalPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.normalShockMachFromTotalPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes normalShockMachFromDownstreamMach from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach2 measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun normalShockMachFromDownstreamMach(gamma: Measured, mach2: Measured): Uncertain {
    return J.normalShockMachFromDownstreamMach(gamma, mach2)
}

/**
 * Computes normalShockMachFromDownstreamMach from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun normalShockMachFromDownstreamMachPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.normalShockMachFromDownstreamMachPropagate(values, stdDevs, correlation)
}

/**
 * Computes fannoMachFromTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun fannoMachFromTemperatureRatio(gamma: Measured, ratio: Measured): Uncertain {
    return J.fannoMachFromTemperatureRatio(gamma, ratio)
}

/**
 * Computes fannoMachFromTemperatureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun fannoMachFromTemperatureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.fannoMachFromTemperatureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes fannoMachFromPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun fannoMachFromPressureRatio(gamma: Measured, ratio: Measured): Uncertain {
    return J.fannoMachFromPressureRatio(gamma, ratio)
}

/**
 * Computes fannoMachFromPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun fannoMachFromPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.fannoMachFromPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes rayleighMachFromPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun rayleighMachFromPressureRatio(gamma: Measured, ratio: Measured): Uncertain {
    return J.rayleighMachFromPressureRatio(gamma, ratio)
}

/**
 * Computes rayleighMachFromPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun rayleighMachFromPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.rayleighMachFromPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes fannoMachFromFrictionParameter from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param value measured input, same position as in the plain call
 * @param regime explicit branch or regime code, as in the plain call (never uncertain)
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun fannoMachFromFrictionParameter(gamma: Measured, value: Measured, regime: Int): Uncertain {
    return J.fannoMachFromFrictionParameter(gamma, value, regime)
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
fun fannoMachFromFrictionParameterPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null, regime: Int): Uncertain {
    return J.fannoMachFromFrictionParameterPropagate(values, stdDevs, correlation, regime)
}

/**
 * Computes fannoMachFromTotalPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @param regime explicit branch or regime code, as in the plain call (never uncertain)
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun fannoMachFromTotalPressureRatio(gamma: Measured, ratio: Measured, regime: Int): Uncertain {
    return J.fannoMachFromTotalPressureRatio(gamma, ratio, regime)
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
fun fannoMachFromTotalPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null, regime: Int): Uncertain {
    return J.fannoMachFromTotalPressureRatioPropagate(values, stdDevs, correlation, regime)
}

/**
 * Computes rayleighMachFromTotalTemperatureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @param regime explicit branch or regime code, as in the plain call (never uncertain)
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun rayleighMachFromTotalTemperatureRatio(gamma: Measured, ratio: Measured, regime: Int): Uncertain {
    return J.rayleighMachFromTotalTemperatureRatio(gamma, ratio, regime)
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
fun rayleighMachFromTotalTemperatureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null, regime: Int): Uncertain {
    return J.rayleighMachFromTotalTemperatureRatioPropagate(values, stdDevs, correlation, regime)
}

/**
 * Computes rayleighMachFromTotalPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param ratio measured input, same position as in the plain call
 * @param regime explicit branch or regime code, as in the plain call (never uncertain)
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun rayleighMachFromTotalPressureRatio(gamma: Measured, ratio: Measured, regime: Int): Uncertain {
    return J.rayleighMachFromTotalPressureRatio(gamma, ratio, regime)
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
fun rayleighMachFromTotalPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null, regime: Int): Uncertain {
    return J.rayleighMachFromTotalPressureRatioPropagate(values, stdDevs, correlation, regime)
}

/**
 * Computes obliqueShockWaveAngle from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @param theta measured input, same position as in the plain call
 * @param branch explicit branch or regime code, as in the plain call (never uncertain)
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun obliqueShockWaveAngle(gamma: Measured, mach: Measured, theta: Measured, branch: Int): Uncertain {
    return J.obliqueShockWaveAngle(gamma, mach, theta, branch)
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
fun obliqueShockWaveAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null, branch: Int): Uncertain {
    return J.obliqueShockWaveAnglePropagate(values, stdDevs, correlation, branch)
}

/**
 * Computes conicalShockFlowTaylorMaccoll from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @param beta measured input, same position as in the plain call
 * @return 3 values in the order of the plain result (cone_angle, surface_mach, surface_pressure_ratio), each with standard deviation, gradient and warnings
 * @throws FluidCompressibleException if the native call fails
 */
fun conicalShockFlowTaylorMaccoll(gamma: Measured, mach: Measured, beta: Measured): ConicalShockFlowTaylorMaccollResult<Uncertain> {
    val r = J.conicalShockFlowTaylorMaccoll(gamma, mach, beta)
    return ConicalShockFlowTaylorMaccollResult<Uncertain>(r[0], r[1], r[2])
}

/**
 * Computes conicalShockFlowTaylorMaccoll from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return 3 values in the order of the plain result, each with standard deviation, gradient and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun conicalShockFlowTaylorMaccollPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): ConicalShockFlowTaylorMaccollResult<Uncertain> {
    val r = J.conicalShockFlowTaylorMaccollPropagate(values, stdDevs, correlation)
    return ConicalShockFlowTaylorMaccollResult<Uncertain>(r[0], r[1], r[2])
}

/**
 * Computes conicalShockMaxConeAngleTaylorMaccoll from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun conicalShockMaxConeAngleTaylorMaccoll(gamma: Measured, mach: Measured): Uncertain {
    return J.conicalShockMaxConeAngleTaylorMaccoll(gamma, mach)
}

/**
 * Computes conicalShockMaxConeAngleTaylorMaccoll from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun conicalShockMaxConeAngleTaylorMaccollPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.conicalShockMaxConeAngleTaylorMaccollPropagate(values, stdDevs, correlation)
}

/**
 * Computes conicalShockWaveAngleTaylorMaccoll from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @param theta measured input, same position as in the plain call
 * @param branch explicit branch or regime code, as in the plain call (never uncertain)
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun conicalShockWaveAngleTaylorMaccoll(gamma: Measured, mach: Measured, theta: Measured, branch: Int): Uncertain {
    return J.conicalShockWaveAngleTaylorMaccoll(gamma, mach, theta, branch)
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
fun conicalShockWaveAngleTaylorMaccollPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null, branch: Int): Uncertain {
    return J.conicalShockWaveAngleTaylorMaccollPropagate(values, stdDevs, correlation, branch)
}

/**
 * Computes shockPolarVelocity from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @param beta measured input, same position as in the plain call
 * @return 2 values in the order of the plain result (u, v), each with standard deviation, gradient and warnings
 * @throws FluidCompressibleException if the native call fails
 */
fun shockPolarVelocity(gamma: Measured, mach: Measured, beta: Measured): ShockPolarVelocityResult<Uncertain> {
    val r = J.shockPolarVelocity(gamma, mach, beta)
    return ShockPolarVelocityResult<Uncertain>(r[0], r[1])
}

/**
 * Computes shockPolarVelocity from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return 2 values in the order of the plain result, each with standard deviation, gradient and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun shockPolarVelocityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): ShockPolarVelocityResult<Uncertain> {
    val r = J.shockPolarVelocityPropagate(values, stdDevs, correlation)
    return ShockPolarVelocityResult<Uncertain>(r[0], r[1])
}

/**
 * Computes shockPolarPressure from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @param beta measured input, same position as in the plain call
 * @return 2 values in the order of the plain result (deflection, pressure_ratio), each with standard deviation, gradient and warnings
 * @throws FluidCompressibleException if the native call fails
 */
fun shockPolarPressure(gamma: Measured, mach: Measured, beta: Measured): ShockPolarPressureResult<Uncertain> {
    val r = J.shockPolarPressure(gamma, mach, beta)
    return ShockPolarPressureResult<Uncertain>(r[0], r[1])
}

/**
 * Computes shockPolarPressure from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return 2 values in the order of the plain result, each with standard deviation, gradient and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun shockPolarPressurePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): ShockPolarPressureResult<Uncertain> {
    val r = J.shockPolarPressurePropagate(values, stdDevs, correlation)
    return ShockPolarPressureResult<Uncertain>(r[0], r[1])
}

/**
 * Computes obliqueShockRegularReflection from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @param beta measured input, same position as in the plain call
 * @param branch explicit branch or regime code, as in the plain call (never uncertain)
 * @return 6 values in the order of the plain result (deflection, intermediate_mach, reflected_wave_angle, wall_angle, downstream_mach, pressure_ratio), each with standard deviation, gradient and warnings
 * @throws FluidCompressibleException if the native call fails
 */
fun obliqueShockRegularReflection(gamma: Measured, mach: Measured, beta: Measured, branch: Int): ObliqueShockRegularReflectionResult<Uncertain> {
    val r = J.obliqueShockRegularReflection(gamma, mach, beta, branch)
    return ObliqueShockRegularReflectionResult<Uncertain>(r[0], r[1], r[2], r[3], r[4], r[5])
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
fun obliqueShockRegularReflectionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null, branch: Int): ObliqueShockRegularReflectionResult<Uncertain> {
    val r = J.obliqueShockRegularReflectionPropagate(values, stdDevs, correlation, branch)
    return ObliqueShockRegularReflectionResult<Uncertain>(r[0], r[1], r[2], r[3], r[4], r[5])
}

/**
 * Computes endWallReflectedShockPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun endWallReflectedShockPressureRatio(gamma: Measured, mach: Measured): Uncertain {
    return J.endWallReflectedShockPressureRatio(gamma, mach)
}

/**
 * Computes endWallReflectedShockPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun endWallReflectedShockPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.endWallReflectedShockPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes vibrationalGamma from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param thetaV measured input, same position as in the plain call
 * @param temperature measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun vibrationalGamma(gamma: Measured, thetaV: Measured, temperature: Measured): Uncertain {
    return J.vibrationalGamma(gamma, thetaV, temperature)
}

/**
 * Computes vibrationalGamma from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun vibrationalGammaPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.vibrationalGammaPropagate(values, stdDevs, correlation)
}

/**
 * Computes vibrationalIsentropicMach from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param thetaV measured input, same position as in the plain call
 * @param totalTemperature measured input, same position as in the plain call
 * @param temperature measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun vibrationalIsentropicMach(gamma: Measured, thetaV: Measured, totalTemperature: Measured, temperature: Measured): Uncertain {
    return J.vibrationalIsentropicMach(gamma, thetaV, totalTemperature, temperature)
}

/**
 * Computes vibrationalIsentropicMach from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun vibrationalIsentropicMachPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.vibrationalIsentropicMachPropagate(values, stdDevs, correlation)
}

/**
 * Computes vibrationalIsentropicPressureRatio from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param thetaV measured input, same position as in the plain call
 * @param totalTemperature measured input, same position as in the plain call
 * @param temperature measured input, same position as in the plain call
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if the native call fails or the output has no correct standard deviation
 */
fun vibrationalIsentropicPressureRatio(gamma: Measured, thetaV: Measured, totalTemperature: Measured, temperature: Measured): Uncertain {
    return J.vibrationalIsentropicPressureRatio(gamma, thetaV, totalTemperature, temperature)
}

/**
 * Computes vibrationalIsentropicPressureRatio from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return value, standard deviation, gradient in input order and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun vibrationalIsentropicPressureRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain {
    return J.vibrationalIsentropicPressureRatioPropagate(values, stdDevs, correlation)
}

/**
 * Computes vibrationalNormalShock from measured inputs with native uncertainty propagation; independent inputs.
 * @param gamma measured input, same position as in the plain call
 * @param thetaV measured input, same position as in the plain call
 * @param mach measured input, same position as in the plain call
 * @param temperature measured input, same position as in the plain call
 * @return 3 values in the order of the plain result (pressure_ratio, density_ratio, temperature_ratio), each with standard deviation, gradient and warnings
 * @throws FluidCompressibleException if the native call fails
 */
fun vibrationalNormalShock(gamma: Measured, thetaV: Measured, mach: Measured, temperature: Measured): VibrationalNormalShockResult<Uncertain> {
    val r = J.vibrationalNormalShock(gamma, thetaV, mach, temperature)
    return VibrationalNormalShockResult<Uncertain>(r[0], r[1], r[2])
}

/**
 * Computes vibrationalNormalShock from arrays with native uncertainty propagation.
 * @param values nominal inputs in plain-call order
 * @param stdDevs standard deviations of the inputs, same order
 * @param correlation row-major correlation matrix of the inputs as rows, or null for the identity
 * @return 3 values in the order of the plain result, each with standard deviation, gradient and warnings
 * @throws FluidCompressibleException if an array is invalid or the native call fails
 */
fun vibrationalNormalShockPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): VibrationalNormalShockResult<Uncertain> {
    val r = J.vibrationalNormalShockPropagate(values, stdDevs, correlation)
    return VibrationalNormalShockResult<Uncertain>(r[0], r[1], r[2])
}

/**
 * Computes nozzle mass flow parameter in double precision.
 * @param mach the flow speed divided by the speed of sound; finite and at least 0 (no unit)
 * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
 * @return the mass flow parameter at the Mach number (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun nozzleMassFlowParameter(mach: Double, k: Double): Double {
    return J.nozzleMassFlowParameter(mach, k)
}

/**
 * Computes nozzle mass flow parameter in float precision. See the double form for the units.
 * @param mach input value, as in the double form
 * @param k input value, as in the double form
 * @return computed value
 */
fun nozzleMassFlowParameter(mach: Float, k: Float): Float {
    return J.nozzleMassFlowParameter(mach, k)
}

/**
 * Computes nozzle choked flow parameter in double precision.
 * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
 * @return the mass flow parameter at Mach 1 (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun nozzleChokedFlowParameter(k: Double): Double {
    return J.nozzleChokedFlowParameter(k)
}

/**
 * Computes nozzle choked flow parameter in float precision. See the double form for the units.
 * @param k input value, as in the double form
 * @return computed value
 */
fun nozzleChokedFlowParameter(k: Float): Float {
    return J.nozzleChokedFlowParameter(k)
}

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
fun nozzleMassFlow(area: Double, mach: Double, p0: Double, t0: Double, k: Double, r: Double): Double {
    return J.nozzleMassFlow(area, mach, p0, t0, k, r)
}

/**
 * Computes nozzle mass flow in float precision. See the double form for the units.
 * @param area input value, as in the double form
 * @param mach input value, as in the double form
 * @param p0 input value, as in the double form
 * @param t0 input value, as in the double form
 * @param k input value, as in the double form
 * @param r input value, as in the double form
 * @return computed value
 */
fun nozzleMassFlow(area: Float, mach: Float, p0: Float, t0: Float, k: Float, r: Float): Float {
    return J.nozzleMassFlow(area, mach, p0, t0, k, r)
}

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
fun nozzleChokedMassFlow(throatArea: Double, p0: Double, t0: Double, k: Double, r: Double): Double {
    return J.nozzleChokedMassFlow(throatArea, p0, t0, k, r)
}

/**
 * Computes nozzle choked mass flow in float precision. See the double form for the units.
 * @param throatArea input value, as in the double form
 * @param p0 input value, as in the double form
 * @param t0 input value, as in the double form
 * @param k input value, as in the double form
 * @param r input value, as in the double form
 * @return computed value
 */
fun nozzleChokedMassFlow(throatArea: Float, p0: Float, t0: Float, k: Float, r: Float): Float {
    return J.nozzleChokedMassFlow(throatArea, p0, t0, k, r)
}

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
fun nozzleThroatAreaForMassFlow(mdot: Double, p0: Double, t0: Double, k: Double, r: Double): Double {
    return J.nozzleThroatAreaForMassFlow(mdot, p0, t0, k, r)
}

/**
 * Computes nozzle throat area for mass flow in float precision. See the double form for the units.
 * @param mdot input value, as in the double form
 * @param p0 input value, as in the double form
 * @param t0 input value, as in the double form
 * @param k input value, as in the double form
 * @param r input value, as in the double form
 * @return computed value
 */
fun nozzleThroatAreaForMassFlow(mdot: Float, p0: Float, t0: Float, k: Float, r: Float): Float {
    return J.nozzleThroatAreaForMassFlow(mdot, p0, t0, k, r)
}

/**
 * Computes nozzle critical pressure ratio in double precision.
 * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
 * @return the critical pressure ratio, the throat pressure over the stagnation pressure at which the throat chokes (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun nozzleCriticalPressureRatio(k: Double): Double {
    return J.nozzleCriticalPressureRatio(k)
}

/**
 * Computes nozzle critical pressure ratio in float precision. See the double form for the units.
 * @param k input value, as in the double form
 * @return computed value
 */
fun nozzleCriticalPressureRatio(k: Float): Float {
    return J.nozzleCriticalPressureRatio(k)
}

/**
 * Computes nozzle thrust coefficient in double precision.
 * @param areaRatio the exit area over the throat area (no unit)
 * @param ambientPressureRatio the ambient pressure over the stagnation pressure (no unit)
 * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
 * @return the thrust coefficient (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun nozzleThrustCoefficient(areaRatio: Double, ambientPressureRatio: Double, k: Double): Double {
    return J.nozzleThrustCoefficient(areaRatio, ambientPressureRatio, k)
}

/**
 * Computes nozzle thrust coefficient in float precision. See the double form for the units.
 * @param areaRatio input value, as in the double form
 * @param ambientPressureRatio input value, as in the double form
 * @param k input value, as in the double form
 * @return computed value
 */
fun nozzleThrustCoefficient(areaRatio: Float, ambientPressureRatio: Float, k: Float): Float {
    return J.nozzleThrustCoefficient(areaRatio, ambientPressureRatio, k)
}

/**
 * Computes nozzle thrust in double precision.
 * @param throatArea the throat area (m^2)
 * @param p0 the stagnation pressure (Pa)
 * @param coefficient the thrust coefficient (no unit)
 * @return the thrust (N)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun nozzleThrust(throatArea: Double, p0: Double, coefficient: Double): Double {
    return J.nozzleThrust(throatArea, p0, coefficient)
}

/**
 * Computes nozzle thrust in float precision. See the double form for the units.
 * @param throatArea input value, as in the double form
 * @param p0 input value, as in the double form
 * @param coefficient input value, as in the double form
 * @return computed value
 */
fun nozzleThrust(throatArea: Float, p0: Float, coefficient: Float): Float {
    return J.nozzleThrust(throatArea, p0, coefficient)
}

/**
 * Computes nozzle characteristic velocity in double precision.
 * @param t0 the stagnation temperature (K)
 * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
 * @param r the specific gas constant (J/(kg K))
 * @return the characteristic velocity (m/s)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun nozzleCharacteristicVelocity(t0: Double, k: Double, r: Double): Double {
    return J.nozzleCharacteristicVelocity(t0, k, r)
}

/**
 * Computes nozzle characteristic velocity in float precision. See the double form for the units.
 * @param t0 input value, as in the double form
 * @param k input value, as in the double form
 * @param r input value, as in the double form
 * @return computed value
 */
fun nozzleCharacteristicVelocity(t0: Float, k: Float, r: Float): Float {
    return J.nozzleCharacteristicVelocity(t0, k, r)
}

/**
 * Computes nozzle specific impulse in double precision.
 * @param thrustCoefficient the thrust coefficient (no unit)
 * @param characteristicVelocity the characteristic velocity (m/s)
 * @return the specific impulse (s)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun nozzleSpecificImpulse(thrustCoefficient: Double, characteristicVelocity: Double): Double {
    return J.nozzleSpecificImpulse(thrustCoefficient, characteristicVelocity)
}

/**
 * Computes nozzle specific impulse in float precision. See the double form for the units.
 * @param thrustCoefficient input value, as in the double form
 * @param characteristicVelocity input value, as in the double form
 * @return computed value
 */
fun nozzleSpecificImpulse(thrustCoefficient: Float, characteristicVelocity: Float): Float {
    return J.nozzleSpecificImpulse(thrustCoefficient, characteristicVelocity)
}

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
fun nozzleDischargeMassFlow(area: Double, p0: Double, t0: Double, backPressure: Double, k: Double, r: Double, dischargeCoefficient: Double): NozzleDischargeMassFlowResult<Double> {
    val r = J.nozzleDischargeMassFlow(area, p0, t0, backPressure, k, r, dischargeCoefficient)
    return NozzleDischargeMassFlowResult<Double>(r[0], r[1])
}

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
 */
fun nozzleDischargeMassFlow(area: Float, p0: Float, t0: Float, backPressure: Float, k: Float, r: Float, dischargeCoefficient: Float): NozzleDischargeMassFlowResult<Float> {
    val r = J.nozzleDischargeMassFlow(area, p0, t0, backPressure, k, r, dischargeCoefficient)
    return NozzleDischargeMassFlowResult<Float>(r[0], r[1])
}

/**
 * Computes nozzle pressure ratios in double precision.
 * @param areaRatio the exit area over the throat area (no unit)
 * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
 * @return 3 numbers in this order: r1, r2, r3, the exit pressure ratios p/p0 (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun nozzlePressureRatios(areaRatio: Double, k: Double): NozzlePressureRatiosResult<Double> {
    val r = J.nozzlePressureRatios(areaRatio, k)
    return NozzlePressureRatiosResult<Double>(r[0], r[1], r[2])
}

/**
 * Computes nozzle pressure ratios in float precision. See the double form for the units.
 * @param areaRatio input value, as in the double form
 * @param k input value, as in the double form
 * @return computed values
 */
fun nozzlePressureRatios(areaRatio: Float, k: Float): NozzlePressureRatiosResult<Float> {
    val r = J.nozzlePressureRatios(areaRatio, k)
    return NozzlePressureRatiosResult<Float>(r[0], r[1], r[2])
}

/**
 * Computes nozzle shock location in double precision.
 * @param areaRatio the exit area over the throat area (no unit)
 * @param backPressureRatio the back pressure over the stagnation pressure (no unit)
 * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
 * @return 4 numbers in this order: shock Mach number, shock area ratio, exit Mach number, total pressure ratio
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun nozzleShockLocation(areaRatio: Double, backPressureRatio: Double, k: Double): NozzleShockLocationResult<Double> {
    val r = J.nozzleShockLocation(areaRatio, backPressureRatio, k)
    return NozzleShockLocationResult<Double>(r[0], r[1], r[2], r[3])
}

/**
 * Computes nozzle shock location in float precision. See the double form for the units.
 * @param areaRatio input value, as in the double form
 * @param backPressureRatio input value, as in the double form
 * @param k input value, as in the double form
 * @return computed values
 */
fun nozzleShockLocation(areaRatio: Float, backPressureRatio: Float, k: Float): NozzleShockLocationResult<Float> {
    val r = J.nozzleShockLocation(areaRatio, backPressureRatio, k)
    return NozzleShockLocationResult<Float>(r[0], r[1], r[2], r[3])
}

/**
 * Computes isothermal work compression in double precision.
 * @param p1 the inlet pressure (Pa)
 * @param p2 the outlet pressure (Pa)
 * @param t the gas temperature (K)
 * @param z the compressibility factor (no unit)
 * @return the isothermal work per mole (J/mol)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isothermalWorkCompression(p1: Double, p2: Double, t: Double, z: Double): Double {
    return J.isothermalWorkCompression(p1, p2, t, z)
}

/**
 * Computes isothermal work compression in float precision. See the double form for the units.
 * @param p1 input value, as in the double form
 * @param p2 input value, as in the double form
 * @param t input value, as in the double form
 * @param z input value, as in the double form
 * @return computed value
 */
fun isothermalWorkCompression(p1: Float, p2: Float, t: Float, z: Float): Float {
    return J.isothermalWorkCompression(p1, p2, t, z)
}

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
fun isentropicWorkCompression(t1: Double, k: Double, p1: Double, p2: Double, z: Double, eta: Double): Double {
    return J.isentropicWorkCompression(t1, k, p1, p2, z, eta)
}

/**
 * Computes isentropic work compression in float precision. See the double form for the units.
 * @param t1 input value, as in the double form
 * @param k input value, as in the double form
 * @param p1 input value, as in the double form
 * @param p2 input value, as in the double form
 * @param z input value, as in the double form
 * @param eta input value, as in the double form
 * @return computed value
 */
fun isentropicWorkCompression(t1: Float, k: Float, p1: Float, p2: Float, z: Float, eta: Float): Float {
    return J.isentropicWorkCompression(t1, k, p1, p2, z, eta)
}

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
fun isentropicTRiseCompression(t1: Double, p1: Double, p2: Double, k: Double, eta: Double): Double {
    return J.isentropicTRiseCompression(t1, p1, p2, k, eta)
}

/**
 * Computes isentropic t rise compression in float precision. See the double form for the units.
 * @param t1 input value, as in the double form
 * @param p1 input value, as in the double form
 * @param p2 input value, as in the double form
 * @param k input value, as in the double form
 * @param eta input value, as in the double form
 * @return computed value
 */
fun isentropicTRiseCompression(t1: Float, p1: Float, p2: Float, k: Float, eta: Float): Float {
    return J.isentropicTRiseCompression(t1, p1, p2, k, eta)
}

/**
 * Computes polytropic exponent in double precision.
 * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
 * @param etaP the polytropic efficiency (no unit)
 * @return the polytropic exponent (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun polytropicExponent(k: Double, etaP: Double): Double {
    return J.polytropicExponent(k, etaP)
}

/**
 * Computes polytropic exponent in float precision. See the double form for the units.
 * @param k input value, as in the double form
 * @param etaP input value, as in the double form
 * @return computed value
 */
fun polytropicExponent(k: Float, etaP: Float): Float {
    return J.polytropicExponent(k, etaP)
}

/**
 * Computes polytropic efficiency from exponent in double precision.
 * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
 * @param n the polytropic exponent (no unit)
 * @return the polytropic efficiency (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun polytropicEfficiencyFromExponent(k: Double, n: Double): Double {
    return J.polytropicEfficiencyFromExponent(k, n)
}

/**
 * Computes polytropic efficiency from exponent in float precision. See the double form for the units.
 * @param k input value, as in the double form
 * @param n input value, as in the double form
 * @return computed value
 */
fun polytropicEfficiencyFromExponent(k: Float, n: Float): Float {
    return J.polytropicEfficiencyFromExponent(k, n)
}

/**
 * Computes isentropic efficiency from polytropic in double precision.
 * @param pressureRatio the pressure ratio p2/p1 (no unit)
 * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
 * @param etaP the polytropic efficiency (no unit)
 * @return the isentropic efficiency (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun isentropicEfficiencyFromPolytropic(pressureRatio: Double, k: Double, etaP: Double): Double {
    return J.isentropicEfficiencyFromPolytropic(pressureRatio, k, etaP)
}

/**
 * Computes isentropic efficiency from polytropic in float precision. See the double form for the units.
 * @param pressureRatio input value, as in the double form
 * @param k input value, as in the double form
 * @param etaP input value, as in the double form
 * @return computed value
 */
fun isentropicEfficiencyFromPolytropic(pressureRatio: Float, k: Float, etaP: Float): Float {
    return J.isentropicEfficiencyFromPolytropic(pressureRatio, k, etaP)
}

/**
 * Computes polytropic efficiency from isentropic in double precision.
 * @param pressureRatio the pressure ratio p2/p1 (no unit)
 * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
 * @param etaS the isentropic efficiency (no unit)
 * @return the polytropic efficiency (no unit)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun polytropicEfficiencyFromIsentropic(pressureRatio: Double, k: Double, etaS: Double): Double {
    return J.polytropicEfficiencyFromIsentropic(pressureRatio, k, etaS)
}

/**
 * Computes polytropic efficiency from isentropic in float precision. See the double form for the units.
 * @param pressureRatio input value, as in the double form
 * @param k input value, as in the double form
 * @param etaS input value, as in the double form
 * @return computed value
 */
fun polytropicEfficiencyFromIsentropic(pressureRatio: Float, k: Float, etaS: Float): Float {
    return J.polytropicEfficiencyFromIsentropic(pressureRatio, k, etaS)
}

/**
 * Computes compression power in double precision.
 * @param workPerMol the work per mole of gas (J/mol)
 * @param molarFlow the molar flow (mol/s)
 * @return the power (W)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun compressionPower(workPerMol: Double, molarFlow: Double): Double {
    return J.compressionPower(workPerMol, molarFlow)
}

/**
 * Computes compression power in float precision. See the double form for the units.
 * @param workPerMol input value, as in the double form
 * @param molarFlow input value, as in the double form
 * @return computed value
 */
fun compressionPower(workPerMol: Float, molarFlow: Float): Float {
    return J.compressionPower(workPerMol, molarFlow)
}

/**
 * Computes compression power mass in double precision.
 * @param workPerMol the work per mole of gas (J/mol)
 * @param molarMass the molar mass (kg/mol)
 * @param massFlow the mass flow (kg/s)
 * @return the power (W)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun compressionPowerMass(workPerMol: Double, molarMass: Double, massFlow: Double): Double {
    return J.compressionPowerMass(workPerMol, molarMass, massFlow)
}

/**
 * Computes compression power mass in float precision. See the double form for the units.
 * @param workPerMol input value, as in the double form
 * @param molarMass input value, as in the double form
 * @param massFlow input value, as in the double form
 * @return computed value
 */
fun compressionPowerMass(workPerMol: Float, molarMass: Float, massFlow: Float): Float {
    return J.compressionPowerMass(workPerMol, molarMass, massFlow)
}

/**
 * Computes nozzle regime in double precision.
 * @param areaRatio the exit area over the throat area (no unit)
 * @param backPressureRatio the back pressure over the stagnation pressure (no unit)
 * @param k the ratio of specific heats of the gas; finite and greater than 1 (no unit)
 * @return an int code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun nozzleRegime(areaRatio: Double, backPressureRatio: Double, k: Double): Int {
    return J.nozzleRegime(areaRatio, backPressureRatio, k)
}

/**
 * Computes nozzle regime in float precision. See the double form for the units.
 * @param areaRatio input value, as in the double form
 * @param backPressureRatio input value, as in the double form
 * @param k input value, as in the double form
 * @return computed value
 */
fun nozzleRegime(areaRatio: Float, backPressureRatio: Float, k: Float): Int {
    return J.nozzleRegime(areaRatio, backPressureRatio, k)
}

/**
 * Computes pipeline flow in double precision.
 * @param formula the formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high pressure, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT (code)
 * @param input the pipeline input record with the gas, the pipe and the standard state (see the record)
 * @return the volume flow at the standard state (m^3/s)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun pipelineFlow(formula: Int, input: PipelineInput): Double {
    return J.pipelineFlow(formula, input)
}

/**
 * Computes pipeline flow in float precision. See the double form for the units.
 * @param formula input value, as in the double form
 * @param input input value, as in the double form
 * @return computed value
 */
fun pipelineFlow(formula: Int, input: PipelineInputF32): Float {
    return J.pipelineFlow(formula, input)
}

/**
 * Computes pipeline flow all in double precision.
 * @param input the pipeline input record with the gas, the pipe and the standard state (see the record)
 * @return 8 flows (m^3/s) in the order of the formula codes 0 to 7
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun pipelineFlowAll(input: PipelineInput): PipelineFlowAllResult<Double> {
    val r = J.pipelineFlowAll(input)
    return PipelineFlowAllResult<Double>(r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7])
}

/**
 * Computes pipeline flow all in float precision. See the double form for the units.
 * @param input input value, as in the double form
 * @return computed values
 */
fun pipelineFlowAll(input: PipelineInputF32): PipelineFlowAllResult<Float> {
    val r = J.pipelineFlowAll(input)
    return PipelineFlowAllResult<Float>(r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7])
}

/**
 * Computes pipeline inlet pressure in double precision.
 * @param formula the formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high pressure, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT (code)
 * @param input the pipeline input record with the gas, the pipe and the standard state (see the record)
 * @param q the volume flow at the standard state (m^3/s)
 * @return the inlet pressure (Pa)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun pipelineInletPressure(formula: Int, input: PipelineInput, q: Double): Double {
    return J.pipelineInletPressure(formula, input, q)
}

/**
 * Computes pipeline inlet pressure in float precision. See the double form for the units.
 * @param formula input value, as in the double form
 * @param input input value, as in the double form
 * @param q input value, as in the double form
 * @return computed value
 */
fun pipelineInletPressure(formula: Int, input: PipelineInputF32, q: Float): Float {
    return J.pipelineInletPressure(formula, input, q)
}

/**
 * Computes pipeline outlet pressure in double precision.
 * @param formula the formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high pressure, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT (code)
 * @param input the pipeline input record with the gas, the pipe and the standard state (see the record)
 * @param q the volume flow at the standard state (m^3/s)
 * @return the outlet pressure (Pa)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun pipelineOutletPressure(formula: Int, input: PipelineInput, q: Double): Double {
    return J.pipelineOutletPressure(formula, input, q)
}

/**
 * Computes pipeline outlet pressure in float precision. See the double form for the units.
 * @param formula input value, as in the double form
 * @param input input value, as in the double form
 * @param q input value, as in the double form
 * @return computed value
 */
fun pipelineOutletPressure(formula: Int, input: PipelineInputF32, q: Float): Float {
    return J.pipelineOutletPressure(formula, input, q)
}

/**
 * Computes pipeline length in double precision.
 * @param formula the formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high pressure, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT (code)
 * @param input the pipeline input record with the gas, the pipe and the standard state (see the record)
 * @param q the volume flow at the standard state (m^3/s)
 * @return the pipe length (m)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun pipelineLength(formula: Int, input: PipelineInput, q: Double): Double {
    return J.pipelineLength(formula, input, q)
}

/**
 * Computes pipeline length in float precision. See the double form for the units.
 * @param formula input value, as in the double form
 * @param input input value, as in the double form
 * @param q input value, as in the double form
 * @return computed value
 */
fun pipelineLength(formula: Int, input: PipelineInputF32, q: Float): Float {
    return J.pipelineLength(formula, input, q)
}

/**
 * Computes pipeline diameter in double precision.
 * @param formula the formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high pressure, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT (code)
 * @param input the pipeline input record with the gas, the pipe and the standard state (see the record)
 * @param q the volume flow at the standard state (m^3/s)
 * @return the pipe inner diameter (m)
 * @throws FluidCompressibleException if the native call rejects the inputs or cannot produce a value
 */
fun pipelineDiameter(formula: Int, input: PipelineInput, q: Double): Double {
    return J.pipelineDiameter(formula, input, q)
}

/**
 * Computes pipeline diameter in float precision. See the double form for the units.
 * @param formula input value, as in the double form
 * @param input input value, as in the double form
 * @param q input value, as in the double form
 * @return computed value
 */
fun pipelineDiameter(formula: Int, input: PipelineInputF32, q: Float): Float {
    return J.pipelineDiameter(formula, input, q)
}

// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathFluidCompressible

public func isentropicTemperatureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_isentropic_temperature_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func isentropicTemperatureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_isentropic_temperature_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func isentropicTemperatureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_temperature_ratio_propagate(v, s, c, o, g, d) }
}

public func isentropicTemperatureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_temperature_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func isentropicPressureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_isentropic_pressure_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func isentropicPressureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_isentropic_pressure_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func isentropicPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func isentropicPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func isentropicDensityRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_isentropic_density_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func isentropicDensityRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_isentropic_density_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func isentropicDensityRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_density_ratio_propagate(v, s, c, o, g, d) }
}

public func isentropicDensityRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_density_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func isentropicAreaRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_isentropic_area_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func isentropicAreaRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_isentropic_area_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func isentropicAreaRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_area_ratio_propagate(v, s, c, o, g, d) }
}

public func isentropicAreaRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_area_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func isentropicMachFromTemperatureRatio(_ gamma: Measured, _ ratio: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_isentropic_mach_from_temperature_ratio_u(gamma.c, ratio.c, $0, $1) }
}

public func isentropicMachFromTemperatureRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_isentropic_mach_from_temperature_ratio_f32_u(gamma.c, ratio.c, $0, $1) }
}

public func isentropicMachFromTemperatureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_mach_from_temperature_ratio_propagate(v, s, c, o, g, d) }
}

public func isentropicMachFromTemperatureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_mach_from_temperature_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func isentropicMachFromPressureRatio(_ gamma: Measured, _ ratio: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_isentropic_mach_from_pressure_ratio_u(gamma.c, ratio.c, $0, $1) }
}

public func isentropicMachFromPressureRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_isentropic_mach_from_pressure_ratio_f32_u(gamma.c, ratio.c, $0, $1) }
}

public func isentropicMachFromPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_mach_from_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func isentropicMachFromPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_mach_from_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func isentropicMachFromDensityRatio(_ gamma: Measured, _ ratio: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_isentropic_mach_from_density_ratio_u(gamma.c, ratio.c, $0, $1) }
}

public func isentropicMachFromDensityRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_isentropic_mach_from_density_ratio_f32_u(gamma.c, ratio.c, $0, $1) }
}

public func isentropicMachFromDensityRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_mach_from_density_ratio_propagate(v, s, c, o, g, d) }
}

public func isentropicMachFromDensityRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_mach_from_density_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func isentropicMachFromAreaRatio(_ gamma: Measured, _ ratio: Measured, _ regime: Int32) throws -> MeasuredOut {
    try callMeasured { rm_comp_isentropic_mach_from_area_ratio_u(gamma.c, ratio.c, regime, $0, $1) }
}

public func isentropicMachFromAreaRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32, _ regime: Int32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_isentropic_mach_from_area_ratio_f32_u(gamma.c, ratio.c, regime, $0, $1) }
}

public func isentropicMachFromAreaRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil, regime: Int32) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_mach_from_area_ratio_propagate(v, s, c, regime, o, g, d) }
}

public func isentropicMachFromAreaRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil, regime: Int32) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_isentropic_mach_from_area_ratio_f32_propagate(v, s, c, regime, o, g, d) }
}

public func normalShockMach(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_normal_shock_mach_u(gamma.c, mach.c, $0, $1) }
}

public func normalShockMach(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_normal_shock_mach_f32_u(gamma.c, mach.c, $0, $1) }
}

public func normalShockMachPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_mach_propagate(v, s, c, o, g, d) }
}

public func normalShockMachPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_mach_f32_propagate(v, s, c, o, g, d) }
}

public func normalShockPressureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_normal_shock_pressure_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func normalShockPressureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_normal_shock_pressure_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func normalShockPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func normalShockPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func normalShockDensityRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_normal_shock_density_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func normalShockDensityRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_normal_shock_density_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func normalShockDensityRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_density_ratio_propagate(v, s, c, o, g, d) }
}

public func normalShockDensityRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_density_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func normalShockTemperatureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_normal_shock_temperature_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func normalShockTemperatureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_normal_shock_temperature_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func normalShockTemperatureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_temperature_ratio_propagate(v, s, c, o, g, d) }
}

public func normalShockTemperatureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_temperature_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func normalShockTotalPressureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_normal_shock_total_pressure_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func normalShockTotalPressureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_normal_shock_total_pressure_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func normalShockTotalPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_total_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func normalShockTotalPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_total_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func normalShockPitotRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_normal_shock_pitot_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func normalShockPitotRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_normal_shock_pitot_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func normalShockPitotRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_pitot_ratio_propagate(v, s, c, o, g, d) }
}

public func normalShockPitotRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_pitot_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func obliqueShockDeflection(_ gamma: Measured, _ mach: Measured, _ beta: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_oblique_shock_deflection_u(gamma.c, mach.c, beta.c, $0, $1) }
}

public func obliqueShockDeflection(_ gamma: MeasuredF32, _ mach: MeasuredF32, _ beta: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_oblique_shock_deflection_f32_u(gamma.c, mach.c, beta.c, $0, $1) }
}

public func obliqueShockDeflectionPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 3, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_deflection_propagate(v, s, c, o, g, d) }
}

public func obliqueShockDeflectionPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 3, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_deflection_f32_propagate(v, s, c, o, g, d) }
}

public func obliqueShockDownstreamMach(_ gamma: Measured, _ mach: Measured, _ beta: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_oblique_shock_downstream_mach_u(gamma.c, mach.c, beta.c, $0, $1) }
}

public func obliqueShockDownstreamMach(_ gamma: MeasuredF32, _ mach: MeasuredF32, _ beta: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_oblique_shock_downstream_mach_f32_u(gamma.c, mach.c, beta.c, $0, $1) }
}

public func obliqueShockDownstreamMachPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 3, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_downstream_mach_propagate(v, s, c, o, g, d) }
}

public func obliqueShockDownstreamMachPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 3, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_downstream_mach_f32_propagate(v, s, c, o, g, d) }
}

public func obliqueShockMaxDeflection(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_oblique_shock_max_deflection_u(gamma.c, mach.c, $0, $1) }
}

public func obliqueShockMaxDeflection(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_oblique_shock_max_deflection_f32_u(gamma.c, mach.c, $0, $1) }
}

public func obliqueShockMaxDeflectionPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_max_deflection_propagate(v, s, c, o, g, d) }
}

public func obliqueShockMaxDeflectionPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_max_deflection_f32_propagate(v, s, c, o, g, d) }
}

public func obliqueShockMaxDeflectionWaveAngle(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_oblique_shock_max_deflection_wave_angle_u(gamma.c, mach.c, $0, $1) }
}

public func obliqueShockMaxDeflectionWaveAngle(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_oblique_shock_max_deflection_wave_angle_f32_u(gamma.c, mach.c, $0, $1) }
}

public func obliqueShockMaxDeflectionWaveAnglePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_max_deflection_wave_angle_propagate(v, s, c, o, g, d) }
}

public func obliqueShockMaxDeflectionWaveAnglePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_max_deflection_wave_angle_f32_propagate(v, s, c, o, g, d) }
}

public func obliqueShockSonicWaveAngle(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_oblique_shock_sonic_wave_angle_u(gamma.c, mach.c, $0, $1) }
}

public func obliqueShockSonicWaveAngle(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_oblique_shock_sonic_wave_angle_f32_u(gamma.c, mach.c, $0, $1) }
}

public func obliqueShockSonicWaveAnglePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_sonic_wave_angle_propagate(v, s, c, o, g, d) }
}

public func obliqueShockSonicWaveAnglePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_sonic_wave_angle_f32_propagate(v, s, c, o, g, d) }
}

public func obliqueShockSonicDeflection(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_oblique_shock_sonic_deflection_u(gamma.c, mach.c, $0, $1) }
}

public func obliqueShockSonicDeflection(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_oblique_shock_sonic_deflection_f32_u(gamma.c, mach.c, $0, $1) }
}

public func obliqueShockSonicDeflectionPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_sonic_deflection_propagate(v, s, c, o, g, d) }
}

public func obliqueShockSonicDeflectionPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_sonic_deflection_f32_propagate(v, s, c, o, g, d) }
}

public func prandtlMeyerAngle(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_prandtl_meyer_angle_u(gamma.c, mach.c, $0, $1) }
}

public func prandtlMeyerAngle(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_prandtl_meyer_angle_f32_u(gamma.c, mach.c, $0, $1) }
}

public func prandtlMeyerAnglePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_prandtl_meyer_angle_propagate(v, s, c, o, g, d) }
}

public func prandtlMeyerAnglePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_prandtl_meyer_angle_f32_propagate(v, s, c, o, g, d) }
}

public func prandtlMeyerMaxAngle(_ gamma: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_prandtl_meyer_max_angle_u(gamma.c, $0, $1) }
}

public func prandtlMeyerMaxAngle(_ gamma: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_prandtl_meyer_max_angle_f32_u(gamma.c, $0, $1) }
}

public func prandtlMeyerMaxAnglePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 1, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_prandtl_meyer_max_angle_propagate(v, s, c, o, g, d) }
}

public func prandtlMeyerMaxAnglePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 1, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_prandtl_meyer_max_angle_f32_propagate(v, s, c, o, g, d) }
}

public func prandtlMeyerMach(_ gamma: Measured, _ nu: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_prandtl_meyer_mach_u(gamma.c, nu.c, $0, $1) }
}

public func prandtlMeyerMach(_ gamma: MeasuredF32, _ nu: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_prandtl_meyer_mach_f32_u(gamma.c, nu.c, $0, $1) }
}

public func prandtlMeyerMachPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_prandtl_meyer_mach_propagate(v, s, c, o, g, d) }
}

public func prandtlMeyerMachPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_prandtl_meyer_mach_f32_propagate(v, s, c, o, g, d) }
}

public func expansionFanMach(_ gamma: Measured, _ mach: Measured, _ turn: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_expansion_fan_mach_u(gamma.c, mach.c, turn.c, $0, $1) }
}

public func expansionFanMach(_ gamma: MeasuredF32, _ mach: MeasuredF32, _ turn: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_expansion_fan_mach_f32_u(gamma.c, mach.c, turn.c, $0, $1) }
}

public func expansionFanMachPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 3, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_expansion_fan_mach_propagate(v, s, c, o, g, d) }
}

public func expansionFanMachPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 3, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_expansion_fan_mach_f32_propagate(v, s, c, o, g, d) }
}

public func machAngle(_ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_mach_angle_u(mach.c, $0, $1) }
}

public func machAngle(_ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_mach_angle_f32_u(mach.c, $0, $1) }
}

public func machAnglePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 1, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_mach_angle_propagate(v, s, c, o, g, d) }
}

public func machAnglePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 1, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_mach_angle_f32_propagate(v, s, c, o, g, d) }
}

public func fannoTemperatureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_fanno_temperature_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func fannoTemperatureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_fanno_temperature_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func fannoTemperatureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_temperature_ratio_propagate(v, s, c, o, g, d) }
}

public func fannoTemperatureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_temperature_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func fannoPressureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_fanno_pressure_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func fannoPressureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_fanno_pressure_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func fannoPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func fannoPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func fannoDensityRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_fanno_density_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func fannoDensityRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_fanno_density_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func fannoDensityRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_density_ratio_propagate(v, s, c, o, g, d) }
}

public func fannoDensityRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_density_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func fannoVelocityRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_fanno_velocity_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func fannoVelocityRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_fanno_velocity_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func fannoVelocityRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_velocity_ratio_propagate(v, s, c, o, g, d) }
}

public func fannoVelocityRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_velocity_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func fannoTotalPressureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_fanno_total_pressure_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func fannoTotalPressureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_fanno_total_pressure_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func fannoTotalPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_total_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func fannoTotalPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_total_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func fannoFrictionParameter(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_fanno_friction_parameter_u(gamma.c, mach.c, $0, $1) }
}

public func fannoFrictionParameter(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_fanno_friction_parameter_f32_u(gamma.c, mach.c, $0, $1) }
}

public func fannoFrictionParameterPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_friction_parameter_propagate(v, s, c, o, g, d) }
}

public func fannoFrictionParameterPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_friction_parameter_f32_propagate(v, s, c, o, g, d) }
}

public func rayleighPressureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_rayleigh_pressure_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func rayleighPressureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_rayleigh_pressure_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func rayleighPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func rayleighPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func rayleighTemperatureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_rayleigh_temperature_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func rayleighTemperatureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_rayleigh_temperature_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func rayleighTemperatureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_temperature_ratio_propagate(v, s, c, o, g, d) }
}

public func rayleighTemperatureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_temperature_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func rayleighDensityRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_rayleigh_density_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func rayleighDensityRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_rayleigh_density_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func rayleighDensityRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_density_ratio_propagate(v, s, c, o, g, d) }
}

public func rayleighDensityRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_density_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func rayleighVelocityRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_rayleigh_velocity_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func rayleighVelocityRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_rayleigh_velocity_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func rayleighVelocityRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_velocity_ratio_propagate(v, s, c, o, g, d) }
}

public func rayleighVelocityRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_velocity_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func rayleighTotalTemperatureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_rayleigh_total_temperature_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func rayleighTotalTemperatureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_rayleigh_total_temperature_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func rayleighTotalTemperatureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_total_temperature_ratio_propagate(v, s, c, o, g, d) }
}

public func rayleighTotalTemperatureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_total_temperature_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func rayleighTotalPressureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_rayleigh_total_pressure_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func rayleighTotalPressureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_rayleigh_total_pressure_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func rayleighTotalPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_total_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func rayleighTotalPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_total_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func normalShockMachFromPressureRatio(_ gamma: Measured, _ ratio: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_normal_shock_mach_from_pressure_ratio_u(gamma.c, ratio.c, $0, $1) }
}

public func normalShockMachFromPressureRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_normal_shock_mach_from_pressure_ratio_f32_u(gamma.c, ratio.c, $0, $1) }
}

public func normalShockMachFromPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_mach_from_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func normalShockMachFromPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_mach_from_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func normalShockMachFromDensityRatio(_ gamma: Measured, _ ratio: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_normal_shock_mach_from_density_ratio_u(gamma.c, ratio.c, $0, $1) }
}

public func normalShockMachFromDensityRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_normal_shock_mach_from_density_ratio_f32_u(gamma.c, ratio.c, $0, $1) }
}

public func normalShockMachFromDensityRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_mach_from_density_ratio_propagate(v, s, c, o, g, d) }
}

public func normalShockMachFromDensityRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_mach_from_density_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func normalShockMachFromTemperatureRatio(_ gamma: Measured, _ ratio: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_normal_shock_mach_from_temperature_ratio_u(gamma.c, ratio.c, $0, $1) }
}

public func normalShockMachFromTemperatureRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_normal_shock_mach_from_temperature_ratio_f32_u(gamma.c, ratio.c, $0, $1) }
}

public func normalShockMachFromTemperatureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_mach_from_temperature_ratio_propagate(v, s, c, o, g, d) }
}

public func normalShockMachFromTemperatureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_mach_from_temperature_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func normalShockMachFromTotalPressureRatio(_ gamma: Measured, _ ratio: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_normal_shock_mach_from_total_pressure_ratio_u(gamma.c, ratio.c, $0, $1) }
}

public func normalShockMachFromTotalPressureRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_normal_shock_mach_from_total_pressure_ratio_f32_u(gamma.c, ratio.c, $0, $1) }
}

public func normalShockMachFromTotalPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_mach_from_total_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func normalShockMachFromTotalPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_mach_from_total_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func normalShockMachFromDownstreamMach(_ gamma: Measured, _ mach2: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_normal_shock_mach_from_downstream_mach_u(gamma.c, mach2.c, $0, $1) }
}

public func normalShockMachFromDownstreamMach(_ gamma: MeasuredF32, _ mach2: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_normal_shock_mach_from_downstream_mach_f32_u(gamma.c, mach2.c, $0, $1) }
}

public func normalShockMachFromDownstreamMachPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_mach_from_downstream_mach_propagate(v, s, c, o, g, d) }
}

public func normalShockMachFromDownstreamMachPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_normal_shock_mach_from_downstream_mach_f32_propagate(v, s, c, o, g, d) }
}

public func fannoMachFromTemperatureRatio(_ gamma: Measured, _ ratio: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_fanno_mach_from_temperature_ratio_u(gamma.c, ratio.c, $0, $1) }
}

public func fannoMachFromTemperatureRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_fanno_mach_from_temperature_ratio_f32_u(gamma.c, ratio.c, $0, $1) }
}

public func fannoMachFromTemperatureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_mach_from_temperature_ratio_propagate(v, s, c, o, g, d) }
}

public func fannoMachFromTemperatureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_mach_from_temperature_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func fannoMachFromPressureRatio(_ gamma: Measured, _ ratio: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_fanno_mach_from_pressure_ratio_u(gamma.c, ratio.c, $0, $1) }
}

public func fannoMachFromPressureRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_fanno_mach_from_pressure_ratio_f32_u(gamma.c, ratio.c, $0, $1) }
}

public func fannoMachFromPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_mach_from_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func fannoMachFromPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_mach_from_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func rayleighMachFromPressureRatio(_ gamma: Measured, _ ratio: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_rayleigh_mach_from_pressure_ratio_u(gamma.c, ratio.c, $0, $1) }
}

public func rayleighMachFromPressureRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_rayleigh_mach_from_pressure_ratio_f32_u(gamma.c, ratio.c, $0, $1) }
}

public func rayleighMachFromPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_mach_from_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func rayleighMachFromPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_mach_from_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func fannoMachFromFrictionParameter(_ gamma: Measured, _ value: Measured, _ regime: Int32) throws -> MeasuredOut {
    try callMeasured { rm_comp_fanno_mach_from_friction_parameter_u(gamma.c, value.c, regime, $0, $1) }
}

public func fannoMachFromFrictionParameter(_ gamma: MeasuredF32, _ value: MeasuredF32, _ regime: Int32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_fanno_mach_from_friction_parameter_f32_u(gamma.c, value.c, regime, $0, $1) }
}

public func fannoMachFromFrictionParameterPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil, regime: Int32) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_mach_from_friction_parameter_propagate(v, s, c, regime, o, g, d) }
}

public func fannoMachFromFrictionParameterPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil, regime: Int32) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_mach_from_friction_parameter_f32_propagate(v, s, c, regime, o, g, d) }
}

public func fannoMachFromTotalPressureRatio(_ gamma: Measured, _ ratio: Measured, _ regime: Int32) throws -> MeasuredOut {
    try callMeasured { rm_comp_fanno_mach_from_total_pressure_ratio_u(gamma.c, ratio.c, regime, $0, $1) }
}

public func fannoMachFromTotalPressureRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32, _ regime: Int32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_fanno_mach_from_total_pressure_ratio_f32_u(gamma.c, ratio.c, regime, $0, $1) }
}

public func fannoMachFromTotalPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil, regime: Int32) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_mach_from_total_pressure_ratio_propagate(v, s, c, regime, o, g, d) }
}

public func fannoMachFromTotalPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil, regime: Int32) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_fanno_mach_from_total_pressure_ratio_f32_propagate(v, s, c, regime, o, g, d) }
}

public func rayleighMachFromTotalTemperatureRatio(_ gamma: Measured, _ ratio: Measured, _ regime: Int32) throws -> MeasuredOut {
    try callMeasured { rm_comp_rayleigh_mach_from_total_temperature_ratio_u(gamma.c, ratio.c, regime, $0, $1) }
}

public func rayleighMachFromTotalTemperatureRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32, _ regime: Int32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_rayleigh_mach_from_total_temperature_ratio_f32_u(gamma.c, ratio.c, regime, $0, $1) }
}

public func rayleighMachFromTotalTemperatureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil, regime: Int32) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_mach_from_total_temperature_ratio_propagate(v, s, c, regime, o, g, d) }
}

public func rayleighMachFromTotalTemperatureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil, regime: Int32) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_mach_from_total_temperature_ratio_f32_propagate(v, s, c, regime, o, g, d) }
}

public func rayleighMachFromTotalPressureRatio(_ gamma: Measured, _ ratio: Measured, _ regime: Int32) throws -> MeasuredOut {
    try callMeasured { rm_comp_rayleigh_mach_from_total_pressure_ratio_u(gamma.c, ratio.c, regime, $0, $1) }
}

public func rayleighMachFromTotalPressureRatio(_ gamma: MeasuredF32, _ ratio: MeasuredF32, _ regime: Int32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_rayleigh_mach_from_total_pressure_ratio_f32_u(gamma.c, ratio.c, regime, $0, $1) }
}

public func rayleighMachFromTotalPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil, regime: Int32) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_mach_from_total_pressure_ratio_propagate(v, s, c, regime, o, g, d) }
}

public func rayleighMachFromTotalPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil, regime: Int32) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_rayleigh_mach_from_total_pressure_ratio_f32_propagate(v, s, c, regime, o, g, d) }
}

public func obliqueShockWaveAngle(_ gamma: Measured, _ mach: Measured, _ theta: Measured, _ branch: Int32) throws -> MeasuredOut {
    try callMeasured { rm_comp_oblique_shock_wave_angle_u(gamma.c, mach.c, theta.c, branch, $0, $1) }
}

public func obliqueShockWaveAngle(_ gamma: MeasuredF32, _ mach: MeasuredF32, _ theta: MeasuredF32, _ branch: Int32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_oblique_shock_wave_angle_f32_u(gamma.c, mach.c, theta.c, branch, $0, $1) }
}

public func obliqueShockWaveAnglePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil, branch: Int32) throws -> Propagation {
    try callPropagate(inputs: 3, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_wave_angle_propagate(v, s, c, branch, o, g, d) }
}

public func obliqueShockWaveAnglePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil, branch: Int32) throws -> PropagationF32 {
    try callPropagateF32(inputs: 3, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_wave_angle_f32_propagate(v, s, c, branch, o, g, d) }
}

public func conicalShockFlowTaylorMaccoll(_ gamma: Measured, _ mach: Measured, _ beta: Measured) throws -> [MeasuredOut] {
    try callMeasuredMulti(3) { rm_comp_conical_shock_flow_taylor_maccoll_u(gamma.c, mach.c, beta.c, $0, $1) }
}

public func conicalShockFlowTaylorMaccoll(_ gamma: MeasuredF32, _ mach: MeasuredF32, _ beta: MeasuredF32) throws -> [MeasuredOutF32] {
    try callMeasuredMultiF32(3) { rm_comp_conical_shock_flow_taylor_maccoll_f32_u(gamma.c, mach.c, beta.c, $0, $1) }
}

public func conicalShockFlowTaylorMaccollPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 3, outputs: 3, covariance: true, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_conical_shock_flow_taylor_maccoll_propagate(v, s, c, o, g, cv, d) }
}

public func conicalShockFlowTaylorMaccollPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 3, outputs: 3, covariance: true, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_conical_shock_flow_taylor_maccoll_f32_propagate(v, s, c, o, g, cv, d) }
}

public func conicalShockMaxConeAngleTaylorMaccoll(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_conical_shock_max_cone_angle_taylor_maccoll_u(gamma.c, mach.c, $0, $1) }
}

public func conicalShockMaxConeAngleTaylorMaccoll(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32_u(gamma.c, mach.c, $0, $1) }
}

public func conicalShockMaxConeAngleTaylorMaccollPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_conical_shock_max_cone_angle_taylor_maccoll_propagate(v, s, c, o, g, d) }
}

public func conicalShockMaxConeAngleTaylorMaccollPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32_propagate(v, s, c, o, g, d) }
}

public func conicalShockWaveAngleTaylorMaccoll(_ gamma: Measured, _ mach: Measured, _ theta: Measured, _ branch: Int32) throws -> MeasuredOut {
    try callMeasured { rm_comp_conical_shock_wave_angle_taylor_maccoll_u(gamma.c, mach.c, theta.c, branch, $0, $1) }
}

public func conicalShockWaveAngleTaylorMaccoll(_ gamma: MeasuredF32, _ mach: MeasuredF32, _ theta: MeasuredF32, _ branch: Int32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_conical_shock_wave_angle_taylor_maccoll_f32_u(gamma.c, mach.c, theta.c, branch, $0, $1) }
}

public func conicalShockWaveAngleTaylorMaccollPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil, branch: Int32) throws -> Propagation {
    try callPropagate(inputs: 3, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_conical_shock_wave_angle_taylor_maccoll_propagate(v, s, c, branch, o, g, d) }
}

public func conicalShockWaveAngleTaylorMaccollPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil, branch: Int32) throws -> PropagationF32 {
    try callPropagateF32(inputs: 3, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_conical_shock_wave_angle_taylor_maccoll_f32_propagate(v, s, c, branch, o, g, d) }
}

public func shockPolarVelocity(_ gamma: Measured, _ mach: Measured, _ beta: Measured) throws -> [MeasuredOut] {
    try callMeasuredMulti(2) { rm_comp_shock_polar_velocity_u(gamma.c, mach.c, beta.c, $0, $1) }
}

public func shockPolarVelocity(_ gamma: MeasuredF32, _ mach: MeasuredF32, _ beta: MeasuredF32) throws -> [MeasuredOutF32] {
    try callMeasuredMultiF32(2) { rm_comp_shock_polar_velocity_f32_u(gamma.c, mach.c, beta.c, $0, $1) }
}

public func shockPolarVelocityPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 3, outputs: 2, covariance: true, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_shock_polar_velocity_propagate(v, s, c, o, g, cv, d) }
}

public func shockPolarVelocityPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 3, outputs: 2, covariance: true, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_shock_polar_velocity_f32_propagate(v, s, c, o, g, cv, d) }
}

public func shockPolarPressure(_ gamma: Measured, _ mach: Measured, _ beta: Measured) throws -> [MeasuredOut] {
    try callMeasuredMulti(2) { rm_comp_shock_polar_pressure_u(gamma.c, mach.c, beta.c, $0, $1) }
}

public func shockPolarPressure(_ gamma: MeasuredF32, _ mach: MeasuredF32, _ beta: MeasuredF32) throws -> [MeasuredOutF32] {
    try callMeasuredMultiF32(2) { rm_comp_shock_polar_pressure_f32_u(gamma.c, mach.c, beta.c, $0, $1) }
}

public func shockPolarPressurePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 3, outputs: 2, covariance: true, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_shock_polar_pressure_propagate(v, s, c, o, g, cv, d) }
}

public func shockPolarPressurePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 3, outputs: 2, covariance: true, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_shock_polar_pressure_f32_propagate(v, s, c, o, g, cv, d) }
}

public func obliqueShockRegularReflection(_ gamma: Measured, _ mach: Measured, _ beta: Measured, _ branch: Int32) throws -> [MeasuredOut] {
    try callMeasuredMulti(6) { rm_comp_oblique_shock_regular_reflection_u(gamma.c, mach.c, beta.c, branch, $0, $1) }
}

public func obliqueShockRegularReflection(_ gamma: MeasuredF32, _ mach: MeasuredF32, _ beta: MeasuredF32, _ branch: Int32) throws -> [MeasuredOutF32] {
    try callMeasuredMultiF32(6) { rm_comp_oblique_shock_regular_reflection_f32_u(gamma.c, mach.c, beta.c, branch, $0, $1) }
}

public func obliqueShockRegularReflectionPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil, branch: Int32) throws -> Propagation {
    try callPropagate(inputs: 3, outputs: 6, covariance: true, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_regular_reflection_propagate(v, s, c, branch, o, g, cv, d) }
}

public func obliqueShockRegularReflectionPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil, branch: Int32) throws -> PropagationF32 {
    try callPropagateF32(inputs: 3, outputs: 6, covariance: true, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_oblique_shock_regular_reflection_f32_propagate(v, s, c, branch, o, g, cv, d) }
}

public func endWallReflectedShockPressureRatio(_ gamma: Measured, _ mach: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_end_wall_reflected_shock_pressure_ratio_u(gamma.c, mach.c, $0, $1) }
}

public func endWallReflectedShockPressureRatio(_ gamma: MeasuredF32, _ mach: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_end_wall_reflected_shock_pressure_ratio_f32_u(gamma.c, mach.c, $0, $1) }
}

public func endWallReflectedShockPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_end_wall_reflected_shock_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func endWallReflectedShockPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 2, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_end_wall_reflected_shock_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func vibrationalGamma(_ gamma: Measured, _ thetaV: Measured, _ temperature: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_vibrational_gamma_u(gamma.c, thetaV.c, temperature.c, $0, $1) }
}

public func vibrationalGamma(_ gamma: MeasuredF32, _ thetaV: MeasuredF32, _ temperature: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_vibrational_gamma_f32_u(gamma.c, thetaV.c, temperature.c, $0, $1) }
}

public func vibrationalGammaPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 3, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_vibrational_gamma_propagate(v, s, c, o, g, d) }
}

public func vibrationalGammaPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 3, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_vibrational_gamma_f32_propagate(v, s, c, o, g, d) }
}

public func vibrationalIsentropicMach(_ gamma: Measured, _ thetaV: Measured, _ totalTemperature: Measured, _ temperature: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_vibrational_isentropic_mach_u(gamma.c, thetaV.c, totalTemperature.c, temperature.c, $0, $1) }
}

public func vibrationalIsentropicMach(_ gamma: MeasuredF32, _ thetaV: MeasuredF32, _ totalTemperature: MeasuredF32, _ temperature: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_vibrational_isentropic_mach_f32_u(gamma.c, thetaV.c, totalTemperature.c, temperature.c, $0, $1) }
}

public func vibrationalIsentropicMachPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 4, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_vibrational_isentropic_mach_propagate(v, s, c, o, g, d) }
}

public func vibrationalIsentropicMachPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 4, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_vibrational_isentropic_mach_f32_propagate(v, s, c, o, g, d) }
}

public func vibrationalIsentropicPressureRatio(_ gamma: Measured, _ thetaV: Measured, _ totalTemperature: Measured, _ temperature: Measured) throws -> MeasuredOut {
    try callMeasured { rm_comp_vibrational_isentropic_pressure_ratio_u(gamma.c, thetaV.c, totalTemperature.c, temperature.c, $0, $1) }
}

public func vibrationalIsentropicPressureRatio(_ gamma: MeasuredF32, _ thetaV: MeasuredF32, _ totalTemperature: MeasuredF32, _ temperature: MeasuredF32) throws -> MeasuredOutF32 {
    try callMeasuredF32 { rm_comp_vibrational_isentropic_pressure_ratio_f32_u(gamma.c, thetaV.c, totalTemperature.c, temperature.c, $0, $1) }
}

public func vibrationalIsentropicPressureRatioPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 4, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_vibrational_isentropic_pressure_ratio_propagate(v, s, c, o, g, d) }
}

public func vibrationalIsentropicPressureRatioPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 4, outputs: 1, covariance: false, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_vibrational_isentropic_pressure_ratio_f32_propagate(v, s, c, o, g, d) }
}

public func vibrationalNormalShock(_ gamma: Measured, _ thetaV: Measured, _ mach: Measured, _ temperature: Measured) throws -> [MeasuredOut] {
    try callMeasuredMulti(3) { rm_comp_vibrational_normal_shock_u(gamma.c, thetaV.c, mach.c, temperature.c, $0, $1) }
}

public func vibrationalNormalShock(_ gamma: MeasuredF32, _ thetaV: MeasuredF32, _ mach: MeasuredF32, _ temperature: MeasuredF32) throws -> [MeasuredOutF32] {
    try callMeasuredMultiF32(3) { rm_comp_vibrational_normal_shock_f32_u(gamma.c, thetaV.c, mach.c, temperature.c, $0, $1) }
}

public func vibrationalNormalShockPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagation {
    try callPropagate(inputs: 4, outputs: 3, covariance: true, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_vibrational_normal_shock_propagate(v, s, c, o, g, cv, d) }
}

public func vibrationalNormalShockPropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagationF32 {
    try callPropagateF32(inputs: 4, outputs: 3, covariance: true, values, stdDevs, correlation) { v, s, c, o, g, cv, d in rm_comp_vibrational_normal_shock_f32_propagate(v, s, c, o, g, cv, d) }
}


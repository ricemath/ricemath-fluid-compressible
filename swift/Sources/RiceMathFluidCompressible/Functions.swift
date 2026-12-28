// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathFluidCompressible

/// The input of the pipeline functions, in SI units.
public struct PipelineInput: Sendable {
    public var sg: Double
    public var tAvg: Double
    public var length: Double
    public var diameter: Double
    public var p1: Double
    public var p2: Double
    public var zAvg: Double
    public var efficiency: Double
    public var viscosity: Double
    public var tStd: Double
    public var pStd: Double
    public init(sg: Double, tAvg: Double, length: Double, diameter: Double, p1: Double, p2: Double, zAvg: Double = 1, efficiency: Double = 1, viscosity: Double = 1e-5, tStd: Double = 288.7, pStd: Double = 101325) {
        self.sg = sg
        self.tAvg = tAvg
        self.length = length
        self.diameter = diameter
        self.p1 = p1
        self.p2 = p2
        self.zAvg = zAvg
        self.efficiency = efficiency
        self.viscosity = viscosity
        self.tStd = tStd
        self.pStd = pStd
    }
    var c: rm_comp_pipeline_input { rm_comp_pipeline_input(sg: sg, t_avg: tAvg, length: length, diameter: diameter, p1: p1, p2: p2, z_avg: zAvg, efficiency: efficiency, viscosity: viscosity, t_std: tStd, p_std: pStd) }
}

/// The input of the pipeline functions, in SI units.
public struct PipelineInputF32: Sendable {
    public var sg: Float
    public var tAvg: Float
    public var length: Float
    public var diameter: Float
    public var p1: Float
    public var p2: Float
    public var zAvg: Float
    public var efficiency: Float
    public var viscosity: Float
    public var tStd: Float
    public var pStd: Float
    public init(sg: Float, tAvg: Float, length: Float, diameter: Float, p1: Float, p2: Float, zAvg: Float = 1, efficiency: Float = 1, viscosity: Float = 1e-5, tStd: Float = 288.7, pStd: Float = 101325) {
        self.sg = sg
        self.tAvg = tAvg
        self.length = length
        self.diameter = diameter
        self.p1 = p1
        self.p2 = p2
        self.zAvg = zAvg
        self.efficiency = efficiency
        self.viscosity = viscosity
        self.tStd = tStd
        self.pStd = pStd
    }
    var c: rm_comp_pipeline_input_f32 { rm_comp_pipeline_input_f32(sg: sg, t_avg: tAvg, length: length, diameter: diameter, p1: p1, p2: p2, z_avg: zAvg, efficiency: efficiency, viscosity: viscosity, t_std: tStd, p_std: pStd) }
}

public func isentropicTemperatureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isentropic_temperature_ratio(gamma, mach, $0, $1) }
}

public func isentropicTemperatureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isentropic_temperature_ratio_f32(gamma, mach, $0, $1) }
}

public func isentropicPressureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isentropic_pressure_ratio(gamma, mach, $0, $1) }
}

public func isentropicPressureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isentropic_pressure_ratio_f32(gamma, mach, $0, $1) }
}

public func isentropicDensityRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isentropic_density_ratio(gamma, mach, $0, $1) }
}

public func isentropicDensityRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isentropic_density_ratio_f32(gamma, mach, $0, $1) }
}

public func isentropicAreaRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isentropic_area_ratio(gamma, mach, $0, $1) }
}

public func isentropicAreaRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isentropic_area_ratio_f32(gamma, mach, $0, $1) }
}

public func isentropicMachFromTemperatureRatio(_ gamma: Double, _ ratio: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isentropic_mach_from_temperature_ratio(gamma, ratio, $0, $1) }
}

public func isentropicMachFromTemperatureRatio(_ gamma: Float, _ ratio: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isentropic_mach_from_temperature_ratio_f32(gamma, ratio, $0, $1) }
}

public func isentropicMachFromPressureRatio(_ gamma: Double, _ ratio: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isentropic_mach_from_pressure_ratio(gamma, ratio, $0, $1) }
}

public func isentropicMachFromPressureRatio(_ gamma: Float, _ ratio: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isentropic_mach_from_pressure_ratio_f32(gamma, ratio, $0, $1) }
}

public func isentropicMachFromDensityRatio(_ gamma: Double, _ ratio: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isentropic_mach_from_density_ratio(gamma, ratio, $0, $1) }
}

public func isentropicMachFromDensityRatio(_ gamma: Float, _ ratio: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isentropic_mach_from_density_ratio_f32(gamma, ratio, $0, $1) }
}

public func isentropicMachFromAreaRatio(_ gamma: Double, _ ratio: Double, _ regime: Int32) throws -> Double {
    try callScalar(Double.self) { rm_comp_isentropic_mach_from_area_ratio(gamma, ratio, regime, $0, $1) }
}

public func isentropicMachFromAreaRatio(_ gamma: Float, _ ratio: Float, _ regime: Int32) throws -> Float {
    try callScalar(Float.self) { rm_comp_isentropic_mach_from_area_ratio_f32(gamma, ratio, regime, $0, $1) }
}

public func normalShockMach(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_normal_shock_mach(gamma, mach, $0, $1) }
}

public func normalShockMach(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_normal_shock_mach_f32(gamma, mach, $0, $1) }
}

public func normalShockPressureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_normal_shock_pressure_ratio(gamma, mach, $0, $1) }
}

public func normalShockPressureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_normal_shock_pressure_ratio_f32(gamma, mach, $0, $1) }
}

public func normalShockDensityRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_normal_shock_density_ratio(gamma, mach, $0, $1) }
}

public func normalShockDensityRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_normal_shock_density_ratio_f32(gamma, mach, $0, $1) }
}

public func normalShockTemperatureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_normal_shock_temperature_ratio(gamma, mach, $0, $1) }
}

public func normalShockTemperatureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_normal_shock_temperature_ratio_f32(gamma, mach, $0, $1) }
}

public func normalShockTotalPressureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_normal_shock_total_pressure_ratio(gamma, mach, $0, $1) }
}

public func normalShockTotalPressureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_normal_shock_total_pressure_ratio_f32(gamma, mach, $0, $1) }
}

public func normalShockPitotRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_normal_shock_pitot_ratio(gamma, mach, $0, $1) }
}

public func normalShockPitotRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_normal_shock_pitot_ratio_f32(gamma, mach, $0, $1) }
}

public func obliqueShockDeflection(_ gamma: Double, _ mach: Double, _ beta: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_oblique_shock_deflection(gamma, mach, beta, $0, $1) }
}

public func obliqueShockDeflection(_ gamma: Float, _ mach: Float, _ beta: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_oblique_shock_deflection_f32(gamma, mach, beta, $0, $1) }
}

public func obliqueShockDownstreamMach(_ gamma: Double, _ mach: Double, _ beta: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_oblique_shock_downstream_mach(gamma, mach, beta, $0, $1) }
}

public func obliqueShockDownstreamMach(_ gamma: Float, _ mach: Float, _ beta: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_oblique_shock_downstream_mach_f32(gamma, mach, beta, $0, $1) }
}

public func obliqueShockMaxDeflection(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_oblique_shock_max_deflection(gamma, mach, $0, $1) }
}

public func obliqueShockMaxDeflection(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_oblique_shock_max_deflection_f32(gamma, mach, $0, $1) }
}

public func obliqueShockMaxDeflectionWaveAngle(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_oblique_shock_max_deflection_wave_angle(gamma, mach, $0, $1) }
}

public func obliqueShockMaxDeflectionWaveAngle(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_oblique_shock_max_deflection_wave_angle_f32(gamma, mach, $0, $1) }
}

public func obliqueShockSonicWaveAngle(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_oblique_shock_sonic_wave_angle(gamma, mach, $0, $1) }
}

public func obliqueShockSonicWaveAngle(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_oblique_shock_sonic_wave_angle_f32(gamma, mach, $0, $1) }
}

public func obliqueShockSonicDeflection(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_oblique_shock_sonic_deflection(gamma, mach, $0, $1) }
}

public func obliqueShockSonicDeflection(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_oblique_shock_sonic_deflection_f32(gamma, mach, $0, $1) }
}

public func prandtlMeyerAngle(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_prandtl_meyer_angle(gamma, mach, $0, $1) }
}

public func prandtlMeyerAngle(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_prandtl_meyer_angle_f32(gamma, mach, $0, $1) }
}

public func prandtlMeyerMaxAngle(_ gamma: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_prandtl_meyer_max_angle(gamma, $0, $1) }
}

public func prandtlMeyerMaxAngle(_ gamma: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_prandtl_meyer_max_angle_f32(gamma, $0, $1) }
}

public func prandtlMeyerMach(_ gamma: Double, _ nu: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_prandtl_meyer_mach(gamma, nu, $0, $1) }
}

public func prandtlMeyerMach(_ gamma: Float, _ nu: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_prandtl_meyer_mach_f32(gamma, nu, $0, $1) }
}

public func expansionFanMach(_ gamma: Double, _ mach: Double, _ turn: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_expansion_fan_mach(gamma, mach, turn, $0, $1) }
}

public func expansionFanMach(_ gamma: Float, _ mach: Float, _ turn: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_expansion_fan_mach_f32(gamma, mach, turn, $0, $1) }
}

public func machAngle(_ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_mach_angle(mach, $0, $1) }
}

public func machAngle(_ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_mach_angle_f32(mach, $0, $1) }
}

public func fannoTemperatureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_fanno_temperature_ratio(gamma, mach, $0, $1) }
}

public func fannoTemperatureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_fanno_temperature_ratio_f32(gamma, mach, $0, $1) }
}

public func fannoPressureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_fanno_pressure_ratio(gamma, mach, $0, $1) }
}

public func fannoPressureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_fanno_pressure_ratio_f32(gamma, mach, $0, $1) }
}

public func fannoDensityRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_fanno_density_ratio(gamma, mach, $0, $1) }
}

public func fannoDensityRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_fanno_density_ratio_f32(gamma, mach, $0, $1) }
}

public func fannoVelocityRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_fanno_velocity_ratio(gamma, mach, $0, $1) }
}

public func fannoVelocityRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_fanno_velocity_ratio_f32(gamma, mach, $0, $1) }
}

public func fannoTotalPressureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_fanno_total_pressure_ratio(gamma, mach, $0, $1) }
}

public func fannoTotalPressureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_fanno_total_pressure_ratio_f32(gamma, mach, $0, $1) }
}

public func fannoFrictionParameter(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_fanno_friction_parameter(gamma, mach, $0, $1) }
}

public func fannoFrictionParameter(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_fanno_friction_parameter_f32(gamma, mach, $0, $1) }
}

public func rayleighPressureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_rayleigh_pressure_ratio(gamma, mach, $0, $1) }
}

public func rayleighPressureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_rayleigh_pressure_ratio_f32(gamma, mach, $0, $1) }
}

public func rayleighTemperatureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_rayleigh_temperature_ratio(gamma, mach, $0, $1) }
}

public func rayleighTemperatureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_rayleigh_temperature_ratio_f32(gamma, mach, $0, $1) }
}

public func rayleighDensityRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_rayleigh_density_ratio(gamma, mach, $0, $1) }
}

public func rayleighDensityRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_rayleigh_density_ratio_f32(gamma, mach, $0, $1) }
}

public func rayleighVelocityRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_rayleigh_velocity_ratio(gamma, mach, $0, $1) }
}

public func rayleighVelocityRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_rayleigh_velocity_ratio_f32(gamma, mach, $0, $1) }
}

public func rayleighTotalTemperatureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_rayleigh_total_temperature_ratio(gamma, mach, $0, $1) }
}

public func rayleighTotalTemperatureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_rayleigh_total_temperature_ratio_f32(gamma, mach, $0, $1) }
}

public func rayleighTotalPressureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_rayleigh_total_pressure_ratio(gamma, mach, $0, $1) }
}

public func rayleighTotalPressureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_rayleigh_total_pressure_ratio_f32(gamma, mach, $0, $1) }
}

public func normalShockMachFromPressureRatio(_ gamma: Double, _ ratio: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_normal_shock_mach_from_pressure_ratio(gamma, ratio, $0, $1) }
}

public func normalShockMachFromPressureRatio(_ gamma: Float, _ ratio: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_normal_shock_mach_from_pressure_ratio_f32(gamma, ratio, $0, $1) }
}

public func normalShockMachFromDensityRatio(_ gamma: Double, _ ratio: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_normal_shock_mach_from_density_ratio(gamma, ratio, $0, $1) }
}

public func normalShockMachFromDensityRatio(_ gamma: Float, _ ratio: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_normal_shock_mach_from_density_ratio_f32(gamma, ratio, $0, $1) }
}

public func normalShockMachFromTemperatureRatio(_ gamma: Double, _ ratio: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_normal_shock_mach_from_temperature_ratio(gamma, ratio, $0, $1) }
}

public func normalShockMachFromTemperatureRatio(_ gamma: Float, _ ratio: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_normal_shock_mach_from_temperature_ratio_f32(gamma, ratio, $0, $1) }
}

public func normalShockMachFromTotalPressureRatio(_ gamma: Double, _ ratio: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_normal_shock_mach_from_total_pressure_ratio(gamma, ratio, $0, $1) }
}

public func normalShockMachFromTotalPressureRatio(_ gamma: Float, _ ratio: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_normal_shock_mach_from_total_pressure_ratio_f32(gamma, ratio, $0, $1) }
}

public func normalShockMachFromDownstreamMach(_ gamma: Double, _ mach2: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_normal_shock_mach_from_downstream_mach(gamma, mach2, $0, $1) }
}

public func normalShockMachFromDownstreamMach(_ gamma: Float, _ mach2: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_normal_shock_mach_from_downstream_mach_f32(gamma, mach2, $0, $1) }
}

public func fannoMachFromTemperatureRatio(_ gamma: Double, _ ratio: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_fanno_mach_from_temperature_ratio(gamma, ratio, $0, $1) }
}

public func fannoMachFromTemperatureRatio(_ gamma: Float, _ ratio: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_fanno_mach_from_temperature_ratio_f32(gamma, ratio, $0, $1) }
}

public func fannoMachFromPressureRatio(_ gamma: Double, _ ratio: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_fanno_mach_from_pressure_ratio(gamma, ratio, $0, $1) }
}

public func fannoMachFromPressureRatio(_ gamma: Float, _ ratio: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_fanno_mach_from_pressure_ratio_f32(gamma, ratio, $0, $1) }
}

public func rayleighMachFromPressureRatio(_ gamma: Double, _ ratio: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_rayleigh_mach_from_pressure_ratio(gamma, ratio, $0, $1) }
}

public func rayleighMachFromPressureRatio(_ gamma: Float, _ ratio: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_rayleigh_mach_from_pressure_ratio_f32(gamma, ratio, $0, $1) }
}

public func fannoMachFromFrictionParameter(_ gamma: Double, _ value: Double, _ regime: Int32) throws -> Double {
    try callScalar(Double.self) { rm_comp_fanno_mach_from_friction_parameter(gamma, value, regime, $0, $1) }
}

public func fannoMachFromFrictionParameter(_ gamma: Float, _ value: Float, _ regime: Int32) throws -> Float {
    try callScalar(Float.self) { rm_comp_fanno_mach_from_friction_parameter_f32(gamma, value, regime, $0, $1) }
}

public func fannoMachFromTotalPressureRatio(_ gamma: Double, _ ratio: Double, _ regime: Int32) throws -> Double {
    try callScalar(Double.self) { rm_comp_fanno_mach_from_total_pressure_ratio(gamma, ratio, regime, $0, $1) }
}

public func fannoMachFromTotalPressureRatio(_ gamma: Float, _ ratio: Float, _ regime: Int32) throws -> Float {
    try callScalar(Float.self) { rm_comp_fanno_mach_from_total_pressure_ratio_f32(gamma, ratio, regime, $0, $1) }
}

public func rayleighMachFromTotalTemperatureRatio(_ gamma: Double, _ ratio: Double, _ regime: Int32) throws -> Double {
    try callScalar(Double.self) { rm_comp_rayleigh_mach_from_total_temperature_ratio(gamma, ratio, regime, $0, $1) }
}

public func rayleighMachFromTotalTemperatureRatio(_ gamma: Float, _ ratio: Float, _ regime: Int32) throws -> Float {
    try callScalar(Float.self) { rm_comp_rayleigh_mach_from_total_temperature_ratio_f32(gamma, ratio, regime, $0, $1) }
}

public func rayleighMachFromTotalPressureRatio(_ gamma: Double, _ ratio: Double, _ regime: Int32) throws -> Double {
    try callScalar(Double.self) { rm_comp_rayleigh_mach_from_total_pressure_ratio(gamma, ratio, regime, $0, $1) }
}

public func rayleighMachFromTotalPressureRatio(_ gamma: Float, _ ratio: Float, _ regime: Int32) throws -> Float {
    try callScalar(Float.self) { rm_comp_rayleigh_mach_from_total_pressure_ratio_f32(gamma, ratio, regime, $0, $1) }
}

public func obliqueShockWaveAngle(_ gamma: Double, _ mach: Double, _ theta: Double, _ branch: Int32) throws -> Double {
    try callScalar(Double.self) { rm_comp_oblique_shock_wave_angle(gamma, mach, theta, branch, $0, $1) }
}

public func obliqueShockWaveAngle(_ gamma: Float, _ mach: Float, _ theta: Float, _ branch: Int32) throws -> Float {
    try callScalar(Float.self) { rm_comp_oblique_shock_wave_angle_f32(gamma, mach, theta, branch, $0, $1) }
}

public func nozzleMassFlowParameter(_ mach: Double, _ k: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_nozzle_mass_flow_parameter(mach, k, $0, $1) }
}

public func nozzleMassFlowParameter(_ mach: Float, _ k: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_nozzle_mass_flow_parameter_f32(mach, k, $0, $1) }
}

public func nozzleChokedFlowParameter(_ k: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_nozzle_choked_flow_parameter(k, $0, $1) }
}

public func nozzleChokedFlowParameter(_ k: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_nozzle_choked_flow_parameter_f32(k, $0, $1) }
}

public func nozzleMassFlow(_ area: Double, _ mach: Double, _ p0: Double, _ t0: Double, _ k: Double, _ r: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_nozzle_mass_flow(area, mach, p0, t0, k, r, $0, $1) }
}

public func nozzleMassFlow(_ area: Float, _ mach: Float, _ p0: Float, _ t0: Float, _ k: Float, _ r: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_nozzle_mass_flow_f32(area, mach, p0, t0, k, r, $0, $1) }
}

public func nozzleChokedMassFlow(_ throatArea: Double, _ p0: Double, _ t0: Double, _ k: Double, _ r: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_nozzle_choked_mass_flow(throatArea, p0, t0, k, r, $0, $1) }
}

public func nozzleChokedMassFlow(_ throatArea: Float, _ p0: Float, _ t0: Float, _ k: Float, _ r: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_nozzle_choked_mass_flow_f32(throatArea, p0, t0, k, r, $0, $1) }
}

public func nozzleThroatAreaForMassFlow(_ mdot: Double, _ p0: Double, _ t0: Double, _ k: Double, _ r: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_nozzle_throat_area_for_mass_flow(mdot, p0, t0, k, r, $0, $1) }
}

public func nozzleThroatAreaForMassFlow(_ mdot: Float, _ p0: Float, _ t0: Float, _ k: Float, _ r: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_nozzle_throat_area_for_mass_flow_f32(mdot, p0, t0, k, r, $0, $1) }
}

public func nozzleCriticalPressureRatio(_ k: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_nozzle_critical_pressure_ratio(k, $0, $1) }
}

public func nozzleCriticalPressureRatio(_ k: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_nozzle_critical_pressure_ratio_f32(k, $0, $1) }
}

public func nozzleThrustCoefficient(_ areaRatio: Double, _ ambientPressureRatio: Double, _ k: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_nozzle_thrust_coefficient(areaRatio, ambientPressureRatio, k, $0, $1) }
}

public func nozzleThrustCoefficient(_ areaRatio: Float, _ ambientPressureRatio: Float, _ k: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_nozzle_thrust_coefficient_f32(areaRatio, ambientPressureRatio, k, $0, $1) }
}

public func nozzleThrust(_ throatArea: Double, _ p0: Double, _ coefficient: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_nozzle_thrust(throatArea, p0, coefficient, $0, $1) }
}

public func nozzleThrust(_ throatArea: Float, _ p0: Float, _ coefficient: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_nozzle_thrust_f32(throatArea, p0, coefficient, $0, $1) }
}

public func nozzleCharacteristicVelocity(_ t0: Double, _ k: Double, _ r: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_nozzle_characteristic_velocity(t0, k, r, $0, $1) }
}

public func nozzleCharacteristicVelocity(_ t0: Float, _ k: Float, _ r: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_nozzle_characteristic_velocity_f32(t0, k, r, $0, $1) }
}

public func nozzleSpecificImpulse(_ thrustCoefficient: Double, _ characteristicVelocity: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_nozzle_specific_impulse(thrustCoefficient, characteristicVelocity, $0, $1) }
}

public func nozzleSpecificImpulse(_ thrustCoefficient: Float, _ characteristicVelocity: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_nozzle_specific_impulse_f32(thrustCoefficient, characteristicVelocity, $0, $1) }
}

public func nozzleDischargeMassFlow(_ area: Double, _ p0: Double, _ t0: Double, _ backPressure: Double, _ k: Double, _ r: Double, _ dischargeCoefficient: Double) throws -> [Double] {
    try callMulti(Double.self, 2) { rm_comp_nozzle_discharge_mass_flow(area, p0, t0, backPressure, k, r, dischargeCoefficient, $0, $1) }
}

public func nozzleDischargeMassFlow(_ area: Float, _ p0: Float, _ t0: Float, _ backPressure: Float, _ k: Float, _ r: Float, _ dischargeCoefficient: Float) throws -> [Float] {
    try callMulti(Float.self, 2) { rm_comp_nozzle_discharge_mass_flow_f32(area, p0, t0, backPressure, k, r, dischargeCoefficient, $0, $1) }
}

public func nozzlePressureRatios(_ areaRatio: Double, _ k: Double) throws -> [Double] {
    try callMulti(Double.self, 3) { rm_comp_nozzle_pressure_ratios(areaRatio, k, $0, $1) }
}

public func nozzlePressureRatios(_ areaRatio: Float, _ k: Float) throws -> [Float] {
    try callMulti(Float.self, 3) { rm_comp_nozzle_pressure_ratios_f32(areaRatio, k, $0, $1) }
}

public func nozzleShockLocation(_ areaRatio: Double, _ backPressureRatio: Double, _ k: Double) throws -> [Double] {
    try callMulti(Double.self, 4) { rm_comp_nozzle_shock_location(areaRatio, backPressureRatio, k, $0, $1) }
}

public func nozzleShockLocation(_ areaRatio: Float, _ backPressureRatio: Float, _ k: Float) throws -> [Float] {
    try callMulti(Float.self, 4) { rm_comp_nozzle_shock_location_f32(areaRatio, backPressureRatio, k, $0, $1) }
}

public func isothermalWorkCompression(_ p1: Double, _ p2: Double, _ t: Double, _ z: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isothermal_work_compression(p1, p2, t, z, $0, $1) }
}

public func isothermalWorkCompression(_ p1: Float, _ p2: Float, _ t: Float, _ z: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isothermal_work_compression_f32(p1, p2, t, z, $0, $1) }
}

public func isentropicWorkCompression(_ t1: Double, _ k: Double, _ p1: Double, _ p2: Double, _ z: Double, _ eta: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isentropic_work_compression(t1, k, p1, p2, z, eta, $0, $1) }
}

public func isentropicWorkCompression(_ t1: Float, _ k: Float, _ p1: Float, _ p2: Float, _ z: Float, _ eta: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isentropic_work_compression_f32(t1, k, p1, p2, z, eta, $0, $1) }
}

public func isentropicTRiseCompression(_ t1: Double, _ p1: Double, _ p2: Double, _ k: Double, _ eta: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isentropic_t_rise_compression(t1, p1, p2, k, eta, $0, $1) }
}

public func isentropicTRiseCompression(_ t1: Float, _ p1: Float, _ p2: Float, _ k: Float, _ eta: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isentropic_t_rise_compression_f32(t1, p1, p2, k, eta, $0, $1) }
}

public func polytropicExponent(_ k: Double, _ etaP: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_polytropic_exponent(k, etaP, $0, $1) }
}

public func polytropicExponent(_ k: Float, _ etaP: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_polytropic_exponent_f32(k, etaP, $0, $1) }
}

public func polytropicEfficiencyFromExponent(_ k: Double, _ n: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_polytropic_efficiency_from_exponent(k, n, $0, $1) }
}

public func polytropicEfficiencyFromExponent(_ k: Float, _ n: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_polytropic_efficiency_from_exponent_f32(k, n, $0, $1) }
}

public func isentropicEfficiencyFromPolytropic(_ pressureRatio: Double, _ k: Double, _ etaP: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isentropic_efficiency_from_polytropic(pressureRatio, k, etaP, $0, $1) }
}

public func isentropicEfficiencyFromPolytropic(_ pressureRatio: Float, _ k: Float, _ etaP: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isentropic_efficiency_from_polytropic_f32(pressureRatio, k, etaP, $0, $1) }
}

public func polytropicEfficiencyFromIsentropic(_ pressureRatio: Double, _ k: Double, _ etaS: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_polytropic_efficiency_from_isentropic(pressureRatio, k, etaS, $0, $1) }
}

public func polytropicEfficiencyFromIsentropic(_ pressureRatio: Float, _ k: Float, _ etaS: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_polytropic_efficiency_from_isentropic_f32(pressureRatio, k, etaS, $0, $1) }
}

public func compressionPower(_ workPerMol: Double, _ molarFlow: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_compression_power(workPerMol, molarFlow, $0, $1) }
}

public func compressionPower(_ workPerMol: Float, _ molarFlow: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_compression_power_f32(workPerMol, molarFlow, $0, $1) }
}

public func compressionPowerMass(_ workPerMol: Double, _ molarMass: Double, _ massFlow: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_compression_power_mass(workPerMol, molarMass, massFlow, $0, $1) }
}

public func compressionPowerMass(_ workPerMol: Float, _ molarMass: Float, _ massFlow: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_compression_power_mass_f32(workPerMol, molarMass, massFlow, $0, $1) }
}

public func nozzleRegime(_ areaRatio: Double, _ backPressureRatio: Double, _ k: Double) throws -> Int32 {
    try callInt { rm_comp_nozzle_regime(areaRatio, backPressureRatio, k, $0, $1) }
}

public func pipelineFlow(_ formula: Int32, _ input: PipelineInput) throws -> Double {
    try withUnsafePointer(to: input.c) { p in try callScalar(Double.self) { rm_comp_pipeline_flow(formula, p, $0, $1) } }
}

public func pipelineFlowAll(_ input: PipelineInput) throws -> [Double] {
    try withUnsafePointer(to: input.c) { p in try callMulti(Double.self, 8) { rm_comp_pipeline_flow_all(p, $0, $1) } }
}

public func pipelineInletPressure(_ formula: Int32, _ input: PipelineInput, _ q: Double) throws -> Double {
    try withUnsafePointer(to: input.c) { p in try callScalar(Double.self) { rm_comp_pipeline_inlet_pressure(formula, p, q, $0, $1) } }
}

public func pipelineOutletPressure(_ formula: Int32, _ input: PipelineInput, _ q: Double) throws -> Double {
    try withUnsafePointer(to: input.c) { p in try callScalar(Double.self) { rm_comp_pipeline_outlet_pressure(formula, p, q, $0, $1) } }
}

public func pipelineLength(_ formula: Int32, _ input: PipelineInput, _ q: Double) throws -> Double {
    try withUnsafePointer(to: input.c) { p in try callScalar(Double.self) { rm_comp_pipeline_length(formula, p, q, $0, $1) } }
}

public func pipelineDiameter(_ formula: Int32, _ input: PipelineInput, _ q: Double) throws -> Double {
    try withUnsafePointer(to: input.c) { p in try callScalar(Double.self) { rm_comp_pipeline_diameter(formula, p, q, $0, $1) } }
}

public func nozzleRegime(_ areaRatio: Float, _ backPressureRatio: Float, _ k: Float) throws -> Int32 {
    try callInt { rm_comp_nozzle_regime_f32(areaRatio, backPressureRatio, k, $0, $1) }
}

public func pipelineFlow(_ formula: Int32, _ input: PipelineInputF32) throws -> Float {
    try withUnsafePointer(to: input.c) { p in try callScalar(Float.self) { rm_comp_pipeline_flow_f32(formula, p, $0, $1) } }
}

public func pipelineFlowAll(_ input: PipelineInputF32) throws -> [Float] {
    try withUnsafePointer(to: input.c) { p in try callMulti(Float.self, 8) { rm_comp_pipeline_flow_all_f32(p, $0, $1) } }
}

public func pipelineInletPressure(_ formula: Int32, _ input: PipelineInputF32, _ q: Float) throws -> Float {
    try withUnsafePointer(to: input.c) { p in try callScalar(Float.self) { rm_comp_pipeline_inlet_pressure_f32(formula, p, q, $0, $1) } }
}

public func pipelineOutletPressure(_ formula: Int32, _ input: PipelineInputF32, _ q: Float) throws -> Float {
    try withUnsafePointer(to: input.c) { p in try callScalar(Float.self) { rm_comp_pipeline_outlet_pressure_f32(formula, p, q, $0, $1) } }
}

public func pipelineLength(_ formula: Int32, _ input: PipelineInputF32, _ q: Float) throws -> Float {
    try withUnsafePointer(to: input.c) { p in try callScalar(Float.self) { rm_comp_pipeline_length_f32(formula, p, q, $0, $1) } }
}

public func pipelineDiameter(_ formula: Int32, _ input: PipelineInputF32, _ q: Float) throws -> Float {
    try withUnsafePointer(to: input.c) { p in try callScalar(Float.self) { rm_comp_pipeline_diameter_f32(formula, p, q, $0, $1) } }
}

public func isothermalChokePressureRatio(_ loss: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isothermal_choke_pressure_ratio(loss, $0, $1) }
}

public func isothermalMassFlux(_ p1: Double, _ p2: Double, _ temperature: Double, _ gasConstant: Double, _ frictionFactor: Double, _ length: Double, _ diameter: Double) throws -> [Double] {
    try callMulti(Double.self, 3) { rm_comp_isothermal_mass_flux(p1, p2, temperature, gasConstant, frictionFactor, length, diameter, $0, $1) }
}

public func isothermalOutletPressure(_ p1: Double, _ massFlux: Double, _ temperature: Double, _ gasConstant: Double, _ frictionFactor: Double, _ length: Double, _ diameter: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isothermal_outlet_pressure(p1, massFlux, temperature, gasConstant, frictionFactor, length, diameter, $0, $1) }
}

public func isothermalInletPressure(_ p2: Double, _ massFlux: Double, _ temperature: Double, _ gasConstant: Double, _ frictionFactor: Double, _ length: Double, _ diameter: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_isothermal_inlet_pressure(p2, massFlux, temperature, gasConstant, frictionFactor, length, diameter, $0, $1) }
}

public func adiabaticMassFlux(_ gamma: Double, _ p1: Double, _ t1: Double, _ p2: Double, _ gasConstant: Double, _ loss: Double) throws -> [Double] {
    try callMulti(Double.self, 6) { rm_comp_adiabatic_mass_flux(gamma, p1, t1, p2, gasConstant, loss, $0, $1) }
}

public func volumetricFlowAtReference(_ massFlow: Double, _ gasConstant: Double, _ referencePressure: Double, _ referenceTemperature: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_volumetric_flow_at_reference(massFlow, gasConstant, referencePressure, referenceTemperature, $0, $1) }
}

public func isothermalChokePressureRatio(_ loss: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isothermal_choke_pressure_ratio_f32(loss, $0, $1) }
}

public func isothermalMassFlux(_ p1: Float, _ p2: Float, _ temperature: Float, _ gasConstant: Float, _ frictionFactor: Float, _ length: Float, _ diameter: Float) throws -> [Float] {
    try callMulti(Float.self, 3) { rm_comp_isothermal_mass_flux_f32(p1, p2, temperature, gasConstant, frictionFactor, length, diameter, $0, $1) }
}

public func isothermalOutletPressure(_ p1: Float, _ massFlux: Float, _ temperature: Float, _ gasConstant: Float, _ frictionFactor: Float, _ length: Float, _ diameter: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isothermal_outlet_pressure_f32(p1, massFlux, temperature, gasConstant, frictionFactor, length, diameter, $0, $1) }
}

public func isothermalInletPressure(_ p2: Float, _ massFlux: Float, _ temperature: Float, _ gasConstant: Float, _ frictionFactor: Float, _ length: Float, _ diameter: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_isothermal_inlet_pressure_f32(p2, massFlux, temperature, gasConstant, frictionFactor, length, diameter, $0, $1) }
}

public func adiabaticMassFlux(_ gamma: Float, _ p1: Float, _ t1: Float, _ p2: Float, _ gasConstant: Float, _ loss: Float) throws -> [Float] {
    try callMulti(Float.self, 6) { rm_comp_adiabatic_mass_flux_f32(gamma, p1, t1, p2, gasConstant, loss, $0, $1) }
}

public func volumetricFlowAtReference(_ massFlow: Float, _ gasConstant: Float, _ referencePressure: Float, _ referenceTemperature: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_volumetric_flow_at_reference_f32(massFlow, gasConstant, referencePressure, referenceTemperature, $0, $1) }
}

public func conicalShockFlowTaylorMaccoll(_ gamma: Double, _ mach: Double, _ beta: Double) throws -> [Double] {
    try callMulti(Double.self, 3) { rm_comp_conical_shock_flow_taylor_maccoll(gamma, mach, beta, $0, $1) }
}

public func conicalShockFlowTaylorMaccoll(_ gamma: Float, _ mach: Float, _ beta: Float) throws -> [Float] {
    try callMulti(Float.self, 3) { rm_comp_conical_shock_flow_taylor_maccoll_f32(gamma, mach, beta, $0, $1) }
}

public func conicalShockMaxConeAngleTaylorMaccoll(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_conical_shock_max_cone_angle_taylor_maccoll(gamma, mach, $0, $1) }
}

public func conicalShockMaxConeAngleTaylorMaccoll(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32(gamma, mach, $0, $1) }
}

public func conicalShockWaveAngleTaylorMaccoll(_ gamma: Double, _ mach: Double, _ theta: Double, _ branch: Int32) throws -> Double {
    try callScalar(Double.self) { rm_comp_conical_shock_wave_angle_taylor_maccoll(gamma, mach, theta, branch, $0, $1) }
}

public func conicalShockWaveAngleTaylorMaccoll(_ gamma: Float, _ mach: Float, _ theta: Float, _ branch: Int32) throws -> Float {
    try callScalar(Float.self) { rm_comp_conical_shock_wave_angle_taylor_maccoll_f32(gamma, mach, theta, branch, $0, $1) }
}

public func shockPolarVelocity(_ gamma: Double, _ mach: Double, _ beta: Double) throws -> [Double] {
    try callMulti(Double.self, 2) { rm_comp_shock_polar_velocity(gamma, mach, beta, $0, $1) }
}

public func shockPolarVelocity(_ gamma: Float, _ mach: Float, _ beta: Float) throws -> [Float] {
    try callMulti(Float.self, 2) { rm_comp_shock_polar_velocity_f32(gamma, mach, beta, $0, $1) }
}

public func shockPolarPressure(_ gamma: Double, _ mach: Double, _ beta: Double) throws -> [Double] {
    try callMulti(Double.self, 2) { rm_comp_shock_polar_pressure(gamma, mach, beta, $0, $1) }
}

public func shockPolarPressure(_ gamma: Float, _ mach: Float, _ beta: Float) throws -> [Float] {
    try callMulti(Float.self, 2) { rm_comp_shock_polar_pressure_f32(gamma, mach, beta, $0, $1) }
}

public func obliqueShockRegularReflection(_ gamma: Double, _ mach: Double, _ beta: Double, _ branch: Int32) throws -> [Double] {
    try callMulti(Double.self, 6) { rm_comp_oblique_shock_regular_reflection(gamma, mach, beta, branch, $0, $1) }
}

public func obliqueShockRegularReflection(_ gamma: Float, _ mach: Float, _ beta: Float, _ branch: Int32) throws -> [Float] {
    try callMulti(Float.self, 6) { rm_comp_oblique_shock_regular_reflection_f32(gamma, mach, beta, branch, $0, $1) }
}

public func endWallReflectedShockPressureRatio(_ gamma: Double, _ mach: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_end_wall_reflected_shock_pressure_ratio(gamma, mach, $0, $1) }
}

public func endWallReflectedShockPressureRatio(_ gamma: Float, _ mach: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_end_wall_reflected_shock_pressure_ratio_f32(gamma, mach, $0, $1) }
}

public func vibrationalGamma(_ gamma: Double, _ thetaV: Double, _ temperature: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_vibrational_gamma(gamma, thetaV, temperature, $0, $1) }
}

public func vibrationalGamma(_ gamma: Float, _ thetaV: Float, _ temperature: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_vibrational_gamma_f32(gamma, thetaV, temperature, $0, $1) }
}

public func vibrationalIsentropicMach(_ gamma: Double, _ thetaV: Double, _ totalTemperature: Double, _ temperature: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_vibrational_isentropic_mach(gamma, thetaV, totalTemperature, temperature, $0, $1) }
}

public func vibrationalIsentropicMach(_ gamma: Float, _ thetaV: Float, _ totalTemperature: Float, _ temperature: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_vibrational_isentropic_mach_f32(gamma, thetaV, totalTemperature, temperature, $0, $1) }
}

public func vibrationalIsentropicPressureRatio(_ gamma: Double, _ thetaV: Double, _ totalTemperature: Double, _ temperature: Double) throws -> Double {
    try callScalar(Double.self) { rm_comp_vibrational_isentropic_pressure_ratio(gamma, thetaV, totalTemperature, temperature, $0, $1) }
}

public func vibrationalIsentropicPressureRatio(_ gamma: Float, _ thetaV: Float, _ totalTemperature: Float, _ temperature: Float) throws -> Float {
    try callScalar(Float.self) { rm_comp_vibrational_isentropic_pressure_ratio_f32(gamma, thetaV, totalTemperature, temperature, $0, $1) }
}

public func vibrationalNormalShock(_ gamma: Double, _ thetaV: Double, _ mach: Double, _ temperature: Double) throws -> [Double] {
    try callMulti(Double.self, 3) { rm_comp_vibrational_normal_shock(gamma, thetaV, mach, temperature, $0, $1) }
}

public func vibrationalNormalShock(_ gamma: Float, _ thetaV: Float, _ mach: Float, _ temperature: Float) throws -> [Float] {
    try callMulti(Float.self, 3) { rm_comp_vibrational_normal_shock_f32(gamma, thetaV, mach, temperature, $0, $1) }
}


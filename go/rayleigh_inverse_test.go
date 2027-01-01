package fluidcompressible

import (
	"io/fs"
	"regexp"
	"testing"
)

func rayleighInverseCases[T Float]() []inverseCase {
	return []inverseCase{
		{"total_temperature_ratio", RayleighTotalTemperatureRatio[T], RayleighMachFromTotalTemperatureRatio[T], [4]int{133, 25, 133, 25}, []float64{1, 1}, []float64{1.1}},
		{"total_pressure_ratio", RayleighTotalPressureRatio[T], RayleighMachFromTotalPressureRatio[T], [4]int{139, 29, 136, 29}, []float64{1, 1}, []float64{0.5}},
		{"pressure_ratio", RayleighPressureRatio[T], RayleighMachFromPressureRatio[T], [4]int{127, 20, 127, 20}, nil, []float64{0, 3}},
	}
}

func TestRayleighMachFromTotalTemperatureRatioReplayAndRoundTrips(t *testing.T) {
	checkInverses[float64](t, "rayleigh", rayleighInverseCases[float64]())
	checkInverses[float32](t, "rayleigh", rayleighInverseCases[float32]())
	require(t, must(RayleighMachFromTotalTemperatureRatio(1.4, 0.0, RegimeSubsonic)) == 0, "zero temperature")
	require(t, must(RayleighMachFromPressureRatio(1.4, 2.4)) == 0, "zero Mach")
}

// pendingGo lists, by full name, the Rust functions that Go does not have yet. The Go row for
// uncertain numbers empties it. The test fails for a Rust function that is missing in Go and not
// in this list, for a name here that has a Go function, and for a name here that is no longer in
// Rust.
var pendingGo = map[string]bool{
	"fanno_mach_from_friction_parameter_propagate":          true,
	"fanno_mach_from_friction_parameter_u":                  true,
	"fanno_mach_from_pressure_ratio_propagate":              true,
	"fanno_mach_from_pressure_ratio_u":                      true,
	"fanno_mach_from_temperature_ratio_propagate":           true,
	"fanno_mach_from_temperature_ratio_u":                   true,
	"fanno_mach_from_total_pressure_ratio_propagate":        true,
	"fanno_mach_from_total_pressure_ratio_u":                true,
	"isentropic_mach_from_pressure_ratio_propagate":         true,
	"isentropic_mach_from_pressure_ratio_u":                 true,
	"isentropic_mach_from_temperature_ratio_propagate":      true,
	"isentropic_mach_from_temperature_ratio_u":              true,
	"fanno_density_ratio_propagate":                         true,
	"fanno_density_ratio_u":                                 true,
	"fanno_friction_parameter_propagate":                    true,
	"fanno_friction_parameter_u":                            true,
	"fanno_pressure_ratio_propagate":                        true,
	"fanno_pressure_ratio_u":                                true,
	"fanno_temperature_ratio_propagate":                     true,
	"fanno_temperature_ratio_u":                             true,
	"fanno_total_pressure_ratio_propagate":                  true,
	"fanno_total_pressure_ratio_u":                          true,
	"fanno_velocity_ratio_propagate":                        true,
	"fanno_velocity_ratio_u":                                true,
	"isentropic_area_ratio_propagate":                       true,
	"isentropic_area_ratio_u":                               true,
	"isentropic_density_ratio_propagate":                    true,
	"isentropic_density_ratio_u":                            true,
	"isentropic_mach_from_area_ratio_propagate":             true,
	"isentropic_mach_from_area_ratio_u":                     true,
	"isentropic_mach_from_density_ratio_propagate":          true,
	"isentropic_mach_from_density_ratio_u":                  true,
	"isentropic_pressure_ratio_propagate":                   true,
	"isentropic_pressure_ratio_u":                           true,
	"isentropic_temperature_ratio_propagate":                true,
	"isentropic_temperature_ratio_u":                        true,
	"normal_shock_density_ratio_propagate":                  true,
	"normal_shock_density_ratio_u":                          true,
	"normal_shock_mach_from_density_ratio_propagate":        true,
	"normal_shock_mach_from_density_ratio_u":                true,
	"normal_shock_mach_from_downstream_mach_propagate":      true,
	"normal_shock_mach_from_downstream_mach_u":              true,
	"normal_shock_mach_from_pressure_ratio_propagate":       true,
	"normal_shock_mach_from_pressure_ratio_u":               true,
	"normal_shock_mach_from_temperature_ratio_propagate":    true,
	"normal_shock_mach_from_temperature_ratio_u":            true,
	"normal_shock_mach_from_total_pressure_ratio_propagate": true,
	"normal_shock_mach_from_total_pressure_ratio_u":         true,
	"normal_shock_mach_propagate":                           true,
	"normal_shock_mach_u":                                   true,
	"normal_shock_pitot_ratio_propagate":                    true,
	"normal_shock_pitot_ratio_u":                            true,
	"normal_shock_pressure_ratio_propagate":                 true,
	"normal_shock_pressure_ratio_u":                         true,
	"normal_shock_temperature_ratio_propagate":              true,
	"normal_shock_temperature_ratio_u":                      true,
	"normal_shock_total_pressure_ratio_propagate":           true,
	"normal_shock_total_pressure_ratio_u":                   true,
	"oblique_shock_deflection_propagate":                    true,
	"oblique_shock_deflection_u":                            true,
	"oblique_shock_downstream_mach_propagate":               true,
	"oblique_shock_downstream_mach_u":                       true,
	"oblique_shock_max_deflection_propagate":                true,
	"oblique_shock_max_deflection_u":                        true,
	"oblique_shock_max_deflection_wave_angle_propagate":     true,
	"oblique_shock_max_deflection_wave_angle_u":             true,
	"oblique_shock_sonic_deflection_propagate":              true,
	"oblique_shock_sonic_deflection_u":                      true,
	"oblique_shock_sonic_wave_angle_propagate":              true,
	"oblique_shock_sonic_wave_angle_u":                      true,
	"oblique_shock_wave_angle_propagate":                    true,
	"oblique_shock_wave_angle_u":                            true,
	"expansion_fan_mach_propagate":                          true,
	"expansion_fan_mach_u":                                  true,
	"mach_angle_propagate":                                  true,
	"mach_angle_u":                                          true,
	"prandtl_meyer_angle_propagate":                         true,
	"prandtl_meyer_angle_u":                                 true,
	"prandtl_meyer_mach_propagate":                          true,
	"prandtl_meyer_mach_u":                                  true,
	"prandtl_meyer_max_angle_propagate":                     true,
	"prandtl_meyer_max_angle_u":                             true,
	"rayleigh_density_ratio_propagate":                      true,
	"rayleigh_density_ratio_u":                              true,
	"rayleigh_pressure_ratio_propagate":                     true,
	"rayleigh_pressure_ratio_u":                             true,
	"rayleigh_temperature_ratio_propagate":                  true,
	"rayleigh_temperature_ratio_u":                          true,
	"rayleigh_velocity_ratio_propagate":                     true,
	"rayleigh_velocity_ratio_u":                             true,
	"conical_shock_flow_taylor_maccoll_u":                   true,
	"conical_shock_flow_taylor_maccoll_propagate":           true,
	"conical_shock_max_cone_angle_taylor_maccoll_u":         true,
	"conical_shock_max_cone_angle_taylor_maccoll_propagate": true,
	"conical_shock_wave_angle_taylor_maccoll_u":             true,
	"conical_shock_wave_angle_taylor_maccoll_propagate":     true,
	"rayleigh_total_temperature_ratio_propagate":            true,
	"rayleigh_total_temperature_ratio_u":                    true,
	"rayleigh_total_pressure_ratio_propagate":               true,
	"rayleigh_total_pressure_ratio_u":                       true,
	"rayleigh_mach_from_total_temperature_ratio_propagate":  true,
	"rayleigh_mach_from_total_temperature_ratio_u":          true,
	"rayleigh_mach_from_total_pressure_ratio_propagate":     true,
	"rayleigh_mach_from_total_pressure_ratio_u":             true,
	"rayleigh_mach_from_pressure_ratio_propagate":           true,
	"rayleigh_mach_from_pressure_ratio_u":                   true,
	"oblique_shock_regular_reflection_propagate":            true,
	"oblique_shock_regular_reflection_u":                    true,
	"end_wall_reflected_shock_pressure_ratio_propagate":     true,
	"end_wall_reflected_shock_pressure_ratio_u":             true,
	"shock_polar_velocity_propagate":                        true,
	"shock_polar_velocity_u":                                true,
	"shock_polar_pressure_propagate":                        true,
	"shock_polar_pressure_u":                                true,
	"vibrational_gamma_propagate":                           true,
	"vibrational_gamma_u":                                   true,
	"vibrational_isentropic_mach_propagate":                 true,
	"vibrational_isentropic_mach_u":                         true,
	"vibrational_isentropic_pressure_ratio_propagate":       true,
	"vibrational_isentropic_pressure_ratio_u":               true,
	"vibrational_normal_shock_propagate":                    true,
	"vibrational_normal_shock_u":                            true,
}

// rustResultTypes names, in full, the Rust result types of the uncertain forms that src/lib.rs
// re-exports. They are types, not functions; the Go row for uncertain numbers decides their form.
var rustResultTypes = map[string]bool{
	"RegularReflectionPropagated":  true,
	"RegularReflectionUncertain":   true,
	"ShockPolarPressurePropagated": true,
	"ShockPolarPressureUncertain":  true,
	"ShockPolarVelocityPropagated": true,
	"ShockPolarVelocityUncertain":  true,
	"VibrationalShockPropagated":   true,
	"VibrationalShockUncertain":    true,
}

// generatedNames lists the functions that src/generated/ declares; a tool writes them
// and their own tasks bring them to Go.
func generatedNames(t *testing.T) map[string]bool {
	t.Helper()
	dir := repoDir(t, "src/generated")
	entries, err := fs.ReadDir(dir, ".")
	require(t, err == nil, "read src/generated")
	declared := regexp.MustCompile(`(?m)^pub fn ([a-z_0-9]+)`)
	names := make(map[string]bool)
	for _, entry := range entries {
		data, err := fs.ReadFile(dir, entry.Name())
		require(t, err == nil, "read", entry.Name())
		for _, m := range declared.FindAllStringSubmatch(string(data), -1) {
			names[m[1]] = true
		}
	}
	return names
}

// Compare scalar root re-exports with concrete Go function values; batches are Rust-only.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	source := string(repoFile(t, "src/lib.rs"))
	exports := regexp.MustCompile(`(?s)(?m)^pub use ([a-z_0-9]+)::([^;]+);`)
	identifiers := regexp.MustCompile(`[A-Za-z_][A-Za-z_0-9]*`)
	generated := generatedNames(t)
	rust := make(map[string]bool)
	seenPending := make(map[string]bool)
	for _, export := range exports.FindAllStringSubmatch(source, -1) {
		if export[1] == "batch" {
			continue
		}
		for _, name := range identifiers.FindAllString(export[2], -1) {
			if generated[name] {
				continue
			}
			if pendingGo[name] {
				seenPending[name] = true
				continue
			}
			if name != "Error" && name != "Float" && name != "Regime" && name != "ShockBranch" &&
				name != "ExactNumber" && name != "Fraction" && !rustResultTypes[name] {
				rust[name] = true
			}
		}
	}
	ports := rayleighPublicPorts()
	for name := range pendingGo {
		require(t, seenPending[name], "pendingGo names a function that is not in Rust", name)
		require(t, ports[name] == nil, "pendingGo names a function that Go has", name)
	}
	require(t, len(rust) == len(ports), len(rust), len(ports))
	for name := range rust {
		require(t, ports[name] != nil, "missing Go port", name)
	}
}

func rayleighPublicPorts() map[string]any {
	return map[string]any{
		"fanno_density_ratio":                         FannoDensityRatio[float64],
		"fanno_friction_parameter":                    FannoFrictionParameter[float64],
		"fanno_pressure_ratio":                        FannoPressureRatio[float64],
		"fanno_temperature_ratio":                     FannoTemperatureRatio[float64],
		"fanno_total_pressure_ratio":                  FannoTotalPressureRatio[float64],
		"fanno_velocity_ratio":                        FannoVelocityRatio[float64],
		"fanno_mach_from_friction_parameter":          FannoMachFromFrictionParameter[float64],
		"fanno_mach_from_pressure_ratio":              FannoMachFromPressureRatio[float64],
		"fanno_mach_from_temperature_ratio":           FannoMachFromTemperatureRatio[float64],
		"fanno_mach_from_total_pressure_ratio":        FannoMachFromTotalPressureRatio[float64],
		"isentropic_area_ratio":                       IsentropicAreaRatio[float64],
		"isentropic_density_ratio":                    IsentropicDensityRatio[float64],
		"isentropic_pressure_ratio":                   IsentropicPressureRatio[float64],
		"isentropic_temperature_ratio":                IsentropicTemperatureRatio[float64],
		"isentropic_mach_from_area_ratio":             IsentropicMachFromAreaRatio[float64],
		"isentropic_mach_from_density_ratio":          IsentropicMachFromDensityRatio[float64],
		"isentropic_mach_from_pressure_ratio":         IsentropicMachFromPressureRatio[float64],
		"isentropic_mach_from_temperature_ratio":      IsentropicMachFromTemperatureRatio[float64],
		"normal_shock_density_ratio":                  NormalShockDensityRatio[float64],
		"normal_shock_mach":                           NormalShockMach[float64],
		"normal_shock_pitot_ratio":                    NormalShockPitotRatio[float64],
		"normal_shock_pressure_ratio":                 NormalShockPressureRatio[float64],
		"normal_shock_temperature_ratio":              NormalShockTemperatureRatio[float64],
		"normal_shock_total_pressure_ratio":           NormalShockTotalPressureRatio[float64],
		"normal_shock_mach_from_density_ratio":        NormalShockMachFromDensityRatio[float64],
		"normal_shock_mach_from_downstream_mach":      NormalShockMachFromDownstreamMach[float64],
		"normal_shock_mach_from_pressure_ratio":       NormalShockMachFromPressureRatio[float64],
		"normal_shock_mach_from_temperature_ratio":    NormalShockMachFromTemperatureRatio[float64],
		"normal_shock_mach_from_total_pressure_ratio": NormalShockMachFromTotalPressureRatio[float64],
		"oblique_shock_deflection":                    ObliqueShockDeflection[float64],
		"oblique_shock_downstream_mach":               ObliqueShockDownstreamMach[float64],
		"oblique_shock_max_deflection":                ObliqueShockMaxDeflection[float64],
		"oblique_shock_max_deflection_wave_angle":     ObliqueShockMaxDeflectionWaveAngle[float64],
		"oblique_shock_sonic_deflection":              ObliqueShockSonicDeflection[float64],
		"oblique_shock_sonic_wave_angle":              ObliqueShockSonicWaveAngle[float64],
		"oblique_shock_wave_angle":                    ObliqueShockWaveAngle[float64],
		"expansion_fan_mach":                          ExpansionFanMach[float64],
		"mach_angle":                                  MachAngle[float64],
		"prandtl_meyer_angle":                         PrandtlMeyerAngle[float64],
		"prandtl_meyer_mach":                          PrandtlMeyerMach[float64],
		"prandtl_meyer_max_angle":                     PrandtlMeyerMaxAngle[float64],
		"rayleigh_density_ratio":                      RayleighDensityRatio[float64],
		"rayleigh_pressure_ratio":                     RayleighPressureRatio[float64],
		"rayleigh_temperature_ratio":                  RayleighTemperatureRatio[float64],
		"rayleigh_total_pressure_ratio":               RayleighTotalPressureRatio[float64],
		"rayleigh_total_temperature_ratio":            RayleighTotalTemperatureRatio[float64],
		"rayleigh_velocity_ratio":                     RayleighVelocityRatio[float64],
		"rayleigh_mach_from_pressure_ratio":           RayleighMachFromPressureRatio[float64],
		"rayleigh_mach_from_total_pressure_ratio":     RayleighMachFromTotalPressureRatio[float64],
		"rayleigh_mach_from_total_temperature_ratio":  RayleighMachFromTotalTemperatureRatio[float64],
	}
}

package fluidcompressible

import (
	"errors"
	"math"
	"os"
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
}

func rayleighInverseEndpoints[T Float](t *testing.T) {
	t.Helper()
	require(t, must(RayleighMachFromTotalTemperatureRatio(T(1.4), T(0), RegimeSubsonic)) == 0, "zero temperature")
	require(t, must(RayleighMachFromPressureRatio(T(1.5), T(2.5))) == 0, "zero Mach")
	for _, tc := range []struct {
		ratio  T
		regime Regime
	}{{0.4, RegimeSupersonic}, {1.1, RegimeSubsonic}, {1.1, RegimeSupersonic}} {
		_, err := RayleighMachFromTotalTemperatureRatio(T(1.4), tc.ratio, tc.regime)
		var noValue *NoValueError
		require(t, errors.As(err, &noValue), tc, err)
	}
	for _, tc := range rayleighInverseCases[T]() {
		for _, input := range []struct {
			g, r T
			name string
		}{
			{1, -1, "gamma"},
			{T(math.NaN()), T(math.NaN()), "gamma"},
			{T(math.Inf(1)), 0, "gamma"},
			{1.4, -1, "ratio"},
			{1.4, T(math.NaN()), "ratio"},
			{1.4, T(math.Inf(1)), "ratio"},
		} {
			_, err := invoke(tc.inverse, "subsonic", []T{input.g, input.r})
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == input.name, tc.name, input, err)
		}
	}
}

func TestRayleighMachFromPressureRatioEndpointsAndErrors(t *testing.T) {
	rayleighInverseEndpoints[float64](t)
	rayleighInverseEndpoints[float32](t)
}

// Compare the root re-exports with concrete Go function values so additions fail until ported.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	source := string(must(os.ReadFile("../src/lib.rs")))
	exports := regexp.MustCompile(`(?s)(?m)^pub use [a-z_]+::([^;]+);`)
	identifiers := regexp.MustCompile(`[A-Za-z_][A-Za-z_0-9]*`)
	rust := make(map[string]bool)
	for _, export := range exports.FindAllStringSubmatch(source, -1) {
		for _, name := range identifiers.FindAllString(export[1], -1) {
			if name != "Error" && name != "Float" && name != "Regime" && name != "ShockBranch" {
				rust[name] = true
			}
		}
	}
	ports := rayleighPublicPorts()
	require(t, len(rust) == len(ports), len(rust), len(ports))
	for name := range rust {
		require(t, ports[name] != nil, "missing Go port", name)
	}
	for name := range ports {
		require(t, rust[name], "extra Go port", name)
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

// The float32 sum rounds above the exact endpoint; the float64 sum is exact.
func TestRayleighMachFromPressureRatioRoundedEndpoint(t *testing.T) {
	require(t, must(RayleighMachFromPressureRatio(1.4, 2.4)) == 0, "float64 endpoint")
	_, err := RayleighMachFromPressureRatio(float32(1.4), float32(2.4))
	var noValue *NoValueError
	require(t, errors.As(err, &noValue), "rounded-up float32 endpoint", err)
}

func TestRayleighMachFromTotalTemperatureRatioSupersonicLimit(t *testing.T) {
	g := 1.4
	limit := ((g - 1) / g) * ((g + 1) / g)
	for _, ratio := range []float64{0, limit, math.Nextafter(limit, 0)} {
		_, err := RayleighMachFromTotalTemperatureRatio(g, ratio, RegimeSupersonic)
		var noValue *NoValueError
		require(t, errors.As(err, &noValue), ratio, err)
	}
}

func TestRayleighMachFromTotalPressureRatioSubsonicLimit(t *testing.T) {
	g := 1.4
	ratio := must(RayleighTotalPressureRatio(g, 0.0)) * 1.01
	_, err := RayleighMachFromTotalPressureRatio(g, ratio, RegimeSubsonic)
	var noValue *NoValueError
	require(t, errors.As(err, &noValue), ratio, err)
	require(t, must(RayleighMachFromTotalPressureRatio(g, ratio, RegimeSupersonic)) > 1, ratio)
}

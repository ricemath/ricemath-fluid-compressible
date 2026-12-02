package fluidcompressible

import "testing"

func isentropicInverseCases[T Float]() []inverseCase {
	return []inverseCase{
		{"temperature_ratio", IsentropicTemperatureRatio[T], IsentropicMachFromTemperatureRatio[T], [4]int{121, 13, 121, 13}},
		{"pressure_ratio", IsentropicPressureRatio[T], IsentropicMachFromPressureRatio[T], [4]int{115, 13, 110, 13}},
		{"density_ratio", IsentropicDensityRatio[T], IsentropicMachFromDensityRatio[T], [4]int{115, 13, 112, 13}},
		{"area_ratio", IsentropicAreaRatio[T], IsentropicMachFromAreaRatio[T], [4]int{121, 19, 118, 19}},
	}
}

func TestIsentropicMachFromAreaRatioReplayAndRoundTripsF64(t *testing.T) {
	checkInverses[float64](t, "isentropic", isentropicInverseCases[float64]())
}

func TestIsentropicMachFromAreaRatioReplayAndRoundTripsF32(t *testing.T) {
	checkInverses[float32](t, "isentropic", isentropicInverseCases[float32]())
}

func TestIsentropicMachFromTemperatureRatioBoundaries(t *testing.T) {
	for _, branch := range []string{"subsonic", "supersonic"} {
		for i, tc := range isentropicInverseCases[float64]() {
			require(t, must(invoke(tc.inverse, branch, []float64{1.4, 1})) == choose(i == 3, 1.0, 0.0), tc.name, branch)
			_, err := invoke(tc.inverse, branch, []float64{1.4, 0.5})
			require(t, matchesError(err, "NoValue"), tc.name, err)
		}
	}
}

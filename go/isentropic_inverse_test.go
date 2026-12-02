package fluidcompressible

import "testing"

func isentropicInverseCases[T Float]() []inverseCase {
	return []inverseCase{
		{"temperature_ratio", IsentropicTemperatureRatio[T], IsentropicMachFromTemperatureRatio[T], [4]int{121, 13, 121, 13}, []float64{1, 0}, []float64{0.5}},
		{"pressure_ratio", IsentropicPressureRatio[T], IsentropicMachFromPressureRatio[T], [4]int{115, 13, 110, 13}, []float64{1, 0}, []float64{0.5}},
		{"density_ratio", IsentropicDensityRatio[T], IsentropicMachFromDensityRatio[T], [4]int{115, 13, 112, 13}, []float64{1, 0}, []float64{0.5}},
		{"area_ratio", IsentropicAreaRatio[T], IsentropicMachFromAreaRatio[T], [4]int{121, 19, 118, 19}, []float64{1, 1}, []float64{0.5}},
	}
}

func TestIsentropicMachFromAreaRatioReplayAndRoundTrips(t *testing.T) {
	checkInverses[float64](t, "isentropic", isentropicInverseCases[float64]())
	checkInverses[float32](t, "isentropic", isentropicInverseCases[float32]())
}

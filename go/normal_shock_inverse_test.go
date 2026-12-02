package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

func normalShockInverseCases[T Float]() []normalShockCase[T] {
	return []normalShockCase[T]{
		{"normal_shock_mach_from_pressure_ratio", NormalShockMachFromPressureRatio[T], [4]int{79, 13, 79, 13}},
		{"normal_shock_mach_from_density_ratio", NormalShockMachFromDensityRatio[T], [4]int{73, 19, 73, 19}},
		{"normal_shock_mach_from_temperature_ratio", NormalShockMachFromTemperatureRatio[T], [4]int{79, 13, 79, 13}},
		{"normal_shock_mach_from_downstream_mach", NormalShockMachFromDownstreamMach[T], [4]int{73, 19, 73, 19}},
		{"normal_shock_mach_from_total_pressure_ratio", NormalShockMachFromTotalPressureRatio[T], [4]int{71, 19, 71, 19}},
	}
}

func TestNormalShockMachFromPressureRatioReplayF64(t *testing.T) {
	replayNormalShock(t, normalShockInverseCases[float64](), 375)
}

func TestNormalShockMachFromPressureRatioReplayF32(t *testing.T) {
	replayNormalShock(t, normalShockInverseCases[float32](), 375)
}

func TestNormalShockMachFromDensityRatioRoundTripRecoversUpstreamMach(t *testing.T) {
	forwards := normalShockCases[float64]()
	// Inverses are ordered pressure, density, temperature, downstream Mach, total pressure.
	for i, tc := range normalShockInverseCases[float64]() {
		forward := forwards[[]int{1, 2, 3, 0, 4}[i]].fn
		for _, g := range []float64{1.4, 1.1, 5.0 / 3} {
			for _, m := range []float64{1.001, 1.5, 3, 20} {
				ratio := must(forward(g, m))
				got := must(tc.fn(g, ratio))
				require(t, math.Abs(got-m) <= 1e-10*m, tc.name, g, m, ratio, got)
			}
		}
	}
}

func checkNormalShockNoShock[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range normalShockInverseCases[T]() {
		for _, g := range []T{1.4, 1.1, 5.0 / 3} {
			require(t, must(tc.fn(g, 1)) == 1, tc.name, g)
		}
	}
}

func TestNormalShockMachFromDownstreamMachNoShockIsMachOne(t *testing.T) {
	checkNormalShockNoShock[float64](t)
	checkNormalShockNoShock[float32](t)
}

func checkNormalShockLimits[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range normalShockInverseCases[T]() {
		invalid := []T{0, 0.5}
		switch tc.name {
		case "normal_shock_mach_from_density_ratio":
			invalid = []T{0, 0.5, 6, 7}
		case "normal_shock_mach_from_downstream_mach":
			invalid = []T{0, 0.3, 1.1}
		case "normal_shock_mach_from_total_pressure_ratio":
			invalid = []T{0, 1.1}
		}
		for _, ratio := range invalid {
			_, err := tc.fn(1.4, ratio)
			var noValue *NoValueError
			require(t, errors.As(err, &noValue), tc.name, ratio, err)
		}
		for _, g := range []T{1.4, 1.1, 5.0 / 3} {
			if tc.name == "normal_shock_mach_from_pressure_ratio" || tc.name == "normal_shock_mach_from_temperature_ratio" {
				_, err := tc.fn(g, 0.5)
				require(t, errors.Is(err, ErrNoValue), tc.name, g, err)
			}
		}
	}
}

func TestNormalShockMachFromTemperatureRatioLimitsHaveNoValue(t *testing.T) {
	checkNormalShockLimits[float64](t)
	checkNormalShockLimits[float32](t)
}

func TestNormalShockMachFromTotalPressureRatioApproachesIsothermalLimit(t *testing.T) {
	for _, m := range []float64{1.5, 2, 3, 5} {
		squared := m * m
		limit := math.Exp(math.Log(squared) - (squared-1/squared)/2)
		ratio := must(NormalShockTotalPressureRatio(1+eps[float64](), m))
		require(t, math.Abs(ratio/limit-1) < 1e-12, m, ratio, limit)
		ratio32 := must(NormalShockTotalPressureRatio(float32(1+eps[float32]()), float32(m)))
		require(t, math.Abs(float64(ratio32)/limit-1) < 1e-4, m, ratio32, limit)
	}
}

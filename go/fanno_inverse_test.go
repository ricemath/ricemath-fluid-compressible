package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

type inverseCase struct {
	name             string
	forward, inverse any
	counts           [4]int // f64 rows/errors, then f32 rows/errors.
}

func checkInverses[T Float](t *testing.T, prefix string, cases []inverseCase) {
	t.Helper()
	for _, tc := range cases {
		r := replay[T](t, prefix+"_mach_from_"+tc.name, tc.inverse)
		offset := choose(is32[T](), 2, 0)
		require(t, r.rows == tc.counts[offset] && r.errorRows == tc.counts[offset+1], tc.name, r)
		for _, g := range []T{1.4, 1.1, 5.0 / 3} {
			for _, m := range []T{0.05, 0.5, 2, 8} {
				branch := choose(m < 1, "subsonic", "supersonic")
				ratio := must(invoke(tc.forward, branch, []T{g, m}))
				got := must(invoke(tc.inverse, branch, []T{g, ratio}))
				tolerance := choose(is32[T](), 1e-3, 1e-10)
				require(t, math.Abs(float64(got-m)) <= tolerance*float64(m), tc.name, g, m, got)
			}
		}
	}
}

func fannoInverseCases[T Float]() []inverseCase {
	return []inverseCase{
		{"friction_parameter", FannoFrictionParameter[T], FannoMachFromFrictionParameter[T], [4]int{115, 13, 115, 13}},
		{"total_pressure_ratio", FannoTotalPressureRatio[T], FannoMachFromTotalPressureRatio[T], [4]int{121, 19, 118, 19}},
		{"temperature_ratio", FannoTemperatureRatio[T], FannoMachFromTemperatureRatio[T], [4]int{127, 20, 127, 21}},
		{"pressure_ratio", FannoPressureRatio[T], FannoMachFromPressureRatio[T], [4]int{115, 13, 115, 13}},
	}
}
func TestFannoMachFromFrictionParameterReplayAndRoundTripsF64(t *testing.T) {
	checkInverses[float64](t, "fanno", fannoInverseCases[float64]())
}
func TestFannoMachFromFrictionParameterReplayAndRoundTripsF32(t *testing.T) {
	checkInverses[float32](t, "fanno", fannoInverseCases[float32]())
}

func fannoInverseEdges[T Float](t *testing.T) {
	t.Helper()
	g := T(1.4)
	limit := T((g+1)/(2*g)*ln((g+1)/(g-1))) - 1/g
	for _, branch := range []string{"subsonic", "supersonic"} {
		for i, tc := range fannoInverseCases[T]() {
			sonic := choose(i == 0, T(0), T(1))
			require(t, must(invoke(tc.inverse, branch, []T{g, sonic})) == 1, tc.name, branch)
			bad := [][]T{{1, -1}, {T(math.NaN()), -1}, {T(math.Inf(1)), -1}, {g, -1}, {g, T(math.NaN())}, {g, T(math.Inf(1))}, {g, T(math.Inf(-1))}}
			for j, args := range bad {
				_, err := invoke(tc.inverse, branch, args)
				var invalid *InvalidInputError
				name := choose(i == 0, "value", "ratio")
				require(t, errors.As(err, &invalid) && invalid.Name == choose(j < 3, "gamma", name), tc.name, args, err)
			}
		}
	}
	for _, tc := range []struct {
		f      any
		v      T
		branch string
	}{
		{FannoMachFromFrictionParameter[T], 1, "supersonic"}, {FannoMachFromFrictionParameter[T], limit, "supersonic"},
		{FannoMachFromTemperatureRatio[T], 0, ""}, {FannoMachFromTemperatureRatio[T], 1.3, ""}, {FannoMachFromPressureRatio[T], 0, ""},
		{FannoMachFromTotalPressureRatio[T], 0.5, "subsonic"}, {FannoMachFromTotalPressureRatio[T], 0.5, "supersonic"},
	} {
		_, err := invoke(tc.f, tc.branch, []T{g, tc.v})
		var noValue *NoValueError
		require(t, errors.As(err, &noValue), tc, err)
	}
	require(t, must(FannoMachFromTemperatureRatio(g, (g+1)/2)) == 0, "upper temperature limit")
}
func TestFannoMachFromTemperatureRatioEdges(t *testing.T) {
	fannoInverseEdges[float64](t)
	fannoInverseEdges[float32](t)
}

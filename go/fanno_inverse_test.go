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
	sonic            []float64
	invalid          []float64
}

func checkInverses[T Float](t *testing.T, prefix string, cases []inverseCase) {
	t.Helper()
	for i := range cases {
		tc := &cases[i]
		r := replay[T](t, prefix+"_mach_from_"+tc.name, tc.inverse)
		offset := choose(is32[T](), 2, 0)
		require(t, r.rows == tc.counts[offset] && r.errorRows == tc.counts[offset+1], tc.name, r)
		for _, branch := range []string{"subsonic", "supersonic"} {
			if tc.sonic != nil {
				require(t, must(invoke(tc.inverse, branch, []T{1.4, T(tc.sonic[0])})) == T(tc.sonic[1]), tc.name, branch)
			}
			for _, ratio := range tc.invalid {
				if tc.name == "friction_parameter" && branch == "subsonic" {
					continue
				}
				_, err := invoke(tc.inverse, branch, []T{1.4, T(ratio)})
				var noValue *NoValueError
				require(t, errors.As(err, &noValue), tc.name, branch, ratio, err)
			}
		}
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
		{"friction_parameter", FannoFrictionParameter[T], FannoMachFromFrictionParameter[T], [4]int{115, 13, 115, 13}, []float64{0, 1}, []float64{1}},
		{"total_pressure_ratio", FannoTotalPressureRatio[T], FannoMachFromTotalPressureRatio[T], [4]int{121, 19, 118, 19}, []float64{1, 1}, []float64{0.5}},
		{"temperature_ratio", FannoTemperatureRatio[T], FannoMachFromTemperatureRatio[T], [4]int{127, 20, 127, 21}, nil, []float64{0, 1.3}},
		{"pressure_ratio", FannoPressureRatio[T], FannoMachFromPressureRatio[T], [4]int{115, 13, 115, 13}, nil, []float64{0}},
	}
}

func TestFannoMachFromFrictionParameterReplayAndRoundTrips(t *testing.T) {
	checkInverses[float64](t, "fanno", fannoInverseCases[float64]())
	checkInverses[float32](t, "fanno", fannoInverseCases[float32]())
}

func TestFannoMachFromTemperatureRatioUpperLimits(t *testing.T) {
	g := 1.4
	limit := (g+1)/(2*g)*math.Log((g+1)/(g-1)) - 1/g
	_, err := FannoMachFromFrictionParameter(g, limit, RegimeSupersonic)
	require(t, matchesError(err, "NoValue"), err)
	require(t, must(FannoMachFromTemperatureRatio(g, (g+1)/2)) == 0, "upper temperature limit")
}

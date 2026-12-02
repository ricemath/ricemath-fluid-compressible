package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

type normalShockCase[T Float] struct {
	name   string
	fn     func(T, T) (T, error)
	counts [4]int
}

func normalShockCases[T Float]() []normalShockCase[T] {
	return []normalShockCase[T]{
		{"normal_shock_mach", NormalShockMach[T], [4]int{122, 50, 122, 50}},
		{"normal_shock_pressure_ratio", NormalShockPressureRatio[T], [4]int{122, 50, 122, 56}},
		{"normal_shock_density_ratio", NormalShockDensityRatio[T], [4]int{122, 50, 122, 50}},
		{"normal_shock_temperature_ratio", NormalShockTemperatureRatio[T], [4]int{122, 50, 122, 54}},
		{"normal_shock_total_pressure_ratio", NormalShockTotalPressureRatio[T], [4]int{113, 50, 107, 50}},
		{"normal_shock_pitot_ratio", NormalShockPitotRatio[T], [4]int{122, 50, 122, 56}},
	}
}

func replayNormalShock[T Float](t *testing.T, cases []normalShockCase[T], want int) {
	t.Helper()
	total := 0
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			r := replay[T](t, tc.name, tc.fn)
			offset := choose(is32[T](), 2, 0)
			require(t, r.rows == tc.counts[offset] && r.errorRows == tc.counts[offset+1], tc.name, r)
			total += r.rows
		})
	}
	require(t, total == want, total, want)
}

func TestNormalShockMachReplayF64(t *testing.T) {
	replayNormalShock(t, normalShockCases[float64](), 723)
}

func TestNormalShockMachReplayF32(t *testing.T) {
	replayNormalShock(t, normalShockCases[float32](), 717)
}

func TestNormalShockMachSonicStateHasNoShock(t *testing.T) {
	for _, g := range []float64{1.4, 1.1, 5.0 / 3} {
		for _, tc := range normalShockCases[float64]()[:5] {
			got := must(tc.fn(g, 1))
			require(t, math.Abs(got-1) <= 4*eps[float64](), tc.name, g, got)
		}
		expected := must(IsentropicPressureRatio(g, 1))
		got := must(NormalShockPitotRatio(g, 1))
		require(t, math.Abs(got/expected-1) <= 4*eps[float64](), g, got, expected)
	}
}

func TestNormalShockDensityRatioAirAtMachTwo(t *testing.T) {
	for _, tc := range []struct {
		fn   func(float64, float64) (float64, error)
		want float64
	}{
		{NormalShockPressureRatio[float64], 4.5},
		{NormalShockDensityRatio[float64], 8.0 / 3},
		{NormalShockMach[float64], 1 / math.Sqrt(3)},
	} {
		got := must(tc.fn(1.4, 2))
		require(t, math.Abs(got/tc.want-1) <= 8*eps[float64](), got, tc.want)
	}
}

func TestNormalShockPitotRatioGasLawAndStagnationIdentity(t *testing.T) {
	for _, g := range []float64{1.4, 1.1, 5.0 / 3} {
		for _, m := range []float64{1.5, 2, 5, 20} {
			require(t, must(NormalShockMach(g, m)) < 1, g, m)
			total := must(NormalShockTotalPressureRatio(g, m))
			require(t, total < 1, g, m, total)
			p := must(NormalShockPressureRatio(g, m))
			rho := must(NormalShockDensityRatio(g, m))
			require(t, rho < (g+1)/(g-1), g, m, rho)
			temp := must(NormalShockTemperatureRatio(g, m))
			require(t, math.Abs(temp/(p/rho)-1) <= 16*eps[float64](), g, m, temp, p, rho)
			pitot := must(NormalShockPitotRatio(g, m))
			expected := total * must(IsentropicPressureRatio(g, m))
			require(t, math.Abs(pitot/expected-1) <= 1e-13, g, m, pitot, expected)
		}
	}
}

func checkNormalShockInvalid[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range normalShockCases[T]() {
		for _, input := range []struct {
			g, m float64
			name string
		}{
			{1.4, 0.999, "mach"},
			{1.4, -1, "mach"},
			{1.4, math.NaN(), "mach"},
			{1.4, math.Inf(1), "mach"},
			{1.4, math.Inf(-1), "mach"},
			{1, math.NaN(), "gamma"},
			{math.NaN(), 0, "gamma"},
			{math.Inf(1), 0, "gamma"},
			{math.Inf(-1), 0, "gamma"},
		} {
			_, err := tc.fn(T(input.g), T(input.m))
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == input.name, tc.name, input, err)
		}
	}
}

func TestNormalShockMachRejectsSubsonicMachAndChecksGammaFirst(t *testing.T) {
	checkNormalShockInvalid[float64](t)
	checkNormalShockInvalid[float32](t)
}

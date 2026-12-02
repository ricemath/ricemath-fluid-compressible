package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

func replayFannoInverse[T Float](t *testing.T) {
	t.Helper()
	names := []string{"friction_parameter", "total_pressure_ratio", "temperature_ratio", "pressure_ratio"}
	functions := []any{FannoMachFromFrictionParameter[T], FannoMachFromTotalPressureRatio[T], FannoMachFromTemperatureRatio[T], FannoMachFromPressureRatio[T]}
	counts := [4][2]int{{115, 13}, {121, 19}, {127, 20}, {115, 13}}
	if is32[T]() {
		counts = [4][2]int{{115, 13}, {118, 19}, {127, 21}, {115, 13}}
	}
	for i, f := range functions {
		r := replay[T](t, "fanno_mach_from_"+names[i], f)
		t.Logf("%s: %+v", names[i], r)
		require(t, r.rows == counts[i][0] && r.errorRows == counts[i][1], names[i], r)
	}
}

func TestFannoMachFromFrictionParameterReplayF64(t *testing.T) { replayFannoInverse[float64](t) }
func TestFannoMachFromFrictionParameterReplayF32(t *testing.T) { replayFannoInverse[float32](t) }

func TestFannoMachFromPressureRatioRoundTrips(t *testing.T) {
	for _, g := range []float64{1.4, 1.1, 5.0 / 3} {
		for _, m := range []float64{0.05, 0.5, 2, 8} {
			branch := choose(m < 1, RegimeSubsonic, RegimeSupersonic)
			results := []float64{
				must(FannoMachFromFrictionParameter(g, must(FannoFrictionParameter(g, m)), branch)),
				must(FannoMachFromTotalPressureRatio(g, must(FannoTotalPressureRatio(g, m)), branch)),
				must(FannoMachFromTemperatureRatio(g, must(FannoTemperatureRatio(g, m)))),
				must(FannoMachFromPressureRatio(g, must(FannoPressureRatio(g, m)))),
			}
			for _, got := range results {
				require(t, math.Abs(got-m) <= 1e-10*m, g, m, got)
			}
		}
	}
}

func fannoInverseSonic[T Float](t *testing.T) {
	t.Helper()
	for _, branch := range []Regime{RegimeSubsonic, RegimeSupersonic} {
		require(t, must(FannoMachFromFrictionParameter(T(1.4), T(0), branch)) == 1, branch)
		require(t, must(FannoMachFromTotalPressureRatio(T(1.4), T(1), branch)) == 1, branch)
	}
}

func TestFannoMachFromTotalPressureRatioBranchesMeetAtSonicState(t *testing.T) {
	fannoInverseSonic[float64](t)
	fannoInverseSonic[float32](t)
}

func TestFannoMachFromTemperatureRatioOutsidePhysicalRanges(t *testing.T) {
	g := 1.4
	limit := (g+1)/(2*g)*math.Log((g+1)/(g-1)) - 1/g
	for _, v := range []float64{1, limit} {
		_, err := FannoMachFromFrictionParameter(g, v, RegimeSupersonic)
		var noValue *NoValueError
		require(t, errors.As(err, &noValue), v, err)
	}
	for _, v := range []float64{0, 1.3} {
		_, err := FannoMachFromTemperatureRatio(g, v)
		require(t, errors.Is(err, ErrNoValue), v, err)
	}
	require(t, must(FannoMachFromTemperatureRatio(g, (g+1)/2)) == 0, "upper temperature limit")
	_, err := FannoMachFromPressureRatio(g, 0)
	require(t, errors.Is(err, ErrNoValue), err)
	for _, branch := range []Regime{RegimeSubsonic, RegimeSupersonic} {
		_, err = FannoMachFromTotalPressureRatio(g, 0.5, branch)
		require(t, errors.Is(err, ErrNoValue), branch, err)
	}
}

func fannoInverseValidation[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		g, v T
		name string
	}{
		{1, -1, "gamma"},
		{T(math.NaN()), -1, "gamma"},
		{T(math.Inf(1)), -1, "gamma"},
		{1.4, -1, "value"},
		{1.4, T(math.NaN()), "value"},
		{1.4, T(math.Inf(1)), "value"},
		{1.4, T(math.Inf(-1)), "value"},
	} {
		for _, branch := range []Regime{RegimeSubsonic, RegimeSupersonic} {
			_, err := FannoMachFromFrictionParameter(tc.g, tc.v, branch)
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == tc.name, tc, err)
		}
	}
}

func TestFannoMachFromFrictionParameterValidationOrder(t *testing.T) {
	fannoInverseValidation[float64](t)
	fannoInverseValidation[float32](t)
}

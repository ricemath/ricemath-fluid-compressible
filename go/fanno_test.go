package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

func fannoFunctions[T Float]() []func(T, T) (T, error) {
	return []func(T, T) (T, error){FannoTemperatureRatio[T], FannoPressureRatio[T], FannoDensityRatio[T], FannoVelocityRatio[T], FannoTotalPressureRatio[T], FannoFrictionParameter[T]}
}

func replayFanno[T Float](t *testing.T, counts *[6][2]int) {
	t.Helper()
	names := []string{"temperature_ratio", "pressure_ratio", "density_ratio", "velocity_ratio", "total_pressure_ratio", "friction_parameter"}
	total := 0
	for i, f := range fannoFunctions[T]() {
		r := replay[T](t, "fanno_"+names[i], f)
		t.Logf("Fanno %s: %+v", names[i], r)
		require(t, r.rows == counts[i][0] && r.errorRows == counts[i][1], names[i], r)
		total += r.rows
	}
	require(t, total == choose(is32[T](), 721, 730), total)
}

func TestFannoTemperatureRatioReplayF64(t *testing.T) {
	replayFanno[float64](t, &[6][2]int{{121, 7}, {122, 14}, {122, 14}, {121, 7}, {122, 23}, {122, 14}})
}

func TestFannoTemperatureRatioReplayF32(t *testing.T) {
	replayFanno[float32](t, &[6][2]int{{117, 7}, {117, 14}, {122, 14}, {121, 7}, {122, 29}, {122, 14}})
}

func fannoProperties[T Float](t *testing.T) {
	t.Helper()
	for _, g := range []T{1.4, 1.1, 5.0 / 3} {
		for i, f := range fannoFunctions[T]() {
			v := must(f(g, 1))
			if i == 5 {
				require(t, v == 0, "sonic friction", g, v)
			} else {
				require(t, closeEnough(v, T(1), 4), "sonic ratio", g, i, v)
			}
		}
		for _, m := range []T{0.2, 0.8, 2, 5} {
			temp := must(FannoTemperatureRatio(g, m))
			p := must(FannoPressureRatio(g, m))
			rho := must(FannoDensityRatio(g, m))
			v := must(FannoVelocityRatio(g, m))
			require(t, closeEnough(T(rho*temp), p, 16), "gas law", g, m)
			require(t, closeEnough(T(v*rho), T(1), 16), "mass conservation", g, m)
		}
	}
}

func TestFannoDensityRatioSonicStateGasLawAndMassConservation(t *testing.T) {
	fannoProperties[float64](t)
	fannoProperties[float32](t)
}

func TestFannoFrictionParameterPositiveAndBelowSupersonicLimit(t *testing.T) {
	g := 1.4
	for _, m := range []float64{0.5, 2} {
		require(t, must(FannoFrictionParameter(g, m)) > 0, m)
	}
	limit := (g+1)/(2*g)*math.Log((g+1)/(g-1)) - 1/g
	require(t, must(FannoFrictionParameter(g, 1e4)) < limit, limit)
}

func TestFannoFrictionParameterSeriesMatchesLogarithm(t *testing.T) {
	for _, u := range []float64{-0.25, -0.1, 0, 0.1, 0.25} {
		require(t, math.Abs(fannoLogRemainder(u)-(math.Log1p(u)-u)) < 1e-15, u)
	}
}

func fannoDomains[T Float](t *testing.T) {
	t.Helper()
	for i, f := range fannoFunctions[T]() {
		v, err := f(1.4, 0)
		if i == 0 || i == 3 {
			require(t, err == nil, i, err)
			if i == 3 {
				require(t, v == 0, v)
			}
		} else {
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == "mach", i, err)
		}
	}
	for _, tc := range []struct {
		g, m T
		name string
	}{
		{1, -1, "gamma"},
		{0, 0, "gamma"},
		{-1, 1, "gamma"},
		{T(math.NaN()), T(math.NaN()), "gamma"},
		{T(math.Inf(1)), 0, "gamma"},
		{T(math.Inf(-1)), 1, "gamma"},
		{1.4, -1, "mach"},
		{1.4, T(math.NaN()), "mach"},
		{1.4, T(math.Inf(1)), "mach"},
		{1.4, T(math.Inf(-1)), "mach"},
	} {
		for _, f := range fannoFunctions[T]() {
			_, err := f(tc.g, tc.m)
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == tc.name, tc, err)
		}
	}
}

func TestFannoTemperatureRatioMachZeroDomainsAndValidationOrder(t *testing.T) {
	fannoDomains[float64](t)
	fannoDomains[float32](t)
}

func fannoNegativeZeroDomains[T Float](t *testing.T) {
	t.Helper()
	for i, f := range fannoFunctions[T]() {
		v, err := f(1.4, T(math.Copysign(0, -1)))
		if i == 0 || i == 3 {
			require(t, err == nil, i, err)
			if i == 3 {
				require(t, v == 0, v)
			}
		} else {
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == "mach", i, err)
		}
	}
}

// Negative zero follows the same nonnegative and positive domains as positive zero.
func TestFannoVelocityRatioNegativeZeroDomains(t *testing.T) {
	fannoNegativeZeroDomains[float64](t)
	fannoNegativeZeroDomains[float32](t)
}

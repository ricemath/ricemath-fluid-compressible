package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

func rayleighFunctions[T Float]() []func(T, T) (T, error) {
	return []func(T, T) (T, error){RayleighPressureRatio[T], RayleighTemperatureRatio[T], RayleighDensityRatio[T], RayleighVelocityRatio[T], RayleighTotalTemperatureRatio[T], RayleighTotalPressureRatio[T]}
}

func replayRayleigh[T Float](t *testing.T) {
	t.Helper()
	names := []string{"pressure_ratio", "temperature_ratio", "density_ratio", "velocity_ratio", "total_temperature_ratio", "total_pressure_ratio"}
	counts := [6][2]int{{121, 7}, {121, 7}, {122, 14}, {121, 7}, {121, 7}, {121, 16}}
	if is32[T]() {
		counts = [6][2]int{{115, 7}, {115, 7}, {122, 14}, {121, 7}, {121, 7}, {121, 22}}
	}
	for i, f := range rayleighFunctions[T]() {
		r := replay[T](t, "rayleigh_"+names[i], f)
		t.Logf("Rayleigh %s: %+v", names[i], r)
		require(t, r.rows == counts[i][0] && r.errorRows == counts[i][1], names[i], r)
	}
}

func TestRayleighPressureRatioReplay(t *testing.T) {
	replayRayleigh[float64](t)
	replayRayleigh[float32](t)
}

func rayleighProperties[T Float](t *testing.T) {
	t.Helper()
	for _, g := range []T{1.4, 1.1, 5.0 / 3} {
		for _, f := range rayleighFunctions[T]() {
			require(t, closeEnough(must(f(g, 1)), T(1), 4), g)
		}
		m := 1 / sqrt(g)
		want := (g + 1) * (g + 1) / (4 * g)
		require(t, closeEnough(must(RayleighTemperatureRatio(g, m)), want, 16), g, m)
		for _, m := range []T{0.2, 0.8, 2, 5} {
			rho := must(RayleighDensityRatio(g, m))
			v := must(RayleighVelocityRatio(g, m))
			temp := must(RayleighTemperatureRatio(g, m))
			pressure := must(RayleighPressureRatio(g, m))
			require(t, closeEnough(T(rho*v), T(1), 16), g, m)
			require(t, closeEnough(T(rho*temp), pressure, 16), g, m)
			require(t, must(RayleighTotalTemperatureRatio(g, m)) < 1, g, m)
		}
	}
}

func TestRayleighDensityRatioSonicStateTemperatureMaximumAndMassFlux(t *testing.T) {
	rayleighProperties[float64](t)
	rayleighProperties[float32](t)
}

func rayleighDomains[T Float](t *testing.T) {
	t.Helper()
	for _, g := range []T{1.4, 1.1, 5.0 / 3} {
		for _, zero := range []T{0, T(math.Copysign(0, -1))} {
			for i, f := range rayleighFunctions[T]() {
				got, err := f(g, zero)
				if i == 2 {
					var invalid *InvalidInputError
					require(t, errors.As(err, &invalid) && invalid.Name == "mach", err)
					continue
				}
				require(t, err == nil, i, err)
				if i == 0 {
					require(t, got == g+1, got)
				} else if i != 5 {
					require(t, got == 0, i, got)
				}
			}
		}
	}
	for _, tc := range []struct {
		g, m T
		name string
	}{
		{1, -1, "gamma"},
		{0.5, 0, "gamma"},
		{T(math.NaN()), T(math.NaN()), "gamma"},
		{T(math.Inf(1)), 0, "gamma"},
		{T(math.Inf(-1)), 0, "gamma"},
		{1.4, -1, "mach"},
		{1.4, T(math.NaN()), "mach"},
		{1.4, T(math.Inf(1)), "mach"},
		{1.4, T(math.Inf(-1)), "mach"},
	} {
		for _, f := range rayleighFunctions[T]() {
			_, err := f(tc.g, tc.m)
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == tc.name, tc, err)
		}
	}
}

func TestRayleighPressureRatioValidationOrderAndMachZero(t *testing.T) {
	rayleighDomains[float64](t)
	rayleighDomains[float32](t)
}

func TestRayleighTotalPressureRatioAtMachZero(t *testing.T) {
	got := must(RayleighTotalPressureRatio(1.4, 0.0))
	want := 2.4 * math.Pow(2/2.4, 3.5)
	require(t, math.Abs(got/want-1) <= 1e-14, got, want)
}

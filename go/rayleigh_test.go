package fluidcompressible

import "testing"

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
		require(t, r.rows == counts[i][0] && r.errorRows == counts[i][1], names[i], r)
		for _, g := range []T{1.4, 1.1, 5.0 / 3} {
			require(t, closeEnough(must(f(g, 1)), T(1), 4), names[i], g)
			v, err := f(g, 0)
			if i == 2 {
				require(t, matchesError(err, "InvalidInput:mach"), err)
			} else {
				require(t, err == nil && (i == 0 || i == 5 || v == 0), names[i], v, err)
			}
		}
		_, err := f(1, -1)
		require(t, matchesError(err, "InvalidInput:gamma"), names[i], err)
	}
}

func TestRayleighPressureRatioReplayAndSonicAndZero(t *testing.T) {
	replayRayleigh[float64](t)
	replayRayleigh[float32](t)
}

package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

func replayAngles[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		fn           any
		rows, errors int
	}{
		{"prandtl_meyer_angle", PrandtlMeyerAngle[T], 122, 50},
		{"prandtl_meyer_max_angle", PrandtlMeyerMaxAngle[T], 10, 4},
		{"prandtl_meyer_mach", PrandtlMeyerMach[T], 73, 13},
		{"expansion_fan_mach", ExpansionFanMach[T], 191, 41},
		{"mach_angle", MachAngle[T], 23, 11},
		{"oblique_shock_wave_angle", ObliqueShockWaveAngle[T], 779, 107},
		{"oblique_shock_deflection", ObliqueShockDeflection[T], 397, 61},
		{"oblique_shock_downstream_mach", ObliqueShockDownstreamMach[T], 397, 61},
		{"oblique_shock_max_deflection", ObliqueShockMaxDeflection[T], 68, 8},
		{"oblique_shock_max_deflection_wave_angle", ObliqueShockMaxDeflectionWaveAngle[T], 68, 8},
		{"oblique_shock_sonic_wave_angle", ObliqueShockSonicWaveAngle[T], 68, 8},
		{"oblique_shock_sonic_deflection", ObliqueShockSonicDeflection[T], 68, 8},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay[T](t, tc.name, tc.fn)
			require(t, r.rows == tc.rows && r.errorRows == tc.errors, r)
		})
	}
}

func TestObliqueShockDeflectionReplay(t *testing.T) {
	t.Run("f64", replayAngles[float64])
	t.Run("f32", replayAngles[float32])
}

func TestObliqueShockMaxDeflectionAndSonicProperties(t *testing.T) {
	for _, g := range []float64{1.4, 5.0 / 3} {
		for _, m := range []float64{1.2, 2, 5, 10} {
			bm := must(ObliqueShockMaxDeflectionWaveAngle(g, m))
			tm := must(ObliqueShockMaxDeflection(g, m))
			theta := must(ObliqueShockDeflection(g, m, bm))
			require(t, math.Abs(theta-tm) <= 64*eps[float64]()*math.Abs(tm), g, m, theta, tm)
			bs := must(ObliqueShockSonicWaveAngle(g, m))
			ts := must(ObliqueShockSonicDeflection(g, m))
			require(t, bs < bm && ts < tm, g, m, bs, bm, ts, tm)
			m2 := must(ObliqueShockDownstreamMach(g, m, bs))
			require(t, math.Abs(m2-1) < 1e-12, g, m, m2)
		}
		require(t, must(ObliqueShockMaxDeflection(g, 1)) == 0 && must(ObliqueShockSonicDeflection(g, 1)) == 0, g)
		for _, b := range []float64{must(ObliqueShockMaxDeflectionWaveAngle(g, 1)), must(ObliqueShockSonicWaveAngle(g, 1))} {
			require(t, math.Abs(b-math.Pi/2) <= 4*eps[float64](), g, b)
		}
	}
}

func obliqueInvalid[T Float](t *testing.T) {
	t.Helper()
	for _, fn := range []func(T, T, T) (T, error){ObliqueShockDeflection[T], ObliqueShockDownstreamMach[T]} {
		for _, tc := range []struct {
			g, m, b float64
			name    string
		}{
			{1, 0, -1, "gamma"},
			{math.NaN(), 0, 0, "gamma"},
			{math.Inf(1), 0, 0, "gamma"},
			{1.4, 0, -1, "mach"},
			{1.4, math.NaN(), -1, "mach"},
			{1.4, math.Inf(1), -1, "mach"},
			{1.4, 2, 0, "beta"},
			{1.4, 2, -1, "beta"},
			{1.4, 2, 2, "beta"},
			{1.4, 2, math.NaN(), "beta"},
			{1.4, 2, math.Inf(1), "beta"},
		} {
			_, err := fn(T(tc.g), T(tc.m), T(tc.b))
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == tc.name, tc, err)
		}
		_, err := fn(T(1.4), 2, T(math.Asin(0.5)/2))
		var noValue *NoValueError
		require(t, errors.As(err, &noValue), err)
	}
}

func TestObliqueShockDeflectionDomainAndShock(t *testing.T) {
	require(t, must(ObliqueShockDeflection(1.4, 2.0, 1.0)) > 0)
	require(t, must(ObliqueShockDownstreamMach(1.4, 2.0, 1.0)) < 2)
	obliqueInvalid[float64](t)
	obliqueInvalid[float32](t)
}

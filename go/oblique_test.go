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
			bm, tm := must(ObliqueShockMaxDeflectionWaveAngle(g, m)), must(ObliqueShockMaxDeflection(g, m))
			require(t, closeEnough(must(ObliqueShockDeflection(g, m, bm)), tm, 64), g, m, tm)
			bs, ts := must(ObliqueShockSonicWaveAngle(g, m)), must(ObliqueShockSonicDeflection(g, m))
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
		for name, inputs := range map[string][][3]float64{
			"gamma": {{1, 0, -1}, {math.NaN(), 0, 0}, {math.Inf(1), 0, 0}},
			"mach":  {{1.4, 0, -1}, {1.4, math.NaN(), -1}, {1.4, math.Inf(1), -1}},
			"beta":  {{1.4, 2, 0}, {1.4, 2, -1}, {1.4, 2, 2}, {1.4, 2, math.NaN()}, {1.4, 2, math.Inf(1)}},
		} {
			for _, input := range inputs {
				_, err := fn(T(input[0]), T(input[1]), T(input[2]))
				var invalid *InvalidInputError
				require(t, errors.As(err, &invalid) && invalid.Name == name, input, err)
			}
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

// Finding F3: at a very large Mach number the f32 critical-point functions must agree with f64.
func TestObliqueCriticalVeryLargeMachF32(t *testing.T) {
	g32, m32 := float32(1)+float32(math.Pow(2, -20)), float32(math.Pow(2, 40)+math.Pow(2, 18))
	for _, tc := range []struct {
		name string
		f32  func(g, m float32) (float32, error)
		f64  func(g, m float64) (float64, error)
	}{
		{"max deflection", ObliqueShockMaxDeflection[float32], ObliqueShockMaxDeflection[float64]},
		{"sonic deflection", ObliqueShockSonicDeflection[float32], ObliqueShockSonicDeflection[float64]},
		{"max wave angle", ObliqueShockMaxDeflectionWaveAngle[float32], ObliqueShockMaxDeflectionWaveAngle[float64]},
		{"sonic wave angle", ObliqueShockSonicWaveAngle[float32], ObliqueShockSonicWaveAngle[float64]},
	} {
		wide, err := tc.f64(float64(g32), float64(m32))
		if err != nil {
			t.Fatalf("%s f64: %v", tc.name, err)
		}
		narrow, err := tc.f32(g32, m32)
		if err != nil {
			t.Fatalf("%s f32: %v", tc.name, err)
		}
		if math.Abs(float64(narrow)-wide) > 64*float64(math.Pow(2, -23))*math.Abs(wide) {
			t.Errorf("%s: f32 %v f64 %v", tc.name, narrow, wide)
		}
	}
}

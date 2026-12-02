package fluidcompressible

import (
	"math"
	"testing"
)

func TestRegimeAndShockBranch(t *testing.T) {
	if RegimeSubsonic == RegimeSupersonic || ShockBranchWeak == ShockBranchStrong {
		t.Fatal("branches must differ")
	}
	for got, want := range map[string]string{RegimeSubsonic.String(): "subsonic", RegimeSupersonic.String(): "supersonic", ShockBranchWeak.String(): "weak", ShockBranchStrong.String(): "strong"} {
		if got != want {
			t.Fatalf("got %s, want %s", got, want)
		}
	}
}

func TestRegimeFloatHelpers(t *testing.T) {
	for _, p := range [][2]float64{{abs(-2.0), 2}, {sqrt(9.0), 3}, {exp_m1(0.0), 0}, {ln(1.0), 0}, {sin(0.0), 0}, {cos(0.0), 1}, {tan(0.0), 0}, {asin(0.0), 0}, {atan(0.0), 0}, {atan2(0.0, 1.0), 0}} {
		require(t, p[0] == p[1], p)
	}
	nan := math.NaN()
	require(t, fmin(nan, 2) == 2 && fmax(nan, 2) == 2 && isNaN(fmin(2, nan)) && isNaN(fmax(2, nan)), "NaN selection")
	require(t, checkAtLeastOne("mach", 1.0) == nil && checkAtLeastOne("mach", 0.5) != nil && checkWaveAngle(float32(math.Pi/2)) == nil && checkWaveAngle(0.0) != nil, "domains")
	type named float32
	require(t, is32[named]() && !is32[float64]() && epsilon[named]() == 0x1p-23 && epsilon[float64]() == 0x1p-52, "precision")
}

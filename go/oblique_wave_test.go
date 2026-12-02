package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

func TestObliqueShockWaveAngleReplay(t *testing.T) {
	r := replay[float64](t, "oblique_shock_wave_angle", ObliqueShockWaveAngle[float64])
	require(t, r.rows == 779 && r.errorRows == 107, r)
	r = replay[float32](t, "oblique_shock_wave_angle", ObliqueShockWaveAngle[float32])
	require(t, r.rows == 779 && r.errorRows == 107, r)
}

func TestObliqueShockWaveAngleRoundTripBranchesAndDetached(t *testing.T) {
	for _, g := range []float64{1.4, 5.0 / 3} {
		for _, m := range []float64{1.5, 2, 5} {
			tm := must(ObliqueShockMaxDeflection(g, m))
			bm := must(ObliqueShockMaxDeflectionWaveAngle(g, m))
			for _, f := range []float64{0.1, 0.5, 0.9} {
				theta := f * tm
				weak := must(ObliqueShockWaveAngle(g, m, theta, ShockBranchWeak))
				strong := must(ObliqueShockWaveAngle(g, m, theta, ShockBranchStrong))
				require(t, weak < bm && strong > bm, g, m, f, weak, strong, bm)
				for _, b := range []float64{weak, strong} {
					back := must(ObliqueShockDeflection(g, m, b))
					require(t, math.Abs(back-theta) <= 1e-12, g, m, f, b, theta, back)
				}
			}
			peak := must(ObliqueShockDeflection(g, m, bm))
			for _, branch := range []ShockBranch{ShockBranchWeak, ShockBranchStrong} {
				require(t, must(ObliqueShockWaveAngle(g, m, peak, branch)) == bm, g, m, branch)
				_, err := ObliqueShockWaveAngle(g, m, 1.01*tm, branch)
				require(t, errors.Is(err, ErrNoValue), g, m, branch, err)
			}
		}
	}
}

func TestObliqueShockWaveAngleZeroDeflectionAtMachTwo(t *testing.T) {
	weak := must(ObliqueShockWaveAngle(1.4, 2.0, 0.0, ShockBranchWeak))
	require(t, math.Abs(weak-math.Asin(0.5)) <= 4*eps[float64](), weak)
	require(t, math.Abs(weak-math.Pi/6) <= 4*eps[float64](), weak)
	require(t, must(ObliqueShockWaveAngle(1.4, 2.0, 0.0, ShockBranchStrong)) == math.Pi/2)
}

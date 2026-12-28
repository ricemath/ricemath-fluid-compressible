package fluidcompressible

import (
	"math"
	"testing"
)

// TestVibrationalUncertainMatchesDifference checks the vibrational forms against central differences.
func TestVibrationalUncertainMatchesDifference(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }
	x := []float64{1.4, 3000, 600, 300}
	sd := []float64{0.01, 30, 5, 3}
	rel := func(name string, got float64, f func(a []float64) float64, n int) {
		const h = 1e-5
		var sum float64
		for k := 0; k < n; k++ {
			a, b := append([]float64(nil), x...), append([]float64(nil), x...)
			a[k] *= 1 + h
			b[k] *= 1 - h
			sum += math.Pow((f(a)-f(b))/(2*h*x[k])*sd[k], 2)
		}
		if want := math.Sqrt(sum); math.Abs(got-want) > 1e-4*want {
			t.Errorf("%s std_dev %g want %g", name, got, want)
		}
	}
	gm, err := VibrationalGammaU(m(x[0], sd[0]), m(x[1], sd[1]), m(x[3], sd[3]))
	require(t, err == nil, err)
	rel("gamma", gm.StdDev, func(a []float64) float64 {
		v, callErr := VibrationalGamma(a[0], a[1], a[3])
		require(t, callErr == nil, callErr)
		return v
	}, 2)
	// the temperature slot is index 3: use a separate check below
	mach, err := VibrationalIsentropicMachU(m(x[0], sd[0]), m(x[1], sd[1]), m(x[2], sd[2]), m(x[3], sd[3]))
	require(t, err == nil, err)
	rel("mach", mach.StdDev, func(a []float64) float64 {
		v, callErr := VibrationalIsentropicMach(a[0], a[1], a[2], a[3])
		require(t, callErr == nil, callErr)
		return v
	}, 4)
	pr, err := VibrationalIsentropicPressureRatioU(m(x[0], sd[0]), m(x[1], sd[1]), m(x[2], sd[2]), m(x[3], sd[3]))
	require(t, err == nil, err)
	rel("pressure", pr.StdDev, func(a []float64) float64 {
		v, callErr := VibrationalIsentropicPressureRatio(a[0], a[1], a[2], a[3])
		require(t, callErr == nil, callErr)
		return v
	}, 4)
	y := []float64{1.4, 3000, 3, 300}
	x = y
	sh, err := VibrationalNormalShockU(m(y[0], sd[0]), m(y[1], sd[1]), m(y[2], 0.05), m(y[3], sd[3]))
	require(t, err == nil, err)
	sd[2] = 0.05
	rel("shock p", sh.PressureRatio.StdDev, func(a []float64) float64 {
		s, callErr := VibrationalNormalShock(a[0], a[1], a[2], a[3])
		require(t, callErr == nil, callErr)
		return s.PressureRatio
	}, 4)
	rel("shock rho", sh.DensityRatio.StdDev, func(a []float64) float64 {
		s, callErr := VibrationalNormalShock(a[0], a[1], a[2], a[3])
		require(t, callErr == nil, callErr)
		return s.DensityRatio
	}, 4)
	if _, callErr := VibrationalIsentropicMachPropagate([]float64{1.4, 3000, 300, 300}, []float64{0, 0, 0, 0}, nil); callErr == nil {
		t.Error("equal temperatures must be unavailable in Propagate")
	}
}

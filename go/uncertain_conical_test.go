package fluidcompressible

import (
	"math"
	"testing"
)

// TestConicalUncertainMatchesDifference checks the conical forms against central differences.
func TestConicalUncertainMatchesDifference(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }
	x := [3]float64{1.4, 2.5, 0.9}
	sd := [3]float64{0.01, 0.01, 0.005}
	fl, err := ConicalShockFlowTaylorMaccollU(m(x[0], sd[0]), m(x[1], sd[1]), m(x[2], sd[2]))
	if err != nil {
		t.Fatal(err)
	}
	got := []float64{fl.ConeAngle.StdDev, fl.SurfaceMach.StdDev, fl.SurfacePressureRatio.StdDev}
	pick := func(a [3]float64, i int) float64 {
		t.Helper()
		f, flowErr := ConicalShockFlowTaylorMaccoll(a[0], a[1], a[2])
		if flowErr != nil {
			t.Fatal(flowErr)
		}
		return []float64{f.ConeAngle, f.SurfaceMach, f.SurfacePressureRatio}[i]
	}
	const h = 1e-5
	for i := range got {
		var sum float64
		for k := range x {
			a, b := x, x
			a[k] += h
			b[k] -= h
			sum += math.Pow((pick(a, i)-pick(b, i))/(2*h)*sd[k], 2)
		}
		if want := math.Sqrt(sum); math.Abs(got[i]-want) > 1e-4*want {
			t.Errorf("flow %d std_dev %g want %g", i, got[i], want)
		}
	}
	mx, err := ConicalShockMaxConeAngleTaylorMaccollU(m(1.4, 0.01), m(2.5, 0.02))
	if err != nil || !(mx.StdDev > 0) {
		t.Fatal(mx, err)
	}
	w, err := ConicalShockWaveAngleTaylorMaccollU(m(1.4, 0.01), m(2.5, 0.02), m(0.3, 0.005), ShockBranchWeak)
	if err != nil || !(w.StdDev > 0) {
		t.Fatal(w, err)
	}
}

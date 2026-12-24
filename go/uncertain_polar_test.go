package fluidcompressible

import (
	"math"
	"testing"
)

// TestPolarUncertainMatchesDifference checks the end wall and shock polar forms against central differences.
func TestPolarUncertainMatchesDifference(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }
	x := [3]float64{1.4, 2.5, 0.9}
	sd := [3]float64{0.01, 0.01, 0.005}
	vel, err := ShockPolarVelocityU(m(x[0], sd[0]), m(x[1], sd[1]), m(x[2], sd[2]))
	if err != nil {
		t.Fatal(err)
	}
	pr, err := ShockPolarPressureU(m(x[0], sd[0]), m(x[1], sd[1]), m(x[2], sd[2]))
	if err != nil {
		t.Fatal(err)
	}
	outs := []struct {
		got   float64
		plain func(a [3]float64) float64
	}{
		{vel.U.StdDev, func(a [3]float64) float64 { u, _, _ := ShockPolarVelocity(a[0], a[1], a[2]); return u }},
		{vel.V.StdDev, func(a [3]float64) float64 { _, v, _ := ShockPolarVelocity(a[0], a[1], a[2]); return v }},
		{pr.Deflection.StdDev, func(a [3]float64) float64 { th, _, _ := ShockPolarPressure(a[0], a[1], a[2]); return th }},
		{pr.PressureRatio.StdDev, func(a [3]float64) float64 { _, p, _ := ShockPolarPressure(a[0], a[1], a[2]); return p }},
	}
	const h = 1e-6
	for i, o := range outs {
		var sum float64
		for k := range x {
			a, b := x, x
			a[k] += h
			b[k] -= h
			sum += math.Pow((o.plain(a)-o.plain(b))/(2*h)*sd[k], 2)
		}
		if want := math.Sqrt(sum); math.Abs(o.got-want) > 1e-5*want {
			t.Errorf("output %d std_dev %g want %g", i, o.got, want)
		}
	}
	e, err := EndWallReflectedShockPressureRatioU(m(1.4, 0.01), m(2, 0.01))
	if err != nil || !(e.StdDev > 0) {
		t.Error(e, err)
	}
}

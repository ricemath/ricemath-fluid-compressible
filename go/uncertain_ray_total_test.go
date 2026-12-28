package fluidcompressible

import (
	"math"
	"testing"
)

func TestRayleighTotalUncertain(t *testing.T) {
	type fn struct {
		u     func(g, m Measured[float64]) (Uncertain[float64], error)
		plain func(g, m float64) (float64, error)
	}
	for i, f := range []fn{
		{RayleighTotalTemperatureRatioU[float64], RayleighTotalTemperatureRatio[float64]},
		{RayleighTotalPressureRatioU[float64], RayleighTotalPressureRatio[float64]},
	} {
		for _, m := range []float64{0.5, 2.5} {
			const g, ug, um, h = 1.4, 0.01, 0.01, 1e-6
			r, err := f.u(Measured[float64]{g, ug}, Measured[float64]{m, um})
			if err != nil {
				t.Fatal(err)
			}
			v, err := f.plain(g, m)
			if err != nil {
				t.Fatal(err)
			}
			if math.Float64bits(r.Value) != math.Float64bits(v) {
				t.Errorf("%d: value bits", i)
			}
			a, err := f.plain(g+h, m)
			if err != nil {
				t.Fatal(err)
			}
			b, err := f.plain(g-h, m)
			if err != nil {
				t.Fatal(err)
			}
			dg := (a - b) / (2 * h)
			a, err = f.plain(g, m+h)
			if err != nil {
				t.Fatal(err)
			}
			b, err = f.plain(g, m-h)
			if err != nil {
				t.Fatal(err)
			}
			dm := (a - b) / (2 * h)
			want := math.Hypot(dg*ug, dm*um)
			if math.Abs(r.StdDev-want) > 1e-6*want {
				t.Errorf("%d M=%g: std %g want %g", i, m, r.StdDev, want)
			}
		}
	}
	r, err := RayleighTotalTemperatureRatioU(Measured[float64]{1.4, 0.01}, Measured[float64]{1, 0.01})
	if err != nil || r.Warning == nil || r.Warning.Kind != NearLimit {
		t.Fatalf("seam: want near_limit and nil error: %v %v", r, err)
	}
}

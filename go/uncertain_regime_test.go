package fluidcompressible

import (
	"math"
	"testing"
)

// TestRegimeInverseUncertainMatchesDifference checks each regime inverse against a central difference.
func TestRegimeInverseUncertainMatchesDifference(t *testing.T) {
	type tc struct {
		name  string
		g, y  float64
		plain func(g, y float64) (float64, error)
		u     func(g, y Measured[float64]) (Uncertain[float64], error)
	}
	sub, sup := RegimeSubsonic, RegimeSupersonic
	cases := []tc{
		{"area-sup", 1.4, 2, func(g, y float64) (float64, error) { return IsentropicMachFromAreaRatio(g, y, sup) }, func(g, y Measured[float64]) (Uncertain[float64], error) {
			return IsentropicMachFromAreaRatioU(g, y, sup)
		}},
		{"fanno-pt", 1.4, 1.5, func(g, y float64) (float64, error) { return FannoMachFromTotalPressureRatio(g, y, sub) }, func(g, y Measured[float64]) (Uncertain[float64], error) {
			return FannoMachFromTotalPressureRatioU(g, y, sub)
		}},
		{"fanno-f", 1.4, 0.5, func(g, y float64) (float64, error) { return FannoMachFromFrictionParameter(g, y, sub) }, func(g, y Measured[float64]) (Uncertain[float64], error) {
			return FannoMachFromFrictionParameterU(g, y, sub)
		}},
		{"ray-tt", 1.4, 0.8, func(g, y float64) (float64, error) { return RayleighMachFromTotalTemperatureRatio(g, y, sub) }, func(g, y Measured[float64]) (Uncertain[float64], error) {
			return RayleighMachFromTotalTemperatureRatioU(g, y, sub)
		}},
		{"ray-pt", 1.4, 1.05, func(g, y float64) (float64, error) { return RayleighMachFromTotalPressureRatio(g, y, sub) }, func(g, y Measured[float64]) (Uncertain[float64], error) {
			return RayleighMachFromTotalPressureRatioU(g, y, sub)
		}},
		{"ray-p", 1.4, 0.5, RayleighMachFromPressureRatio[float64], RayleighMachFromPressureRatioU[float64]},
	}
	for _, c := range cases {
		r, err := c.u(Measured[float64]{Value: c.g, StdDev: 0.01}, Measured[float64]{Value: c.y, StdDev: 0.001})
		if err != nil {
			t.Fatal(c.name, err)
		}
		const h = 1e-6
		a, err := c.plain(c.g+h, c.y)
		if err != nil {
			t.Fatal(err)
		}
		b, err := c.plain(c.g-h, c.y)
		if err != nil {
			t.Fatal(err)
		}
		d, err := c.plain(c.g, c.y+h)
		if err != nil {
			t.Fatal(err)
		}
		e, err := c.plain(c.g, c.y-h)
		if err != nil {
			t.Fatal(err)
		}
		dg, dy := (a-b)/(2*h), (d-e)/(2*h)
		want := math.Hypot(dg*0.01, dy*0.001)
		if math.Abs(r.StdDev-want) > 1e-5*want {
			t.Errorf("%s: std_dev %g want %g", c.name, r.StdDev, want)
		}
	}
	if _, err := IsentropicMachFromAreaRatioPropagate([]float64{1.4, 1}, []float64{0, 0}, nil, sub); err == nil {
		t.Error("ratio 1 must be unavailable in Propagate")
	}
	if r, err := IsentropicMachFromAreaRatioU(Exact(1.4), Exact(1.0), sub); err != nil || r.StdDev != 0 || r.Value != 1 {
		t.Error("exact ratio 1", r, err)
	}
}

// TestNormalShockTotalUncertainMatchesDifference checks the total pressure and Pitot forms.
func TestNormalShockTotalUncertainMatchesDifference(t *testing.T) {
	for _, f := range []struct {
		p func(g, m float64) (float64, error)
		u func(g, m Measured[float64]) (Uncertain[float64], error)
	}{{NormalShockTotalPressureRatio[float64], NormalShockTotalPressureRatioU[float64]}, {NormalShockPitotRatio[float64], NormalShockPitotRatioU[float64]}, {FannoFrictionParameter[float64], FannoFrictionParameterU[float64]}} {
		r, err := f.u(Measured[float64]{Value: 1.4, StdDev: 0.01}, Measured[float64]{Value: 2, StdDev: 0.01})
		if err != nil {
			t.Fatal(err)
		}
		const h = 1e-6
		a, err := f.p(1.4+h, 2)
		if err != nil {
			t.Fatal(err)
		}
		b, err := f.p(1.4-h, 2)
		if err != nil {
			t.Fatal(err)
		}
		c, err := f.p(1.4, 2+h)
		if err != nil {
			t.Fatal(err)
		}
		d, err := f.p(1.4, 2-h)
		if err != nil {
			t.Fatal(err)
		}
		want := math.Hypot((a-b)/(2*h)*0.01, (c-d)/(2*h)*0.01)
		if math.Abs(r.StdDev-want) > 1e-5*want {
			t.Errorf("std_dev %g want %g", r.StdDev, want)
		}
	}
}

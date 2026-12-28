package fluidcompressible

import (
	"math"
	"testing"
)

// TestObliqueUncertainMatchesDifference checks the oblique forms against central differences.
func TestObliqueUncertainMatchesDifference(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }
	type c3 struct {
		p func(a, b, c float64) (float64, error)
		u func(a, b, c Measured[float64]) (Uncertain[float64], error)
	}
	for i, f := range []c3{
		{ObliqueShockDeflection[float64], ObliqueShockDeflectionU[float64]},
		{ObliqueShockDownstreamMach[float64], ObliqueShockDownstreamMachU[float64]},
		{
			func(g, mm, th float64) (float64, error) { return ObliqueShockWaveAngle(g, mm, th, ShockBranchWeak) },
			func(g, mm, th Measured[float64]) (Uncertain[float64], error) {
				return ObliqueShockWaveAngleU(g, mm, th, ShockBranchWeak)
			},
		},
	} {
		x := [3]float64{1.4, 2, 0.8}
		if i == 2 {
			x[2] = 0.2
		}
		r, err := f.u(m(x[0], 0.01), m(x[1], 0.01), m(x[2], 0.005))
		if err != nil {
			t.Fatal(i, err)
		}
		const h = 1e-6
		var sum float64
		for k, s := range []float64{0.01, 0.01, 0.005} {
			a, b := x, x
			a[k] += h
			b[k] -= h
			ya, err := f.p(a[0], a[1], a[2])
			require(t, err == nil, err)
			yb, err := f.p(b[0], b[1], b[2])
			require(t, err == nil, err)
			d := (ya - yb) / (2 * h) * s
			sum += d * d
		}
		if want := math.Sqrt(sum); math.Abs(r.StdDev-want) > 1e-5*want {
			t.Errorf("case %d std_dev %g want %g", i, r.StdDev, want)
		}
	}
}

// TestObliqueCriticalUncertainMatchesDifference checks critical angles.
func TestObliqueCriticalUncertainMatchesDifference(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }
	for i, p := range []func(g, mm float64) (float64, error){ObliqueShockMaxDeflection[float64], ObliqueShockMaxDeflectionWaveAngle[float64], ObliqueShockSonicWaveAngle[float64], ObliqueShockSonicDeflection[float64]} {
		us := []func(g, mm Measured[float64]) (Uncertain[float64], error){ObliqueShockMaxDeflectionU[float64], ObliqueShockMaxDeflectionWaveAngleU[float64], ObliqueShockSonicWaveAngleU[float64], ObliqueShockSonicDeflectionU[float64]}
		r, err := us[i](m(1.4, 0.01), m(2, 0.01))
		if err != nil {
			t.Fatal(i, err)
		}
		const h = 1e-6
		a, err := p(1.4+h, 2)
		require(t, err == nil, err)
		b, err := p(1.4-h, 2)
		require(t, err == nil, err)
		c, err := p(1.4, 2+h)
		require(t, err == nil, err)
		d, err := p(1.4, 2-h)
		require(t, err == nil, err)
		want := math.Hypot((a-b)/(2*h)*0.01, (c-d)/(2*h)*0.01)
		if math.Abs(r.StdDev-want) > 1e-5*want {
			t.Errorf("crit %d std_dev %g want %g", i, r.StdDev, want)
		}
	}
	if _, err := ObliqueShockSonicWaveAngleU(m(1.4, 0), m(1, 0.1)); err == nil {
		t.Error("Mach 1 with a deviation must be unavailable")
	}
}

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
	require(t, err == nil, err)
	pr, err := ShockPolarPressureU(m(x[0], sd[0]), m(x[1], sd[1]), m(x[2], sd[2]))
	require(t, err == nil, err)
	outs := []struct {
		got   float64
		plain func(a [3]float64) float64
	}{
		{vel.U.StdDev, func(a [3]float64) float64 {
			u, _, callErr := ShockPolarVelocity(a[0], a[1], a[2])
			require(t, callErr == nil, callErr)
			return u
		}},
		{vel.V.StdDev, func(a [3]float64) float64 {
			_, v, callErr := ShockPolarVelocity(a[0], a[1], a[2])
			require(t, callErr == nil, callErr)
			return v
		}},
		{pr.Deflection.StdDev, func(a [3]float64) float64 {
			th, _, callErr := ShockPolarPressure(a[0], a[1], a[2])
			require(t, callErr == nil, callErr)
			return th
		}},
		{pr.PressureRatio.StdDev, func(a [3]float64) float64 {
			_, p, callErr := ShockPolarPressure(a[0], a[1], a[2])
			require(t, callErr == nil, callErr)
			return p
		}},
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

// TestReflectionUncertainMatchesDifference checks each output of the regular reflection.
func TestReflectionUncertainMatchesDifference(t *testing.T) {
	x := [3]float64{1.4, 4, 0.5}
	sd := [3]float64{0.01, 0.02, 0.005}
	r, err := ObliqueShockRegularReflectionU(Measured[float64]{Value: x[0], StdDev: sd[0]}, Measured[float64]{Value: x[1], StdDev: sd[1]}, Measured[float64]{Value: x[2], StdDev: sd[2]}, ShockBranchWeak)
	require(t, err == nil, err)
	got := []float64{r.Deflection.StdDev, r.IntermediateMach.StdDev, r.ReflectedWaveAngle.StdDev, r.WallAngle.StdDev, r.DownstreamMach.StdDev, r.PressureRatio.StdDev}
	pick := func(a [3]float64, i int) float64 {
		s, err := ObliqueShockRegularReflection(a[0], a[1], a[2], ShockBranchWeak)
		require(t, err == nil, err)
		return []float64{s.Deflection, s.IntermediateMach, s.ReflectedWaveAngle, s.WallAngle, s.DownstreamMach, s.PressureRatio}[i]
	}
	const h = 1e-6
	for i := range got {
		var sum float64
		for k := range x {
			a, b := x, x
			a[k] += h
			b[k] -= h
			sum += math.Pow((pick(a, i)-pick(b, i))/(2*h)*sd[k], 2)
		}
		if want := math.Sqrt(sum); math.Abs(got[i]-want) > 1e-4*want {
			t.Errorf("output %d std_dev %g want %g", i, got[i], want)
		}
	}
}

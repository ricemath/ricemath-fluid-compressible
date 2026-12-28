package fluidcompressible

import (
	"math"
	"testing"
)

// Scenario "Complete Go API coverage": the flow forms keep the plain bits and match a central difference.
func TestFlowFormsGradient(t *testing.T) {
	type fn func(v []float64) (float64, error)
	cases := []struct {
		name  string
		vals  []float64
		plain fn
		prop  func(v, s []float64, c [][]float64) (Propagated[float64], error)
	}{
		{"max_angle", []float64{1.4}, func(v []float64) (float64, error) { return PrandtlMeyerMaxAngle(v[0]) }, PrandtlMeyerMaxAnglePropagate[float64]},
		{"pm_mach", []float64{1.4, 0.3}, func(v []float64) (float64, error) { return PrandtlMeyerMach(v[0], v[1]) }, PrandtlMeyerMachPropagate[float64]},
		{"pm_mach_small", []float64{1.4, 0.01}, func(v []float64) (float64, error) { return PrandtlMeyerMach(v[0], v[1]) }, PrandtlMeyerMachPropagate[float64]},
		{"fan", []float64{1.4, 2, 0.1}, func(v []float64) (float64, error) { return ExpansionFanMach(v[0], v[1], v[2]) }, ExpansionFanMachPropagate[float64]},
		{"mu", []float64{2}, func(v []float64) (float64, error) { return MachAngle(v[0]) }, MachAnglePropagate[float64]},
	}
	for _, c := range cases {
		s := make([]float64, len(c.vals))
		p, err := c.prop(c.vals, s, nil)
		require(t, err == nil, c.name, err)
		want, err := c.plain(c.vals)
		if err != nil {
			t.Fatal(err)
		}
		require(t, math.Float64bits(p.Output.Value) == math.Float64bits(want), c.name, "bits")
		for i := range c.vals {
			h := 1e-6 * math.Max(1, math.Abs(c.vals[i]))
			up, dn := append([]float64{}, c.vals...), append([]float64{}, c.vals...)
			up[i] += h
			dn[i] -= h
			a, err := c.plain(up)
			if err != nil {
				t.Fatal(err)
			}
			b, err := c.plain(dn)
			if err != nil {
				t.Fatal(err)
			}
			require(t, relClose(p.Gradient[i], (a-b)/(2*h), 1e-4), c.name, i, p.Gradient[i], (a-b)/(2*h))
		}
	}
}

// Scenario "Seam corners and threshold": near Mach sqrt(5)/2 the angle keeps its value with a warning.
func TestPrandtlMeyerSeamCorner(t *testing.T) {
	m := math.Sqrt(1.25)
	plain := must(PrandtlMeyerAngle(1.4, m))
	r, err := PrandtlMeyerAngleU(Exact(1.4), Measured[float64]{Value: m, StdDev: 0.001})
	require(t, err == nil && r.Value == plain && r.Warning != nil && r.Warning.Input == "mach", r, err)
	_, err = MachAngleU(Measured[float64]{Value: 1, StdDev: 0.1})
	require(t, err != nil, "infinite slope at Mach 1")
}

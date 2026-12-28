package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

func TestUncertainCorrelatedAndIndependent(t *testing.T) {
	in := []Measured[float64]{{Value: 1, StdDev: 0.1}, {Value: 2, StdDev: 0.2}}
	g := []float64{3, -2}
	p, err := Propagate(5.0, g, in, nil, []string{"a", "b"}, nil)
	require(t, err == nil, err)
	want := math.Sqrt(9*0.01 + 4*0.04)
	require(t, math.Abs(p.Output.StdDev-want) < 1e-15, p.Output.StdDev, want)
	c := [][]float64{{1, 0.5}, {0.5, 1}}
	p, err = Propagate(5.0, g, in, c, nil, nil)
	require(t, err == nil, err)
	want = math.Sqrt(9*0.01 + 4*0.04 + 2*3*-2*0.1*0.2*0.5)
	require(t, math.Abs(p.Output.StdDev-want) < 1e-15, p.Output.StdDev, want)
	for _, bad := range [][][]float64{{{1, 0.5}, {0.4, 1}}, {{1, 2}, {2, 1}}, {{2, 0}, {0, 1}}, {{1}}} {
		_, err = Propagate(5.0, g, in, bad, nil, nil)
		var e *BadCorrelationError
		require(t, errors.As(err, &e) && errors.Is(err, ErrBadCorrelation), bad)
	}
	// float32 inputs work too
	p32, err := Propagate(float32(1), []float64{1}, []Measured[float32]{{Value: 1, StdDev: 0.5}}, nil, nil, nil)
	require(t, err == nil && p32.Output.StdDev == 0.5, err)
}

func TestUncertainExactInputs(t *testing.T) {
	in := []Measured[float64]{Exact(1.0), {Value: 2, StdDev: 0.2}}
	p, err := Propagate(0.0, []float64{math.Inf(1), 2}, in, nil, nil, nil)
	require(t, err == nil && math.Abs(p.Output.StdDev-0.4) < 1e-15, err, p)
	p, err = Propagate(0.0, []float64{3, 4}, []Measured[float64]{Exact(1.0), Exact(2.0)}, nil, nil, nil)
	require(t, err == nil && p.Output.StdDev == 0 && p.Gradient[0] == 3 && p.Gradient[1] == 4, err, p)
	require(t, ApplySeams(&p, Seam{Input: "x", Sides: []SeamSide{{1, []float64{3, 4}}, {1, []float64{3, 4}}}}) == nil)
	require(t, p.Output.StdDev == 0 && p.Gradient[0] == 3 && p.Output.Warning != nil, p)
	_, err = Propagate(0.0, []float64{math.NaN(), 1}, []Measured[float64]{{Value: 1, StdDev: 0.1}, Exact(1.0)}, nil, nil, nil)
	require(t, errors.Is(err, ErrUnavailable), err)
}

func TestUncertainInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var e *BadStdDevError
		require(t, errors.As(err, &e) && errors.Is(err, ErrBadStdDev), s)
		_, err = Propagate(0.0, []float64{1}, []Measured[float64]{{Value: 1, StdDev: s}}, nil, []string{"mach"}, nil)
		require(t, errors.As(err, &e) && e.Input == "mach" && contains(err.Error(), "std_dev"), err)
	}
	m, err := NewMeasured(1.0, 0.0)
	require(t, err == nil && m == Exact(1.0))
}

func contains(s, sub string) bool {
	for i := 0; i+len(sub) <= len(s); i++ {
		if s[i:i+len(sub)] == sub {
			return true
		}
	}
	return false
}

func TestUncertainRangeBoundaries(t *testing.T) {
	lim := []Limit{{Lo: 1, HasLo: true, LoOpen: true}, {Hi: 5, HasHi: true}}
	in := []Measured[float64]{{Value: 1.05, StdDev: 0.03}, {Value: 3, StdDev: 0.1}}
	p, err := Propagate(0.0, []float64{1, 1}, in, nil, []string{"gamma", "mach"}, lim)
	require(t, err == nil && p.Output.Warning != nil && p.Output.Warning.String() == "near_limit: gamma", err, p)
	in[0].StdDev = 0.01
	p, err = Propagate(0.0, []float64{1, 1}, in, nil, []string{"gamma", "mach"}, lim)
	if err != nil {
		t.Fatal(err)
	}
	require(t, p.Output.Warning == nil, p)
	in[1].StdDev = 1.1
	p, err = Propagate(0.0, []float64{1, 1}, in, nil, []string{"gamma", "mach"}, lim)
	if err != nil {
		t.Fatal(err)
	}
	require(t, p.Output.Warning != nil && p.Output.Warning.Input == "mach", p)
	// open limit hit exactly
	in = []Measured[float64]{{Value: 1.5, StdDev: 0.25}, Exact(1.0)}
	p, err = Propagate(0.0, []float64{1, 1}, in, nil, []string{"gamma", "mach"}, lim)
	if err != nil {
		t.Fatal(err)
	}
	require(t, p.Output.Warning != nil, p)
}

func TestUncertainCornersAndSeams(t *testing.T) {
	in := []Measured[float64]{{Value: 1, StdDev: 0.1}, {Value: 2, StdDev: 0.1}}
	p, err := Propagate(0.0, []float64{1, 1}, in, nil, nil, nil)
	require(t, err == nil)
	u := float64(p.Output.StdDev)
	// two seams, four combinations; the largest deviation comes from the last side
	a := Seam{Input: "a", Sides: []SeamSide{{0, []float64{1, 1}}, {0.001 * u, []float64{2, 1}}}}
	b := Seam{Input: "b", Sides: []SeamSide{{0, []float64{1, 1}}, {0, []float64{1, 2}}}}
	require(t, ApplySeams(&p, a, b) == nil)
	umax := math.Sqrt(5 * 0.01)
	s := 0.001 * u
	require(t, p.Output.Warning != nil && p.Output.Warning.Input == "a", p)
	require(t, math.Abs(p.Output.StdDev-(umax+s)) < 1e-15, p.Output.StdDev, umax+s)
}

func TestUncertainJumpAvailability(t *testing.T) {
	in := []Measured[float64]{{Value: 1, StdDev: 0.1}}
	p, err := Propagate(0.0, []float64{1}, in, nil, nil, nil)
	if err != nil {
		t.Fatal(err)
	}
	before := p
	err := ApplySeams(&p, Seam{Input: "x", Sides: []SeamSide{{0, []float64{1}}, {0.5, []float64{1}}}})
	var ue *UnavailableError
	require(t, errors.As(err, &ue) && p.Output == before.Output && p.Output.Warning == nil, err)

	good := p
	all := []Propagated[float64]{good, {}}
	fs, err := Fields(all, []error{nil, err})
	require(t, err == nil && len(fs) == 2 && fs[0].Err == nil && fs[0].Value == 0, err)
	require(t, math.IsNaN(fs[1].Value) && math.IsNaN(fs[1].StdDev) && errors.Is(fs[1].Err, ErrUnavailable))
	// all unavailable: function error; hard error wins
	un := &UnavailableError{Reason: "r"}
	_, err = Fields([]Propagated[float64]{{}, {}}, []error{un, un})
	require(t, errors.Is(err, ErrUnavailable))
	_, err = Fields([]Propagated[float64]{{}, good}, []error{&BadStdDevError{Input: "x"}, nil})
	require(t, errors.Is(err, ErrBadStdDev))
	_, err = Fields([]Propagated[float64]{good}, []error{nil, nil})
	require(t, errors.Is(err, ErrInvalidInput))
}

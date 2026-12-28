package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

// invCase pairs an inverse U form with its plain function and a valid ratio.
type invCase struct {
	name  string
	u     func(g, x Measured[float64]) (Uncertain[float64], error)
	plain func(g, x float64) (float64, error)
	x     float64
}

func invCases() []invCase {
	return []invCase{
		{"IsenT", IsentropicMachFromTemperatureRatioU[float64], IsentropicMachFromTemperatureRatio[float64], 1.8},
		{"IsenP", IsentropicMachFromPressureRatioU[float64], IsentropicMachFromPressureRatio[float64], 3.5},
		{"IsenRho", IsentropicMachFromDensityRatioU[float64], IsentropicMachFromDensityRatio[float64], 1.5},
		{"NsP", NormalShockMachFromPressureRatioU[float64], NormalShockMachFromPressureRatio[float64], 2.0},
		{"NsRho", NormalShockMachFromDensityRatioU[float64], NormalShockMachFromDensityRatio[float64], 2.0},
		{"NsT", NormalShockMachFromTemperatureRatioU[float64], NormalShockMachFromTemperatureRatio[float64], 1.5},
		{"NsM2", NormalShockMachFromDownstreamMachU[float64], NormalShockMachFromDownstreamMach[float64], 0.8},
		{"FannoT", FannoMachFromTemperatureRatioU[float64], FannoMachFromTemperatureRatio[float64], 1.1},
		{"FannoP", FannoMachFromPressureRatioU[float64], FannoMachFromPressureRatio[float64], 1.5},
		{"NsPt", NormalShockMachFromTotalPressureRatioU[float64], NormalShockMachFromTotalPressureRatio[float64], 0.7},
	}
}

// The value has the plain bits; the standard deviation matches a central difference of the plain function.
func TestInverseUncertainMatchesDifference(t *testing.T) {
	const g, ug, ux = 1.4, 0.01, 0.005
	for _, c := range invCases() {
		r, err := c.u(Measured[float64]{g, ug}, Measured[float64]{c.x, ux})
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		v, err := c.plain(g, c.x)
		if err != nil {
			t.Fatal(err)
		}
		if math.Float64bits(r.Value) != math.Float64bits(v) {
			t.Errorf("%s: value bits differ", c.name)
		}
		h := 1e-6
		a, err := c.plain(g+h, c.x)
		if err != nil {
			t.Fatal(err)
		}
		b, err := c.plain(g-h, c.x)
		if err != nil {
			t.Fatal(err)
		}
		dg := (a - b) / (2 * h)
		a, err = c.plain(g, c.x+h)
		if err != nil {
			t.Fatal(err)
		}
		b, err = c.plain(g, c.x-h)
		if err != nil {
			t.Fatal(err)
		}
		dx := (a - b) / (2 * h)
		want := math.Hypot(dg*ug, dx*ux)
		if math.Abs(r.StdDev-want) > 1e-6*want {
			t.Errorf("%s: std %g want %g", c.name, r.StdDev, want)
		}
	}
}

func TestInverseUncertainErrors(t *testing.T) {
	_, err := NormalShockMachFromTotalPressureRatioU(Measured[float64]{1.4, 0}, Measured[float64]{1, 0.01})
	var ue *UnavailableError
	if !errors.As(err, &ue) {
		t.Fatalf("want unavailable at ratio 1, got %v", err)
	}
	r, err := NormalShockMachFromTotalPressureRatioU(Measured[float64]{1.4, 0.01}, Measured[float64]{1, 0})
	if err != nil || r.Value != 1 {
		t.Fatalf("exact ratio 1: %v %v", r, err)
	}
	_, err = NormalShockMachFromTotalPressureRatioPropagate([]float64{1.4, 1}, []float64{0, 0}, nil)
	if !errors.As(err, &ue) {
		t.Fatalf("propagate at ratio 1 must err, got %v", err)
	}
	_, err = IsentropicMachFromTemperatureRatioU(Measured[float64]{1.4, 0}, Measured[float64]{0.5, 0})
	var nv *NoValueError
	if !errors.As(err, &nv) {
		t.Fatalf("want NoValueError, got %v", err)
	}
	r, err = IsentropicMachFromDensityRatioU(Measured[float64]{1.4, 0}, Measured[float64]{1.01, 0.01})
	if err != nil || r.Warning == nil || r.Warning.Kind != NearLimit {
		t.Fatalf("want near_limit with nil err: %v %v", r, err)
	}
}

func TestFannoTotalPressureUncertain(t *testing.T) {
	r, err := FannoTotalPressureRatioU(Measured[float64]{1.4, 0.01}, Measured[float64]{2, 0.01})
	v, err := FannoTotalPressureRatio(1.4, 2.0)
	if err != nil {
		t.Fatal(err)
	}
	if err != nil || math.Float64bits(r.Value) != math.Float64bits(v) || !(r.StdDev > 0) {
		t.Fatalf("%v %v", r, err)
	}
}

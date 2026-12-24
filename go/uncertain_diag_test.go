package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

// Scenario "Complete Rust diagnostic parity": the same input or output gives the same diagnostic.
func TestCompleteDiagnosticParity(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }
	var bs *BadStdDevError
	var iv *InvalidInputError
	var ua *UnavailableError
	// a bad standard deviation names its input
	_, err := NormalShockPitotRatioU(m(1.4, 0), m(2, math.NaN()))
	require(t, errors.As(err, &bs) && bs.Input == "mach", err)
	_, err = ObliqueShockDeflectionU(m(1.4, 0), m(2, 0), m(0.8, -1))
	require(t, errors.As(err, &bs) && bs.Input == "beta", err)
	// a plain error comes back unchanged
	_, err = FannoFrictionParameterU(m(1.4, 0), m(-1, 0))
	require(t, errors.As(err, &iv), err)
	// a bad correlation matrix
	_, err = NormalShockTotalPressureRatioPropagate([]float64{1.4, 2}, []float64{0.01, 0.01}, [][]float64{{1, 2}, {2, 1}})
	require(t, errors.Is(err, ErrBadCorrelation), err)
	// near_limit is visible with a nil error
	r, err := EndWallReflectedShockPressureRatioU(m(1.4, 0.01), m(1.01, 0.05))
	require(t, err == nil && r.Warning != nil && r.Warning.Input == "incident_mach", r, err)
	// an infinite slope: unavailable in Propagate, also for exact inputs; plain value in U when exact
	_, err = IsentropicMachFromAreaRatioPropagate([]float64{1.4, 1}, []float64{0, 0}, nil, RegimeSupersonic)
	require(t, errors.As(err, &ua), err)
	_, err = RayleighMachFromTotalPressureRatioU(m(1.4, 0), m(1, 0.01), RegimeSupersonic)
	require(t, errors.As(err, &ua), err)
	_, err = ObliqueShockSonicWaveAngleU(m(1.4, 0), m(1, 0.01))
	require(t, errors.As(err, &ua), err)
	// a function with several outputs: an unavailable output is NaN with Err; the others stay
	e, err := VibrationalNormalShockU(m(1.4, 0), m(3000, 0), m(1, 0), m(300, 0))
	require(t, err == nil && e.PressureRatio.Err == nil && e.PressureRatio.Value == 1, e, err)
	// the vibrational Mach number at equal temperatures: exact inputs give Mach 0 and std_dev 0 in U
	z, err := VibrationalIsentropicMachU(m(1.4, 0), m(3000, 0), m(300, 0), m(300, 0))
	require(t, err == nil && z.StdDev == 0 && z.Value == 0, z, err)
	_, err = VibrationalIsentropicMachU(m(1.4, 0), m(3000, 0), m(300, 0), m(300, 1))
	require(t, errors.As(err, &ua), err)
	// no cone surface
	_, err = ConicalShockFlowTaylorMaccollU(m(1.4, 0), m(2, 0), m(0.1, 0))
	require(t, err != nil, err)
}

package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

func TestPrandtlMeyerAngleSonicMaximumAndInverseRoundTrip(t *testing.T) {
	for _, g := range []float64{1.4, 1.1, 5.0 / 3} {
		require(t, must(PrandtlMeyerAngle(g, 1)) == 0, g)
		require(t, must(PrandtlMeyerMach(g, 0)) == 1, g)
		for _, m := range []float64{1.01, 1.5, 3, 20} {
			nu := must(PrandtlMeyerAngle(g, m))
			actual := must(PrandtlMeyerMach(g, nu))
			require(t, math.Abs(actual-m) <= 1e-10*m, g, m, actual)
		}
	}
	expected := math.Pi / 2 * (math.Sqrt(6) - 1)
	require(t, math.Abs(must(PrandtlMeyerMaxAngle(1.4))-expected) <= 4*eps[float64]())
}

func TestExpansionFanMachTurnIncreasesMach(t *testing.T) {
	m := must(ExpansionFanMach(1.4, 2.0, 0.0))
	require(t, math.Abs(m-2) <= 2e-12, m)
	require(t, must(ExpansionFanMach(1.4, 2.0, 0.1)) > m, m)
}

func TestMachAngleKnownAngles(t *testing.T) {
	require(t, must(MachAngle(1.0)) == math.Pi/2)
	require(t, math.Abs(must(MachAngle(2.0))-math.Pi/6) <= 4*eps[float64]())
}

func TestPrandtlMeyerMachMaximumExcludesFiniteInverse(t *testing.T) {
	maxAngle := must(PrandtlMeyerMaxAngle(1.4))
	for _, nu := range []float64{3, maxAngle} {
		_, err := PrandtlMeyerMach(1.4, nu)
		require(t, errors.Is(err, ErrNoValue), nu, err)
	}
	_, err := ExpansionFanMach(1.4, 1.0, maxAngle)
	require(t, errors.Is(err, ErrNoValue), err)
}

func TestExpansionFanMachInputChecksFollowArgumentOrder(t *testing.T) {
	for _, tc := range []struct {
		g, m, turn float64
		name       string
	}{
		{1, 0, -1, "gamma"}, {1.4, 0, -1, "mach"}, {1.4, 2, -1, "turn"},
	} {
		_, err := ExpansionFanMach(tc.g, tc.m, tc.turn)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == tc.name, tc, err)
	}
	_, err := PrandtlMeyerMach(1.0, -1.0)
	var invalid *InvalidInputError
	require(t, errors.As(err, &invalid) && invalid.Name == "gamma", err)
}

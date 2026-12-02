package fluidcompressible

import (
	"errors"
	"testing"
)

func TestSolveRisingAndFalling(t *testing.T) {
	for _, tc := range []struct {
		f                    func(float64) (float64, error)
		lo, hi, target, want float64
	}{
		{func(x float64) (float64, error) { return float64(x*x) + x, nil }, 0, 10, 6, 2},
		{func(x float64) (float64, error) { return 1 / x, nil }, 0.25, 4, 3, 1.0 / 3},
	} {
		got, err := solveMonotone(tc.f, tc.lo, tc.hi, growNo, tc.target)
		require(t, err == nil && closeEnough(got, tc.want, 4), got, err)
	}
	got, err := solveMonotone(func(x float32) (float32, error) { return x * x * x, nil }, 0, 2, growNo, 0.125)
	require(t, err == nil && closeEnough(got, float32(0.5), 4), got, err)
}

func TestSolveEndsAndNoValue(t *testing.T) {
	for _, target := range []float64{1, 2} {
		got, err := solveMonotone(func(x float64) (float64, error) { return x + 1, nil }, 0, 1, growNo, target)
		require(t, err == nil && got == target-1, got, err)
	}
	_, err := solveMonotone(func(x float64) (float64, error) { return x, nil }, 0, 1, growNo, 2)
	require(t, errors.Is(err, ErrNoValue), err)
}

func TestSolveGrowth(t *testing.T) {
	for _, tc := range []struct {
		f                    func(float64) (float64, error)
		lo, hi, target, want float64
		grow                 growth
		noValue              bool
	}{
		{func(x float64) (float64, error) { return x, nil }, 1, 2, 1e300, 1e300, growUp, false},
		{func(x float64) (float64, error) { return x / (1 + x), nil }, 1, 2, 1.5, 0, growUp, true},
		{func(x float64) (float64, error) { return 1 / x, nil }, 0.5, 1, 1e30, 1e-30, growDown, false},
		{func(x float64) (float64, error) { return x + 1, nil }, 0.5, 1, 0.5, 0, growDown, true},
	} {
		got, err := solveMonotone(tc.f, tc.lo, tc.hi, tc.grow, tc.target)
		if tc.noValue {
			require(t, errors.Is(err, ErrNoValue), err)
		} else {
			require(t, err == nil && closeEnough(got, tc.want, 4), got, err)
		}
	}
}

func TestSolveErrorsPassThrough(t *testing.T) {
	expected := &NoConvergenceError{Reason: "test"}
	_, err := solveMonotone(func(x float64) (float64, error) {
		if x > 0.5 {
			return 0, expected
		}
		return x, nil
	}, 0, 1, growNo, 0.25)
	require(t, errors.Is(err, expected), err)
}

func TestSolveAStepFunctionStopsAtTheJump(t *testing.T) {
	got, err := solveMonotone(func(x float64) (float64, error) { return choose(x < 1.0/3, 0.0, 1.0), nil }, 0, 1, growNo, 0.5)
	require(t, err == nil && closeEnough(got, 1.0/3, 4), got, err)
}

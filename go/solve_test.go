package fluidcompressible

import (
	"errors"
	"testing"
)

func TestSolveMonotone(t *testing.T) {
	for _, tc := range []struct {
		name                 string
		f                    func(float64) (float64, error)
		lo, hi, target, want float64
		grow                 growth
		noValue              bool
	}{
		{"rising", func(x float64) (float64, error) { return float64(x*x) + x, nil }, 0, 10, 6, 2, growNo, false},
		{"falling", func(x float64) (float64, error) { return 1 / x, nil }, 0.25, 4, 3, 1.0 / 3, growNo, false},
		{"lo", func(x float64) (float64, error) { return x + 1, nil }, 0, 1, 1, 0, growNo, false},
		{"hi", func(x float64) (float64, error) { return x + 1, nil }, 0, 1, 2, 1, growNo, false},
		{"no value", func(x float64) (float64, error) { return x, nil }, 0, 1, 2, 0, growNo, true},
		{"up", func(x float64) (float64, error) { return x, nil }, 1, 2, 1e300, 1e300, growUp, false},
		{"overflow", func(x float64) (float64, error) { return x / (1 + x), nil }, 1, 2, 1.5, 0, growUp, true},
		{"down", func(x float64) (float64, error) { return 1 / x, nil }, 0.5, 1, 1e30, 1e-30, growDown, false},
		{"underflow", func(x float64) (float64, error) { return x + 1, nil }, 0.5, 1, 0.5, 0, growDown, true},
		{"step", func(x float64) (float64, error) { return choose(x < 1.0/3, 0.0, 1.0), nil }, 0, 1, 0.5, 1.0 / 3, growNo, false},
	} {
		t.Run(tc.name, func(t *testing.T) {
			got, err := solveMonotone(tc.f, tc.lo, tc.hi, tc.grow, tc.target)
			require(t, choose(tc.noValue, errors.Is(err, ErrNoValue), err == nil && closeEnough(got, tc.want, 4)), got, err)
		})
	}
	got, err := solveMonotone(func(x float32) (float32, error) { return x * x * x, nil }, 0, 2, growNo, 0.125)
	require(t, err == nil && closeEnough(got, float32(0.5), 4), got, err)
	expected := &NoConvergenceError{Reason: "test"}
	_, err = solveMonotone(func(x float64) (float64, error) {
		if x > 0.5 {
			return 0, expected
		}
		return x, nil
	}, 0, 1, growNo, 0.25)
	require(t, errors.Is(err, expected), err)
}

package fluidcompressible

import (
	"errors"
	"math"
)

func checkedInverseRatio[T Float](gamma, ratio T) error {
	if err := checkFannoInverse(gamma, ratio, "ratio"); err != nil {
		return err
	}
	if ratio < 1 {
		return &NoValueError{Reason: "no Mach number gives a ratio below 1"}
	}
	return nil
}

func inverseBranch[T Float](regime Regime) (T, T, growth) {
	if regime == RegimeSubsonic {
		return 0.5, 1, growDown
	}
	return 1, 2, growUp
}

// IsentropicMachFromTemperatureRatio returns sqrt((ratio-1)*2/(gamma-1)) from T0/T (no unit).
// Errors: InvalidInputError (gamma finite > 1, then ratio finite >= 0);
// NoValueError (ratio < 1 or nonfinite result).
func IsentropicMachFromTemperatureRatio[T Float](gamma T, ratio T) (T, error) {
	if err := checkedInverseRatio(gamma, ratio); err != nil {
		return 0, err
	}
	return value(sqrt((ratio - 1) * 2 / (gamma - 1)))
}

// IsentropicMachFromPressureRatio returns sqrt(2/(gamma-1)*expm1((gamma-1)/gamma*log(ratio)))
// from p0/p (no unit). Errors: InvalidInputError (gamma finite > 1, then ratio finite >= 0);
// NoValueError (ratio < 1 or nonfinite result).
func IsentropicMachFromPressureRatio[T Float](gamma T, ratio T) (T, error) {
	if err := checkedInverseRatio(gamma, ratio); err != nil {
		return 0, err
	}
	exponent := (gamma - 1) / gamma * ln(ratio)
	return value(sqrt(2 / (gamma - 1) * expM1(exponent)))
}

// IsentropicMachFromDensityRatio returns sqrt(2/(gamma-1)*expm1((gamma-1)*log(ratio)))
// from rho0/rho (no unit). Errors: InvalidInputError (gamma finite > 1, then ratio finite >= 0);
// NoValueError (ratio < 1 or nonfinite result).
func IsentropicMachFromDensityRatio[T Float](gamma T, ratio T) (T, error) {
	if err := checkedInverseRatio(gamma, ratio); err != nil {
		return 0, err
	}
	exponent := (gamma - 1) * ln(ratio)
	return value(sqrt(2 / (gamma - 1) * expM1(exponent)))
}

// IsentropicMachFromAreaRatio solves A/A* = ratio for Mach on the chosen branch (no unit).
// Errors: InvalidInputError (gamma finite > 1, then ratio finite >= 0);
// NoValueError (ratio < 1 or no finite root); NoConvergenceError (solver step limit).
func IsentropicMachFromAreaRatio[T Float](gamma T, ratio T, regime Regime) (T, error) {
	if err := checkedInverseRatio(gamma, ratio); err != nil {
		return 0, err
	}
	if ratio == 1 {
		return 1, nil
	}
	return solveAreaInverse(gamma, ratio, regime, false)
}

func solveAreaInverse[T Float](gamma, ratio T, regime Regime, fanno bool) (T, error) {
	lo, hi, grow := inverseBranch[T](regime)
	f := func(m T) (T, error) {
		v, err := IsentropicAreaRatio(gamma, m)
		if errors.Is(err, ErrNoValue) {
			if fanno {
				return T(math.Inf(1)), nil
			}
			return choose(is32[T](), fromF64[T](math.MaxFloat32), fromF64[T](math.MaxFloat64)), nil
		}
		return v, err
	}
	mach, err := finiteSolve(f, lo, hi, grow, ratio)
	if err == nil && !fanno {
		_, err = IsentropicAreaRatio(gamma, mach)
	}
	return mach, err
}

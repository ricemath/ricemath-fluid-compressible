package fluidcompressible

import (
	"errors"
	"math"
)

func fannoInverseNoValue() error {
	return &NoValueError{Reason: "no finite Mach number of the branch gives the value"}
}

func checkFannoInverse[T Float](gamma, v T, name string) error {
	if err := checkGamma(gamma); err != nil {
		return err
	}
	return checkNonNegative(name, v)
}

// FannoMachFromFrictionParameter solves 4*f*L*/D = value for Mach on the chosen branch (no unit).
// Errors: InvalidInputError (gamma finite > 1, then value finite >= 0);
// NoValueError (supersonic value >= (gamma+1)/(2*gamma)*log((gamma+1)/(gamma-1))-1/gamma,
// no finite root); NoConvergenceError (solver step limit). Zero gives Mach one.
func FannoMachFromFrictionParameter[T Float](gamma T, v T, regime Regime) (T, error) {
	if err := checkFannoInverse(gamma, v, "value"); err != nil {
		return 0, err
	}
	if v == 0 {
		return value(T(1))
	}
	f := func(m T) (T, error) { return FannoFrictionParameter(gamma, m) }
	var mach T
	var err error
	if regime == RegimeSubsonic {
		mach, err = solveMonotone(f, T(0.5), T(1), growDown, v)
	} else {
		limit := T((gamma+1)/(2*gamma)*ln((gamma+1)/(gamma-1))) - 1/gamma
		if v >= limit {
			return 0, fannoInverseNoValue()
		}
		mach, err = solveMonotone(f, T(1), T(2), growUp, v)
	}
	if err != nil {
		return 0, err
	}
	return value(mach)
}

// FannoMachFromTotalPressureRatio solves p0/p0* = A/A* for Mach on the chosen branch (no unit).
// Errors: InvalidInputError (gamma finite > 1, then ratio finite >= 0);
// NoValueError (ratio < 1 or no finite root); NoConvergenceError (solver step limit).
func FannoMachFromTotalPressureRatio[T Float](gamma T, ratio T, regime Regime) (T, error) {
	if err := checkFannoInverse(gamma, ratio, "ratio"); err != nil {
		return 0, err
	}
	if ratio < 1 {
		return 0, fannoInverseNoValue()
	}
	if ratio == 1 {
		return value(T(1))
	}
	f := func(m T) (T, error) {
		v, err := IsentropicAreaRatio(gamma, m)
		if errors.Is(err, ErrNoValue) {
			return T(math.Inf(1)), nil
		}
		return v, err
	}
	lo, hi, grow := inverseBranch[T](regime)
	mach, err := solveMonotone(f, lo, hi, grow, ratio)
	if err != nil {
		return 0, err
	}
	return value(mach)
}

// FannoMachFromTemperatureRatio returns sqrt((c/ratio-1)*2/(gamma-1)), c=(gamma+1)/2 (no unit).
// Errors: InvalidInputError (gamma finite > 1, then ratio finite >= 0);
// NoValueError (ratio zero, above (gamma+1)/2, or nonfinite result).
func FannoMachFromTemperatureRatio[T Float](gamma T, ratio T) (T, error) {
	if err := checkFannoInverse(gamma, ratio, "ratio"); err != nil {
		return 0, err
	}
	c := (gamma + 1) * 0.5
	if ratio == 0 || (ratio > 1 && (ratio-1)*2 > gamma-1) {
		return 0, fannoInverseNoValue()
	}
	return value(sqrt((c/ratio - 1) * 2 / (gamma - 1)))
}

// FannoMachFromPressureRatio returns sqrt(2*c/(r*r*(1+sqrt(1+2*(gamma-1)*c/(r*r))))),
// c=(gamma+1)/2 and r=ratio (no unit). Errors: InvalidInputError (gamma finite > 1,
// then ratio finite >= 0); NoValueError (ratio zero or nonfinite result).
func FannoMachFromPressureRatio[T Float](gamma T, ratio T) (T, error) {
	if err := checkFannoInverse(gamma, ratio, "ratio"); err != nil {
		return 0, err
	}
	if ratio == 0 {
		return 0, fannoInverseNoValue()
	}
	c, squared := (gamma+1)*0.5, ratio*ratio
	return value(sqrt(2 * c / (squared * (1 + sqrt(1+2*(gamma-1)*c/squared)))))
}

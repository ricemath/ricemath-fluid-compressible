package fluidcompressible

import "math"

// PrandtlMeyerAngle returns sqrt(k) atan(sqrt((M²-1)/k))-atan(sqrt(M²-1)),
// k=(gamma+1)/(gamma-1), in radians, using a series near Mach 1.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or mach < 1, in order.
// NoValueError reports a nonfinite result.
func PrandtlMeyerAngle[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkAtLeastOne("mach", mach); err != nil {
		return 0, err
	}
	k := (gamma + 1) / (gamma - 1)
	x := sqrt((mach - 1) * (mach + 1))
	if x <= 0.5 {
		return value(prandtlMeyerSeries(k, x))
	}
	rootK := sqrt(k)
	return value(T(rootK*atan(x/rootK)) - atan(x))
}

func prandtlMeyerSeries[T Float](k, x T) T {
	invK := 1 / k
	kPower := invK
	xSquared := x * x
	xPower := xSquared * x
	sum := T(0)
	for n := 0; n < 80; n++ {
		term := T((1-kPower)*xPower) / T(2*n+3)
		sum += term
		if abs(term) <= epsilon[T]()*abs(sum) {
			break
		}
		kPower *= invK
		xPower = T(-xPower) * xSquared
	}
	return sum
}

// PrandtlMeyerMaxAngle returns pi/2*(sqrt((gamma+1)/(gamma-1))-1), in radians.
// InvalidInputError reports nonfinite gamma or gamma <= 1.
// NoValueError reports a nonfinite result.
func PrandtlMeyerMaxAngle[T Float](gamma T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	k := (gamma + 1) / (gamma - 1)
	return value(fromF64[T](math.Pi/2) * (sqrt(k) - 1))
}

// PrandtlMeyerMach solves nu(M)=nu, returning dimensionless Mach >= 1.
// nu is radians. InvalidInputError reports nonfinite inputs, gamma <= 1, or
// nu < 0, in argument order. NoValueError reports nu at or above the maximum
// or no finite root. NoConvergenceError reports a solver iteration limit.
func PrandtlMeyerMach[T Float](gamma T, nu T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkNonNegative("nu", nu); err != nil {
		return 0, err
	}
	maxAngle, err := PrandtlMeyerMaxAngle(gamma)
	if err != nil {
		return 0, err
	}
	if nu >= maxAngle {
		return 0, &NoValueError{Reason: "the angle is at or above the Prandtl-Meyer maximum"}
	}
	if nu == 0 {
		return value(T(1))
	}
	return finiteSolve(func(mach T) (T, error) { return PrandtlMeyerAngle(gamma, mach) }, T(1), T(2), growUp, nu)
}

// ExpansionFanMach solves nu(M_after)=nu(mach)+turn for dimensionless Mach.
// turn is radians. InvalidInputError reports nonfinite inputs, gamma <= 1,
// mach < 1, or turn < 0, in argument order. NoValueError reports an unattainable
// angle or nonfinite result. NoConvergenceError reports a solver iteration limit.
func ExpansionFanMach[T Float](gamma T, mach T, turn T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkAtLeastOne("mach", mach); err != nil {
		return 0, err
	}
	if err := checkNonNegative("turn", turn); err != nil {
		return 0, err
	}
	nu, err := PrandtlMeyerAngle(gamma, mach)
	if err != nil {
		return 0, err
	}
	return PrandtlMeyerMach(gamma, nu+turn)
}

// MachAngle returns asin(1/mach), in radians, using atan2 near Mach 1.
// InvalidInputError reports nonfinite mach or mach < 1.
// NoValueError reports a nonfinite result.
func MachAngle[T Float](mach T) (T, error) {
	if err := checkAtLeastOne("mach", mach); err != nil {
		return 0, err
	}
	if mach <= 2 {
		return value(atan2(T(1), sqrt((mach-1)*(mach+1))))
	}
	return value(asin(1 / mach))
}

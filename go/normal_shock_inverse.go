package fluidcompressible

func checkNormalShockInverse[T Float](gamma T, name string, v T) error {
	if err := checkGamma(gamma); err != nil {
		return err
	}
	return checkNonNegative(name, v)
}

// NormalShockMachFromPressureRatio returns sqrt(1+(gamma+1)/(2*gamma)*(ratio-1)) from p2/p1, dimensionless.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or ratio < 0, in argument order.
// NoValueError reports ratio < 1 or a nonfinite result.
func NormalShockMachFromPressureRatio[T Float](gamma T, ratio T) (T, error) {
	if err := checkNormalShockInverse(gamma, "ratio", ratio); err != nil {
		return 0, err
	}
	if ratio < 1 {
		return 0, &NoValueError{Reason: "a pressure ratio below 1 is not a normal shock"}
	}
	if ratio == 1 {
		return value(T(1))
	}
	x := 1 + T((gamma+1)/(2*gamma)*(ratio-1))
	return value(sqrt(x))
}

// NormalShockMachFromDensityRatio returns sqrt(2*ratio/(gamma+1-(gamma-1)*ratio)) from rho2/rho1, dimensionless.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or ratio < 0, in argument order.
// NoValueError reports ratio < 1, a ratio at or within rounding of the upper limit (gamma+1)/(gamma-1), or a nonfinite result.
func NormalShockMachFromDensityRatio[T Float](gamma T, ratio T) (T, error) {
	if err := checkNormalShockInverse(gamma, "ratio", ratio); err != nil {
		return 0, err
	}
	if ratio < 1 {
		return 0, &NoValueError{Reason: "a density ratio below 1 is not a normal shock"}
	}
	if ratio == 1 {
		return value(T(1))
	}
	gm1, gp1 := gamma-1, gamma+1
	denom := gp1 - T(gm1*ratio)
	if denom <= gp1*epsilon[T]() {
		return 0, &NoValueError{Reason: "a density ratio at or above (gamma + 1) / (gamma - 1) is not a normal shock"}
	}
	return value(sqrt(2 * ratio / denom))
}

// NormalShockMachFromTemperatureRatio returns sqrt((nb+sqrt(nb^2+16*gamma*(gamma-1)^2))/(4*gamma*(gamma-1))),
// where nb = 2*(gamma-1)^2+(ratio-1)*(gamma+1)^2, from T2/T1 (dimensionless).
// InvalidInputError reports nonfinite inputs, gamma <= 1, or ratio < 0, in argument order.
// NoValueError reports ratio < 1 or a nonfinite result.
func NormalShockMachFromTemperatureRatio[T Float](gamma T, ratio T) (T, error) {
	if err := checkNormalShockInverse(gamma, "ratio", ratio); err != nil {
		return 0, err
	}
	if ratio < 1 {
		return 0, &NoValueError{Reason: "a temperature ratio below 1 is not a normal shock"}
	}
	if ratio == 1 {
		return value(T(1))
	}
	gm1, gp1 := gamma-1, gamma+1
	nb := T(2*(gm1*gm1)) + T((ratio-1)*(gp1*gp1))
	disc := T(nb*nb) + T(16*gamma*(gm1*gm1))
	x := (nb + sqrt(disc)) / (4 * gamma * gm1)
	return value(sqrt(x))
}

// NormalShockMachFromDownstreamMach returns sqrt((2+(gamma-1)*mach2^2)/(2*gamma*mach2^2-(gamma-1))), dimensionless.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or mach2 < 0, in argument order.
// NoValueError reports mach2 outside (sqrt((gamma-1)/(2*gamma)),1] or a nonfinite result.
func NormalShockMachFromDownstreamMach[T Float](gamma T, mach2 T) (T, error) {
	if err := checkNormalShockInverse(gamma, "mach2", mach2); err != nil {
		return 0, err
	}
	gm1 := gamma - 1
	if mach2 > 1 || mach2*mach2 <= gm1/(2*gamma) {
		return 0, &NoValueError{Reason: "downstream Mach above 1 or at or below its lower limit is not a normal shock"}
	}
	if mach2 == 1 {
		return value(T(1))
	}
	m2 := mach2 * mach2
	numer := 2 + T(gm1*m2)
	denom := T(2*gamma*m2) - gm1
	return value(sqrt(numer / denom))
}

// NormalShockMachFromTotalPressureRatio solves p02/p01 = ratio for upstream Mach (dimensionless).
// The relation is (rho2/rho1)^(gamma/(gamma-1))/(p2/p1)^(1/(gamma-1)).
// InvalidInputError reports nonfinite inputs, gamma <= 1, or ratio < 0, in argument order.
// NoValueError reports ratio outside (0,1], no finite root, or a nonfinite result.
// NoConvergenceError reports the solver step limit.
func NormalShockMachFromTotalPressureRatio[T Float](gamma T, ratio T) (T, error) {
	if err := checkNormalShockInverse(gamma, "ratio", ratio); err != nil {
		return 0, err
	}
	if ratio == 0 || ratio > 1 {
		return 0, &NoValueError{Reason: "a total pressure ratio of 0 or above 1 is not a normal shock"}
	}
	if ratio == 1 {
		return value(T(1))
	}
	return finiteSolve(func(m T) (T, error) { return NormalShockTotalPressureRatio(gamma, m) }, T(1), T(2), growUp, ratio)
}

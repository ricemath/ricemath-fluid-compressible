package fluidcompressible

func checkNormalShock[T Float](gamma, mach T) error {
	if err := checkGamma(gamma); err != nil {
		return err
	}
	return checkAtLeastOne("mach", mach)
}

// NormalShockMach returns M2 = sqrt((2/M^2+gamma-1)/(2*gamma-(gamma-1)/M^2)), dimensionless.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or mach < 1, in argument order.
// NoValueError reports a nonfinite result.
func NormalShockMach[T Float](gamma T, mach T) (T, error) {
	if err := checkNormalShock(gamma, mach); err != nil {
		return 0, err
	}
	gm1 := gamma - 1
	r := 1 / (mach * mach)
	return value(sqrt((T(2*r) + gm1) / (T(2*gamma) - T(gm1*r))))
}

// NormalShockPressureRatio returns p2/p1 = 1+2*gamma/(gamma+1)*(M-1)*(M+1), dimensionless.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or mach < 1, in argument order.
// NoValueError reports a nonfinite result, including overflow.
func NormalShockPressureRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkNormalShock(gamma, mach); err != nil {
		return 0, err
	}
	w := (mach - 1) * (mach + 1)
	return value(1 + T(2*gamma/(gamma+1)*w))
}

// NormalShockDensityRatio returns rho2/rho1 = (gamma+1)/(gamma-1+2/M^2), dimensionless.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or mach < 1, in argument order.
// NoValueError reports a nonfinite result.
func NormalShockDensityRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkNormalShock(gamma, mach); err != nil {
		return 0, err
	}
	r := 1 / (mach * mach)
	return value((gamma + 1) / ((gamma - 1) + T(2*r)))
}

// NormalShockTemperatureRatio returns T2/T1 = (p2/p1)/(rho2/rho1), dimensionless.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or mach < 1, in argument order.
// NoValueError reports a nonfinite result, including overflow.
func NormalShockTemperatureRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkNormalShock(gamma, mach); err != nil {
		return 0, err
	}
	gm1, gp1 := gamma-1, gamma+1
	r := 1 / (mach * mach)
	a := T(2*gamma*mach) - gm1/mach
	b := (gm1 + T(2*r)) / (gp1 * gp1)
	return value((a * b) * mach)
}

// NormalShockTotalPressureRatio returns p02/p01 = (rho2/rho1)^(gamma/(gamma-1))/(p2/p1)^(1/(gamma-1)), dimensionless.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or mach < 1, in argument order.
// NoValueError reports a nonfinite result; underflow returns zero.
func NormalShockTotalPressureRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkNormalShock(gamma, mach); err != nil {
		return 0, err
	}
	gm1 := gamma - 1
	w := (mach - 1) * (mach + 1)
	r := 1 / (mach * mach)
	var av T
	if mach < fromF64[T](1e6) {
		av = 2 * w / (2 + T(gm1*mach*mach))
	} else {
		av = 2 * (1 - r) / (T(2*r) + gm1)
	}
	if gm1 < fromF64[T](0.01) && mach < fromF64[T](1e6) {
		// Combining the logarithms before dividing avoids cancellation near gamma = 1.
		gp1 := gamma + 1
		q := 2 * w * (gamma + r) / (gp1 * gp1)
		return value(exp(ln1p(av) - ln1p(gm1*q)/gm1))
	}
	bv := 2 * gamma * w / (gamma + 1)
	return value(exp(T(gamma/gm1*ln1p(av)) - ln1p(bv)/gm1))
}

// NormalShockPitotRatio returns p02/p1 = (p2/p1)*(1+(gamma-1)*M2^2/2)^(gamma/(gamma-1)), dimensionless.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or mach < 1, in argument order.
// NoValueError reports a nonfinite result, including overflow.
func NormalShockPitotRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkNormalShock(gamma, mach); err != nil {
		return 0, err
	}
	gm1 := gamma - 1
	r := 1 / (mach * mach)
	qq := (gm1 + T(2*r)) / (T(4*gamma) - T(2*gm1*r))
	f := (T(2*gamma*mach*mach) - gm1) / (gamma + 1)
	return value(exp(gamma/gm1*ln1p(gm1*qq)) * f)
}

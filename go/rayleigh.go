package fluidcompressible

// RayleighPressureRatio returns p/p* = (gamma+1)/(1+gamma*mach^2) (no unit).
// Errors: InvalidInputError for gamma not finite or <=1, then mach not finite or <0;
// NoValueError for a nonfinite result.
func RayleighPressureRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mach", mach); err != nil {
		return 0, err
	}
	return value((gamma + 1) / (1 + T(gamma*mach*mach)))
}

// RayleighTemperatureRatio returns T/T* = ((gamma+1)/(1/mach+gamma*mach))^2 (no unit).
// It is zero at Mach zero and maximal at 1/sqrt(gamma).
// Errors: InvalidInputError for gamma not finite or <=1, then mach not finite or <0;
// NoValueError for a nonfinite result.
func RayleighTemperatureRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mach", mach); err != nil {
		return 0, err
	}
	t := (gamma + 1) / (1/mach + T(gamma*mach))
	return value(t * t)
}

// RayleighDensityRatio returns rho/rho* = (1/mach^2+gamma)/(gamma+1) (no unit).
// Errors: InvalidInputError for gamma not finite or <=1, then mach not finite or <=0;
// NoValueError for a nonfinite result.
func RayleighDensityRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkPositive("mach", mach); err != nil {
		return 0, err
	}
	r := 1 / (mach * mach)
	return value((r + gamma) / (gamma + 1))
}

// RayleighVelocityRatio returns V/V* = (gamma+1)/(1/mach^2+gamma) (no unit).
// It is zero at Mach zero. Errors: InvalidInputError for gamma not finite or <=1,
// then mach not finite or <0; NoValueError for a nonfinite result.
func RayleighVelocityRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mach", mach); err != nil {
		return 0, err
	}
	r := 1 / (mach * mach)
	return value((gamma + 1) / (r + gamma))
}

// RayleighTotalTemperatureRatio returns T0/T0* = 2*(gamma+1)*mach^2*
// (1+(gamma-1)*mach^2/2)/(1+gamma*mach^2)^2 (no unit).
// An inverse-square form avoids overflow above Mach one.
// Errors: InvalidInputError for gamma not finite or <=1, then mach not finite or <0;
// NoValueError for a nonfinite result.
func RayleighTotalTemperatureRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mach", mach); err != nil {
		return 0, err
	}
	if mach <= 1 {
		d := 1 + T(gamma*mach*mach)
		q := halfGammaMinusOneMachSquared(gamma, mach)
		return value(2 * (gamma + 1) * mach * mach * (1 + q) / (d * d))
	}
	r := 1 / (mach * mach)
	h := (gamma - 1) * 0.5
	return value(2 * (gamma + 1) * (r + h) / ((r + gamma) * (r + gamma)))
}

// RayleighTotalPressureRatio returns p0/p0* = exp(x+log(p)), p=p/p*,
// x=gamma/(gamma-1)*log1p((gamma-1)*(mach-1)*(mach+1)/(gamma+1)) (no unit).
// Errors: InvalidInputError for gamma not finite or <=1, then mach not finite or <0;
// NoValueError for a nonfinite result.
func RayleighTotalPressureRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mach", mach); err != nil {
		return 0, err
	}
	w := (mach - 1) * (mach + 1)
	p := (gamma + 1) / (1 + T(gamma*mach*mach))
	x := gamma / (gamma - 1) * ln1p((gamma-1)*w/(gamma+1))
	return value(exp(x + ln(p)))
}

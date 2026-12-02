package fluidcompressible

func halfGammaMinusOneMachSquared[T Float](gamma, mach T) T {
	return (gamma - 1) * mach * mach * fromF64[T](0.5)
}

func checkIsentropic[T Float](gamma, mach T, positive bool) error {
	if err := checkGamma(gamma); err != nil {
		return err
	}
	if positive {
		return checkPositive("mach", mach)
	}
	return checkNonNegative("mach", mach)
}

// IsentropicTemperatureRatio returns T0/T = 1 + (gamma-1)*mach^2/2 (no unit).
// InvalidInputError checks gamma finite > 1, then mach finite >= 0;
// NoValueError reports a nonfinite result.
func IsentropicTemperatureRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkIsentropic(gamma, mach, false); err != nil {
		return 0, err
	}
	return value(1 + halfGammaMinusOneMachSquared(gamma, mach))
}

// IsentropicPressureRatio returns p0/p = exp(gamma/(gamma-1)*log1p(q)),
// q = (gamma-1)*mach^2/2 (no unit). InvalidInputError checks gamma finite > 1,
// then mach finite >= 0; NoValueError reports a nonfinite result.
func IsentropicPressureRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkIsentropic(gamma, mach, false); err != nil {
		return 0, err
	}
	q := halfGammaMinusOneMachSquared(gamma, mach)
	return value(exp(gamma / (gamma - 1) * ln_1p(q)))
}

// IsentropicDensityRatio returns rho0/rho = exp(log1p(q)/(gamma-1)),
// q = (gamma-1)*mach^2/2 (no unit). InvalidInputError checks gamma finite > 1,
// then mach finite >= 0; NoValueError reports a nonfinite result.
func IsentropicDensityRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkIsentropic(gamma, mach, false); err != nil {
		return 0, err
	}
	q := halfGammaMinusOneMachSquared(gamma, mach)
	return value(exp(ln_1p(q) / (gamma - 1)))
}

// IsentropicAreaRatio returns A/A* = exp(e*log1p(d)-log(mach)), with
// d=(gamma-1)*(mach-1)*(mach+1)/(gamma+1), e=(gamma+1)/(2*(gamma-1)) (no unit).
// InvalidInputError checks gamma finite > 1, then mach finite > 0;
// NoValueError reports a nonfinite result.
func IsentropicAreaRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkIsentropic(gamma, mach, true); err != nil {
		return 0, err
	}
	gm1, gp1 := gamma-1, gamma+1
	d := gm1 * ((mach - 1) * (mach + 1)) / gp1
	e := gp1 / (gm1 * 2)
	return value(exp(T(e*ln_1p(d)) - ln(mach)))
}

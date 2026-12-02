package fluidcompressible

func halfGammaMinusOneMachSquared[T Float](gamma, mach T) T {
	return (gamma - 1) * mach * mach * fromF64[T](0.5)
}

func isentropic[T Float](g, m T, positive bool, f func(T, T) T) (T, error) {
	if err := checkGamma(g); err != nil {
		return 0, err
	}
	check := checkNonNegative[T]
	if positive {
		check = checkPositive[T]
	}
	if err := check("mach", m); err != nil {
		return 0, err
	}
	return value(f(g, m))
}

// IsentropicTemperatureRatio returns T0/T = 1 + (gamma-1)*mach^2/2 (no unit).
// Errors: InvalidInputError (gamma finite > 1, then mach finite >= 0); NoValueError (nonfinite result).
func IsentropicTemperatureRatio[T Float](gamma T, mach T) (T, error) {
	return isentropic(gamma, mach, false, func(g, m T) T { return 1 + halfGammaMinusOneMachSquared(g, m) })
}

// IsentropicPressureRatio returns p0/p = exp(gamma/(gamma-1)*log1p(q)),
// q = (gamma-1)*mach^2/2 (no unit). InvalidInputError checks gamma finite > 1,
// then mach finite >= 0; NoValueError reports a nonfinite result.
func IsentropicPressureRatio[T Float](gamma T, mach T) (T, error) {
	return isentropic(gamma, mach, false, func(g, m T) T { return exp(g / (g - 1) * ln_1p(halfGammaMinusOneMachSquared(g, m))) })
}

// IsentropicDensityRatio returns rho0/rho = exp(log1p(q)/(gamma-1)),
// q = (gamma-1)*mach^2/2 (no unit). InvalidInputError checks gamma finite > 1,
// then mach finite >= 0; NoValueError reports a nonfinite result.
func IsentropicDensityRatio[T Float](gamma T, mach T) (T, error) {
	return isentropic(gamma, mach, false, func(g, m T) T { return exp(ln_1p(halfGammaMinusOneMachSquared(g, m)) / (g - 1)) })
}

// IsentropicAreaRatio returns A/A* = exp(e*log1p(d)-log(mach)), with
// d=(gamma-1)*(mach-1)*(mach+1)/(gamma+1), e=(gamma+1)/(2*(gamma-1)) (no unit).
// InvalidInputError checks gamma finite > 1, then mach finite > 0;
// NoValueError reports a nonfinite result.
func IsentropicAreaRatio[T Float](gamma T, mach T) (T, error) {
	return isentropic(gamma, mach, true, func(g, m T) T {
		gm1, gp1 := g-1, g+1
		d, e := gm1*((m-1)*(m+1))/gp1, gp1/(gm1*2)
		return exp(T(e*ln_1p(d)) - ln(m))
	})
}

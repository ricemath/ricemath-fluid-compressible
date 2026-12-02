package fluidcompressible

// FannoTemperatureRatio returns T/T* = (gamma+1)/(2+(gamma-1)*mach^2)
// (no unit). Errors: InvalidInputError for nonfinite gamma or gamma <= 1, then
// nonfinite mach or mach < 0; NoValueError for a nonfinite result.
func FannoTemperatureRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mach", mach); err != nil {
		return 0, err
	}
	c := (gamma + 1) * fromF64[T](0.5)
	q := halfGammaMinusOneMachSquared(gamma, mach)
	return value(c / (1 + q))
}

// FannoPressureRatio returns p/p* = sqrt((gamma+1)/(2+(gamma-1)*mach^2))/mach
// (no unit). Errors: InvalidInputError for nonfinite gamma or gamma <= 1, then
// nonfinite mach or mach <= 0; NoValueError for a nonfinite result.
func FannoPressureRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkPositive("mach", mach); err != nil {
		return 0, err
	}
	c := (gamma + 1) * fromF64[T](0.5)
	q := halfGammaMinusOneMachSquared(gamma, mach)
	return value(sqrt(c/(1+q)) / mach)
}

// FannoDensityRatio returns rho/rho* = sqrt((1/mach^2+(gamma-1)/2)/((gamma+1)/2))
// (no unit). Errors: InvalidInputError for nonfinite gamma or gamma <= 1, then
// nonfinite mach or mach <= 0; NoValueError for a nonfinite result.
func FannoDensityRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkPositive("mach", mach); err != nil {
		return 0, err
	}
	c := (gamma + 1) * fromF64[T](0.5)
	h := (gamma - 1) * fromF64[T](0.5)
	r := 1 / (mach * mach)
	return value(sqrt((r + h) / c))
}

// FannoVelocityRatio returns V/V* = sqrt(((gamma+1)/2)/(1/mach^2+(gamma-1)/2))
// (no unit), zero at Mach zero. Errors: InvalidInputError for nonfinite
// gamma or gamma <= 1, then nonfinite mach or mach < 0; NoValueError for a nonfinite result.
func FannoVelocityRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mach", mach); err != nil {
		return 0, err
	}
	c := (gamma + 1) * fromF64[T](0.5)
	h := (gamma - 1) * fromF64[T](0.5)
	r := 1 / (mach * mach)
	return value(sqrt(c / (r + h)))
}

// FannoTotalPressureRatio returns p0/p0* = ((2+(gamma-1)*mach^2)/(gamma+1))^e/mach,
// e=(gamma+1)/(2*(gamma-1)) (no unit), through IsentropicAreaRatio.
// Errors: InvalidInputError for nonfinite gamma or gamma <= 1, then nonfinite mach or mach <= 0;
// NoValueError for a nonfinite result.
func FannoTotalPressureRatio[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkPositive("mach", mach); err != nil {
		return 0, err
	}
	r, err := IsentropicAreaRatio(gamma, mach)
	if err != nil {
		return 0, err
	}
	return value(r)
}

// fannoLogRemainder evaluates log(1+u)-u without cancellation for |u| <= 1/4.
func fannoLogRemainder[T Float](u T) T {
	power := -u * u
	sum := power * fromF64[T](0.5)
	for n := 3; n <= 80; n++ {
		power = -power * u
		term := power / T(n)
		sum += term
		if abs(term) <= epsilon[T]()*abs(sum) {
			break
		}
	}
	return sum
}

// FannoFrictionParameter returns 4*f*L*/D = (1-mach^2)/(gamma*mach^2)
// + (gamma+1)/(2*gamma)*log((gamma+1)*mach^2/(2+(gamma-1)*mach^2))
// (no unit), where f is the Fanning friction factor. A series avoids cancellation
// near Mach one. Errors: InvalidInputError for nonfinite gamma or gamma <= 1, then
// nonfinite mach or mach <= 0; NoValueError for a nonfinite result.
func FannoFrictionParameter[T Float](gamma T, mach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkPositive("mach", mach); err != nil {
		return 0, err
	}
	c := (gamma + 1) * fromF64[T](0.5)
	h := (gamma - 1) * fromF64[T](0.5)
	r := 1 / (mach * mach)
	var u, wr T
	if mach <= 1e4 {
		q := halfGammaMinusOneMachSquared(gamma, mach)
		w := (mach - 1) * (mach + 1)
		u, wr = w/(1+q), w/(mach*mach)
	} else {
		u, wr = (1-r)/(r+h), 1-r
	}
	var result T
	if abs(u) <= fromF64[T](0.25) {
		result = T((gamma+1)/(2*gamma)*fannoLogRemainder(u)) + u*wr/gamma
	} else {
		result = (T((gamma+1)*(ln(c)-ln(r+h))) - u*((gamma-1)+T(2*r))) / (2 * gamma)
	}
	return value(result)
}

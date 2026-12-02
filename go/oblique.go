package fluidcompressible

// deflectionOf evaluates the theta-beta-M relation without domain checks.
func deflectionOf[T Float](gamma, mach, beta T) T {
	s, c := sin(beta), cos(beta)
	mn := mach * s
	x := mach * mach
	angular := gamma + T((c-s)*(c+s))
	return atan2(T(2*c)*((mn-1)*(mn+1)), s*(T(x*angular)+2))
}

func checkShock[T Float](gamma, mach, beta T) error {
	if err := checkGamma(gamma); err != nil {
		return err
	}
	if err := checkAtLeastOne("mach", mach); err != nil {
		return err
	}
	if err := checkWaveAngle(beta); err != nil {
		return err
	}
	if mach*sin(beta) < 1 {
		return &NoValueError{Reason: "wave angle is below the Mach angle"}
	}
	return nil
}

// ObliqueShockDeflection returns atan2(2 cos(beta)(M² sin²(beta)-1),
// sin(beta)(M²(gamma+cos(2 beta))+2)), in radians. InvalidInputError identifies
// gamma <= 1, mach < 1, beta outside (0, pi/2], or nonfinite inputs, in argument
// order. NoValueError reports a wave below the Mach angle or a nonfinite result.
func ObliqueShockDeflection[T Float](gamma T, mach T, beta T) (T, error) {
	if err := checkShock(gamma, mach, beta); err != nil {
		return 0, err
	}
	return value(deflectionOf(gamma, mach, beta))
}

// ObliqueShockDownstreamMach returns sqrt((2 rn+gamma-1)/(2 gamma-(gamma-1)rn))
// /sin(beta-theta), with rn=1/(mach sin(beta))², dimensionless. beta is radians.
// InvalidInputError identifies invalid gamma, mach, or beta in argument order.
// NoValueError reports a wave below the Mach angle or a nonfinite result.
func ObliqueShockDownstreamMach[T Float](gamma T, mach T, beta T) (T, error) {
	if err := checkShock(gamma, mach, beta); err != nil {
		return 0, err
	}
	s, c := sin(beta), cos(beta)
	mn := mach * s
	rn := 1 / T(mn*mn)
	gm1 := gamma - 1
	delta := atan2(s*(gm1+T(2*rn)), c*(gamma+1))
	return value(sqrt((T(2*rn)+gm1)/(T(2*gamma)-T(gm1*rn))) / sin(delta))
}

// criticalPoint returns the wave angle and deflection using a rationalized
// cos²(beta), preserving the sonic limit without cancellation.
func criticalPoint[T Float](gamma, mach T, sonic bool) (T, T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, 0, err
	}
	if err := checkAtLeastOne("mach", mach); err != nil {
		return 0, 0, err
	}
	x := mach * mach
	w := (mach - 1) * (mach + 1)
	gm1, gp1 := gamma-1, gamma+1
	var root, a T
	if sonic {
		inner := T(gp1*x) - T(2*(3-gamma))
		root = sqrt(gp1 * (T(inner*x) + gamma + 9))
		a = T((T(3*gamma)-1)*x) + (3 - gamma)
	} else {
		inner := T(gp1*x) + T(8*gm1)
		root = sqrt(gp1 * (T(inner*x) + 16))
		a = T((T(3*gamma)-1)*x) + 4
	}
	frac := 2 * (T(gm1*x) + 2) / (a + root)
	om := T(w*frac) / x
	s2 := 1 - om
	beta := atan2(sqrt(s2), sqrt(om))
	ms1 := w * (1 - frac)
	theta := atan2(T(2*sqrt(om))*ms1, sqrt(s2)*(T(x*(gm1+T(2*om)))+2))
	return beta, theta, nil
}

func criticalValue[T Float](gamma, mach T, sonic, wave bool) (T, error) {
	beta, theta, err := criticalPoint(gamma, mach, sonic)
	if err != nil {
		return 0, err
	}
	return value(choose(wave, beta, theta))
}

// ObliqueShockMaxDeflection returns theta at d(theta)/d(beta)=0, in radians.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or mach < 1, in order.
// NoValueError reports a nonfinite result, including intermediate overflow.
func ObliqueShockMaxDeflection[T Float](gamma T, mach T) (T, error) {
	return criticalValue(gamma, mach, false, false)
}

// ObliqueShockMaxDeflectionWaveAngle returns beta at d(theta)/d(beta)=0, in radians.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or mach < 1, in order.
// NoValueError reports a nonfinite result, including intermediate overflow.
func ObliqueShockMaxDeflectionWaveAngle[T Float](gamma T, mach T) (T, error) {
	return criticalValue(gamma, mach, false, true)
}

// ObliqueShockSonicWaveAngle returns beta where downstream Mach equals 1, in radians.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or mach < 1, in order.
// NoValueError reports a nonfinite result, including intermediate overflow.
func ObliqueShockSonicWaveAngle[T Float](gamma T, mach T) (T, error) {
	return criticalValue(gamma, mach, true, true)
}

// ObliqueShockSonicDeflection returns theta where downstream Mach equals 1, in radians.
// InvalidInputError reports nonfinite inputs, gamma <= 1, or mach < 1, in order.
// NoValueError reports a nonfinite result, including intermediate overflow.
func ObliqueShockSonicDeflection[T Float](gamma T, mach T) (T, error) {
	return criticalValue(gamma, mach, true, false)
}

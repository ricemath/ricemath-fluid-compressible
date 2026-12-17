package fluidcompressible

import "errors"

// ShockPolarVelocity returns the velocity behind an oblique shock with wave angle beta (radians) as (u, v), divided by the free-stream speed; u is along the free stream and v is normal to it. InvalidInputError identifies invalid gamma, mach or beta in order. NoValueError reports beta below the Mach angle or a nonfinite result.
func ShockPolarVelocity[T Float](gamma, mach, beta T) (u, v T, err error) {
	_, errDeflection := ObliqueShockDeflection(gamma, mach, beta)
	s, c := sin(beta), cos(beta)
	rho, errDensity := NormalShockDensityRatio(gamma, fmax(T(mach*s), 1))
	err = errors.Join(errDeflection, errDensity)
	if err != nil {
		return 0, 0, err
	}
	loss := 1 - 1/rho
	u, errU := value(1 - T(T(loss*s)*s))
	v, errV := value(T(loss*s) * c)
	return u, v, errors.Join(errU, errV)
}

// ShockPolarPressure returns the deflection (radians) and the static pressure ratio p2/p1 behind an oblique shock with wave angle beta (radians).
// InvalidInputError identifies invalid gamma, mach or beta in order. NoValueError reports beta below the Mach angle or a nonfinite result.
func ShockPolarPressure[T Float](gamma, mach, beta T) (theta, p T, err error) {
	theta, err = ObliqueShockDeflection(gamma, mach, beta)
	if err != nil {
		return 0, 0, err
	}
	p, err = NormalShockPressureRatio(gamma, fmax(T(mach*sin(beta)), 1))
	return theta, p, err
}

// RegularReflection is the state of a regular reflection. Region 1 is upstream, region 2 lies between the two shocks and region 3 is behind the reflected shock.
type RegularReflection[T Float] struct {
	Deflection, IntermediateMach, ReflectedWaveAngle, WallAngle, DownstreamMach, PressureRatio T
}

// ObliqueShockRegularReflection returns the regular reflection of an oblique shock with wave angle incidentBeta (radians) from a wall parallel to the free stream; branch selects the reflected shock. InvalidInputError identifies invalid gamma, mach or incidentBeta (reported as beta). NoValueError reports a subsonic region 2, no regular reflection, or a nonfinite result.
func ObliqueShockRegularReflection[T Float](gamma, mach, incidentBeta T, branch ShockBranch) (RegularReflection[T], error) {
	deflection, errDeflection := ObliqueShockDeflection(gamma, mach, incidentBeta)
	mach2, errMach2 := ObliqueShockDownstreamMach(gamma, mach, incidentBeta)
	err := errors.Join(errDeflection, errMach2)
	if err != nil {
		return RegularReflection[T]{}, err
	}
	if mach2 < 1 {
		return RegularReflection[T]{}, &NoValueError{Reason: "the flow behind the incident shock is subsonic"}
	}
	beta2, errBeta2 := ObliqueShockWaveAngle(gamma, mach2, fmax(deflection, 0), branch)
	first, errFirst := NormalShockPressureRatio(gamma, fmax(T(mach*sin(incidentBeta)), 1))
	second, errSecond := NormalShockPressureRatio(gamma, fmax(T(mach2*sin(beta2)), 1))
	mach3, errMach3 := ObliqueShockDownstreamMach(gamma, mach2, beta2)
	err = errors.Join(errBeta2, errFirst, errSecond, errMach3)
	if err != nil {
		return RegularReflection[T]{}, err
	}
	p, err := value(first * second)
	return RegularReflection[T]{deflection, mach2, beta2, beta2 - deflection, mach3, p}, err
}

// EndWallReflectedShockPressureRatio returns p5/p2 across a normal shock that reflects from a closed end, with r=p2/p1 of the incident shock:
// ((3 gamma-1) r-(gamma-1))/((gamma-1) r+gamma+1). incidentMach >= 1 is the Mach number of the incident shock. InvalidInputError identifies invalid gamma or incidentMach (reported as mach) in order. NoValueError reports a nonfinite result.
func EndWallReflectedShockPressureRatio[T Float](gamma, incidentMach T) (T, error) {
	r, err := NormalShockPressureRatio(gamma, incidentMach)
	if err != nil {
		return 0, err
	}
	gm1 := gamma - 1
	return value((T(T(3*gamma-1)*r) - gm1) / (T(gm1*r) + gamma + 1))
}

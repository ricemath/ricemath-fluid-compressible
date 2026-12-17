package fluidcompressible

// ShockPolarVelocity returns the velocity behind an oblique shock with wave angle beta (radians) as (u, v), divided by the free-stream speed; u is along
// the free stream and v is normal to it. InvalidInputError identifies invalid gamma, mach or beta in order. NoValueError reports beta below the Mach
// angle or a nonfinite result.
func ShockPolarVelocity[T Float](gamma, mach, beta T) (T, T, error) {
	if _, err := ObliqueShockDeflection(gamma, mach, beta); err != nil {
		return 0, 0, err
	}
	s, c := sin(beta), cos(beta)
	rho, err := NormalShockDensityRatio(gamma, fmax(T(mach*s), 1))
	if err != nil {
		return 0, 0, err
	}
	loss := 1 - 1/rho
	u, err := value(1 - T(T(loss*s)*s))
	if err != nil {
		return 0, 0, err
	}
	v, err := value(T(loss*s) * c)
	if err != nil {
		return 0, 0, err
	}
	return u, v, nil
}

// ShockPolarPressure returns the deflection (radians) and the static pressure ratio p2/p1 behind an oblique shock with wave angle beta (radians).
// InvalidInputError identifies invalid gamma, mach or beta in order. NoValueError reports beta below the Mach angle or a nonfinite result.
func ShockPolarPressure[T Float](gamma, mach, beta T) (T, T, error) {
	theta, err := ObliqueShockDeflection(gamma, mach, beta)
	if err != nil {
		return 0, 0, err
	}
	p, err := NormalShockPressureRatio(gamma, fmax(T(mach*sin(beta)), 1))
	if err != nil {
		return 0, 0, err
	}
	return theta, p, nil
}

// RegularReflection is the state of a regular reflection. Region 1 is upstream, region 2 lies between the two shocks and region 3 is behind the reflected
// shock.
type RegularReflection[T Float] struct {
	// Deflection is the flow deflection at each of the two shocks, in radians.
	Deflection T
	// IntermediateMach is the Mach number in region 2.
	IntermediateMach T
	// ReflectedWaveAngle is the wave angle of the reflected shock relative to the flow of region 2, in radians.
	ReflectedWaveAngle T
	// WallAngle is the angle between the reflected shock and the wall, in radians.
	WallAngle T
	// DownstreamMach is the Mach number in region 3.
	DownstreamMach T
	// PressureRatio is p3/p1.
	PressureRatio T
}

// ObliqueShockRegularReflection returns the regular reflection of an oblique shock with wave angle incidentBeta (radians) from a wall parallel to the
// free stream; branch selects the reflected shock. InvalidInputError identifies invalid gamma, mach or incidentBeta (reported as beta). NoValueError
// reports a subsonic region 2, no regular reflection, or a nonfinite result.
func ObliqueShockRegularReflection[T Float](gamma, mach, incidentBeta T, branch ShockBranch) (RegularReflection[T], error) {
	none := RegularReflection[T]{}
	deflection, err := ObliqueShockDeflection(gamma, mach, incidentBeta)
	if err != nil {
		return none, err
	}
	mach2, err := ObliqueShockDownstreamMach(gamma, mach, incidentBeta)
	if err != nil {
		return none, err
	}
	if mach2 < 1 {
		return none, &NoValueError{Reason: "the flow behind the incident shock is subsonic"}
	}
	beta2, err := ObliqueShockWaveAngle(gamma, mach2, fmax(deflection, 0), branch)
	if err != nil {
		return none, err
	}
	first, err := NormalShockPressureRatio(gamma, fmax(T(mach*sin(incidentBeta)), 1))
	if err != nil {
		return none, err
	}
	second, err := NormalShockPressureRatio(gamma, fmax(T(mach2*sin(beta2)), 1))
	if err != nil {
		return none, err
	}
	mach3, err := ObliqueShockDownstreamMach(gamma, mach2, beta2)
	if err != nil {
		return none, err
	}
	p, err := value(first * second)
	if err != nil {
		return none, err
	}
	return RegularReflection[T]{deflection, mach2, beta2, beta2 - deflection, mach3, p}, nil
}

// EndWallReflectedShockPressureRatio returns p5/p2 across a normal shock that reflects from a closed end, with r=p2/p1 of the incident shock:
// ((3 gamma-1) r-(gamma-1))/((gamma-1) r+gamma+1). incidentMach >= 1 is the Mach number of the incident shock. InvalidInputError identifies invalid
// gamma or incidentMach (reported as mach) in order. NoValueError reports a nonfinite result.
func EndWallReflectedShockPressureRatio[T Float](gamma, incidentMach T) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkAtLeastOne("mach", incidentMach); err != nil {
		return 0, err
	}
	r, err := NormalShockPressureRatio(gamma, incidentMach)
	if err != nil {
		return 0, err
	}
	gm1 := gamma - 1
	return value((T(T(3*gamma-1)*r) - gm1) / (T(gm1*r) + gamma + 1))
}

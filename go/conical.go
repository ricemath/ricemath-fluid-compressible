package fluidcompressible

import "math"

// ConeFlow is the flow of a cone with an attached conical shock.
type ConeFlow[T Float] struct {
	// ConeAngle is the half angle of the cone, in radians.
	ConeAngle T
	// SurfaceMach is the Mach number on the cone surface.
	SurfaceMach T
	// SurfacePressureRatio is the cone surface static pressure divided by the free-stream static pressure.
	SurfacePressureRatio T
}

func mantissaDigits[T Float]() int { return choose(is32[T](), 24, 53) }

func coneSlope[T Float](a, theta, vr, vt T) (T, T) {
	c := a * (1 - T(vr*vr) - T(vt*vt))
	cot := cos(theta) / sin(theta)
	return vt, (T(T(vt*vt)*vr) - c*(T(2*vr)+T(vt*cot))) / (c - T(vt*vt))
}

// coneStep is one Runge-Kutta step from theta to theta-h.
func coneStep[T Float](a, theta, vr, vt, h T) (T, T) {
	d := -h
	mid := theta + T(0.5*d)
	k10, k11 := coneSlope(a, theta, vr, vt)
	k20, k21 := coneSlope(a, mid, vr+T(0.5*d*k10), vt+T(0.5*d*k11))
	k30, k31 := coneSlope(a, mid, vr+T(0.5*d*k20), vt+T(0.5*d*k21))
	k40, k41 := coneSlope(a, theta+d, vr+T(d*k30), vt+T(d*k31))
	sixth := d / 6
	return vr + T(sixth*(k10+T(2*(k20+k30))+k40)), vt + T(sixth*(k11+T(2*(k21+k31))+k41))
}

// coneMarch returns (cone angle, surface Mach, Mach behind the shock) and found=false when no surface exists.
func coneMarch[T Float](gamma, mach, beta T) (angle, surface, behind T, found bool, err error) {
	deflection, err := ObliqueShockDeflection(gamma, mach, beta)
	if err != nil {
		return 0, 0, 0, false, err
	}
	behind, err = ObliqueShockDownstreamMach(gamma, mach, beta)
	if err != nil {
		return 0, 0, 0, false, err
	}
	a := 0.5 * (gamma - 1)
	speed := sqrt(1 / (1 + 1/T(a*behind*behind)))
	steps := choose(is32[T](), 500, 4000)
	h := beta / T(steps)
	theta := beta
	vr := speed * cos(beta-deflection)
	vt := -speed * sin(beta-deflection)
	if vt >= 0 {
		return 0, 0, behind, false, nil
	}
	for i := 1; i < steps; i++ {
		nr, nt := coneStep(a, theta, vr, vt, h)
		if nt >= 0 {
			low, high := T(0), h
			for j := 0; j < mantissaDigits[T](); j++ {
				mid := 0.5 * (low + high)
				if _, t := coneStep(a, theta, vr, vt, mid); t < 0 {
					low = mid
				} else {
					high = mid
				}
			}
			s, _ := coneStep(a, theta, vr, vt, high)
			sq := s * s
			return theta - high, sqrt(sq / (a * (1 - sq))), behind, true, nil
		}
		theta -= h
		vr, vt = nr, nt
	}
	return 0, 0, behind, false, nil
}

// ConicalShockFlowTaylorMaccoll returns the cone angle (radians), surface Mach and surface pressure ratio p_cone/p1 of the conical shock with wave angle
// beta (radians), by Taylor-Maccoll integration. InvalidInputError identifies invalid gamma, mach or beta in order. NoValueError reports beta below the
// Mach angle, no cone surface, or a nonfinite result. Accuracy falls for very thin cones.
func ConicalShockFlowTaylorMaccoll[T Float](gamma, mach, beta T) (ConeFlow[T], error) {
	none := ConeFlow[T]{}
	if err := checkGamma(gamma); err != nil {
		return none, err
	}
	if err := checkAtLeastOne("mach", mach); err != nil {
		return none, err
	}
	if err := checkWaveAngle(beta); err != nil {
		return none, err
	}
	angle, surface, behind, found, err := coneMarch(gamma, mach, beta)
	if err != nil {
		return none, err
	}
	if !found {
		return none, &NoValueError{Reason: "no cone surface for this wave angle"}
	}
	jump, err := NormalShockPressureRatio(gamma, fmax(T(mach*sin(beta)), 1))
	if err != nil {
		return none, err
	}
	pb, err := IsentropicPressureRatio(gamma, behind)
	if err != nil {
		return none, err
	}
	ps, err := IsentropicPressureRatio(gamma, surface)
	if err != nil {
		return none, err
	}
	out := none
	if out.ConeAngle, err = value(angle); err != nil {
		return none, err
	}
	if out.SurfaceMach, err = value(surface); err != nil {
		return none, err
	}
	if out.SurfacePressureRatio, err = value(jump * (pb / ps)); err != nil {
		return none, err
	}
	return out, nil
}

func coneAngleOrZero[T Float](gamma, mach, beta T) (T, error) {
	angle, _, _, found, err := coneMarch(gamma, mach, beta)
	if err != nil {
		if _, ok := err.(*NoValueError); ok { //nolint:errorlint // the solver returns the concrete type unwrapped
			return 0, nil
		}
		return 0, err
	}
	return choose(found, angle, 0), nil
}

func machWave[T Float](mach T) T { return asin(1 / mach) }

// conePeak returns (wave angle, cone angle) at the largest cone angle by golden-section search.
func conePeak[T Float](gamma, mach T) (T, T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, 0, err
	}
	if err := checkAtLeastOne("mach", mach); err != nil {
		return 0, 0, err
	}
	ratio := fromF64[T](0.618_033_988_749_894_9)
	low, high := machWave(mach), fromF64[T](math.Pi/2)
	for i := 0; i < 40; i++ {
		left := high - T(ratio*(high-low))
		right := low + T(ratio*(high-low))
		l, err := coneAngleOrZero(gamma, mach, left)
		if err != nil {
			return 0, 0, err
		}
		r, err := coneAngleOrZero(gamma, mach, right)
		if err != nil {
			return 0, 0, err
		}
		if l < r {
			low = left
		} else {
			high = right
		}
	}
	beta := 0.5 * (low + high)
	angle, err := coneAngleOrZero(gamma, mach, beta)
	return beta, angle, err
}

// ConicalShockMaxConeAngleTaylorMaccoll returns the largest half angle of a cone with an attached shock, in radians. InvalidInputError identifies invalid
// gamma or mach (mach >= 1) in order. NoValueError reports that no attached conical shock exists (Mach 1) or a nonfinite result.
func ConicalShockMaxConeAngleTaylorMaccoll[T Float](gamma, mach T) (T, error) {
	_, angle, err := conePeak(gamma, mach)
	if err != nil {
		return 0, err
	}
	if angle > 0 {
		return value(angle)
	}
	return 0, &NoValueError{Reason: "no attached conical shock"}
}

// ConicalShockWaveAngleTaylorMaccoll returns the wave angle (radians) of the conical shock of a cone with half angle coneAngle (radians) on the weak or
// strong branch. InvalidInputError identifies invalid gamma, mach, or coneAngle (reported as theta) in order. NoValueError reports a cone angle above
// the maximum (detached shock) or a nonfinite result.
func ConicalShockWaveAngleTaylorMaccoll[T Float](gamma, mach, coneAngle T, branch ShockBranch) (T, error) {
	top, maxAngle, err := conePeak(gamma, mach)
	if err != nil {
		return 0, err
	}
	if err := check("theta", "must be finite and greater than 0", isFinite(coneAngle) && coneAngle > 0); err != nil {
		return 0, err
	}
	if coneAngle > maxAngle {
		return 0, &NoValueError{Reason: "cone angle is above the maximum for an attached shock"}
	}
	below := choose(branch == ShockBranchWeak, machWave(mach), fromF64[T](math.Pi/2))
	above := top
	for i := 0; i < mantissaDigits[T](); i++ {
		mid := 0.5 * (below + above)
		a, err := coneAngleOrZero(gamma, mach, mid)
		if err != nil {
			return 0, err
		}
		if a < coneAngle {
			below = mid
		} else {
			above = mid
		}
	}
	return value(above)
}

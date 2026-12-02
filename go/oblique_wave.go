package fluidcompressible

import "math"

// ObliqueShockWaveAngle solves theta(beta)=theta on the selected shock branch,
// returning beta in radians. gamma > 1, mach >= 1, and theta >= 0 (radians) must
// be finite; InvalidInputError identifies the first invalid argument in order.
// NoValueError reports detachment or a nonfinite result. NoConvergenceError
// reports a solver iteration limit. branch must be ShockBranchWeak or ShockBranchStrong.
func ObliqueShockWaveAngle[T Float](gamma T, mach T, theta T, branch ShockBranch) (T, error) {
	if err := checkGamma(gamma); err != nil {
		return 0, err
	}
	if err := checkAtLeastOne("mach", mach); err != nil {
		return 0, err
	}
	if err := checkNonNegative("theta", theta); err != nil {
		return 0, err
	}
	if theta == 0 {
		if branch == ShockBranchWeak {
			return MachAngle(mach)
		}
		return value(fromF64[T](math.Pi / 2))
	}
	betaMax, err := ObliqueShockMaxDeflectionWaveAngle(gamma, mach)
	if err != nil {
		return 0, err
	}
	thetaMax := deflectionOf(gamma, mach, betaMax)
	if theta > thetaMax {
		return 0, &NoValueError{Reason: "deflection is above the maximum deflection"}
	}
	deflect := func(beta T) (T, error) { return deflectionOf(gamma, mach, beta), nil }
	if branch == ShockBranchWeak {
		mu, err := MachAngle(mach)
		if err != nil {
			return 0, err
		}
		return finiteSolve(deflect, mu, betaMax, growNo, theta)
	}
	return finiteSolve(deflect, betaMax, fromF64[T](math.Pi/2), growNo, theta)
}

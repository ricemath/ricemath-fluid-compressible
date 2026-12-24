package fluidcompressible

import "math"

// RegularReflectionUncertain holds the outputs of ObliqueShockRegularReflectionU.
type RegularReflectionUncertain[T Float] struct {
	Deflection, IntermediateMach, ReflectedWaveAngle, WallAngle, DownstreamMach, PressureRatio Field[T]
}

// RegularReflectionPropagated holds the propagated outputs of ObliqueShockRegularReflectionPropagate.
type RegularReflectionPropagated[T Float] struct {
	Deflection, IntermediateMach, ReflectedWaveAngle, WallAngle, DownstreamMach, PressureRatio Propagated[T]
}

func reflAll[T Float](branch ShockBranch, strict bool, values, stdDevs []T, corr [][]T) ([]Propagated[T], []error, error) {
	if err := checkArity(values, stdDevs, 3, "gamma, mach and incident beta"); err != nil {
		return nil, nil, err
	}
	plain, err := ObliqueShockRegularReflection(values[0], values[1], values[2], branch)
	if err != nil {
		return nil, nil, err
	}
	gf, mf, bf := float64(values[0]), float64(values[1]), float64(values[2])
	// The state in float64, so that a rounded float32 angle does not enter the derivative.
	st, err := ObliqueShockRegularReflection(gf, mf, bf, branch)
	if err != nil {
		return nil, nil, err
	}
	g, m, b := dvar(gf, 0), dvar(mf, 1), dvar(bf, 2)
	delta := obDual(0, g, m, b)
	m2 := obDual(1, g, m, b)
	// The reflected wave angle is the root of theta(gamma, M2, beta2) = delta: implicit slope.
	p := obDual(0, dvar(gf, 0), dvar(st.IntermediateMach, 1), dvar(st.ReflectedWaveAngle, 2)).d
	b2 := dual{v: st.ReflectedWaveAngle}
	for k := 0; k < 3; k++ {
		b2.d[k] = (delta.d[k] - p[0]*g.d[k] - p[1]*m2.d[k]) / p[2]
	}
	m3 := obDual(1, g, m2, b2)
	pr := normalPDual(g, m.mul(b.sin())).mul(normalPDual(g, m2.mul(b2.sin())))
	wall := b2.sub(delta)
	lims := []Limit{gammaLimit, {Lo: 1, HasLo: true}, {Lo: math.Asin(1 / mf), HasLo: true, Hi: math.Pi / 2, HasHi: true}}
	vals := []T{plain.Deflection, plain.IntermediateMach, plain.ReflectedWaveAngle, plain.WallAngle, plain.DownstreamMach, plain.PressureRatio}
	ds := []dual{delta, m2, b2, wall, m3, pr}
	ps := make([]Propagated[T], 6)
	errs := make([]error, 6)
	for i := range ds {
		ps[i], errs[i] = fin(vals[i], ds[i].d[:3], values, stdDevs, corr, polarNames, lims, strict)
	}
	// The intermediate Mach number must stay at or above 1: nearer than 2 standard deviations
	// gives the warning on every output.
	if errs[1] == nil {
		if sd2 := float64(ps[1].Output.StdDev); sd2 > 0 && st.IntermediateMach-2*sd2 < 1 {
			for i := range ps {
				if errs[i] == nil && ps[i].Output.Warning == nil {
					ps[i].Output.Warning = &Warning{Kind: NearLimit, Input: "mach"}
				}
			}
		}
	}
	return ps, errs, nil
}

// ObliqueShockRegularReflectionU is ObliqueShockRegularReflection with standard deviations. The
// branch has no uncertainty. An output with an infinite slope is a Field with NaN and Err.
func ObliqueShockRegularReflectionU[T Float](gamma, mach, incidentBeta Measured[T], branch ShockBranch) (RegularReflectionUncertain[T], error) {
	ps, errs, err := reflAll(branch, false, []T{gamma.Value, mach.Value, incidentBeta.Value}, []T{gamma.StdDev, mach.StdDev, incidentBeta.StdDev}, nil)
	if err != nil {
		return RegularReflectionUncertain[T]{}, err
	}
	f, err := finAll(ps, errs)
	if err != nil {
		return RegularReflectionUncertain[T]{}, err
	}
	return RegularReflectionUncertain[T]{f[0], f[1], f[2], f[3], f[4], f[5]}, nil
}

// ObliqueShockRegularReflectionPropagate takes slices [gamma, mach, incident_beta] and an optional correlation matrix.
func ObliqueShockRegularReflectionPropagate[T Float](values, stdDevs []T, corr [][]T, branch ShockBranch) (RegularReflectionPropagated[T], error) {
	ps, errs, err := reflAll(branch, true, values, stdDevs, corr)
	if err == nil {
		err = firstErr(errs)
	}
	if err != nil {
		return RegularReflectionPropagated[T]{}, err
	}
	return RegularReflectionPropagated[T]{ps[0], ps[1], ps[2], ps[3], ps[4], ps[5]}, nil
}

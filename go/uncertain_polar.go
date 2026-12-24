package fluidcompressible

import "math"

// The uncertain forms of the end wall reflection and of the shock polar functions. A derivative
// that is not finite gives an unavailable output for an input with a standard deviation.

// fin is the shared tail of the multi-output functions: it replaces a non-finite slope by 0,
// validates through Propagate and then reports the first input with a standard deviation (any
// input when strict) whose slope is not finite.
func fin[T Float](v T, grad []float64, values, stdDevs []T, corr [][]T, names []string, lims []Limit, strict bool) (Propagated[T], error) {
	safe := append([]float64(nil), grad...)
	bad := -1
	for i, g := range grad {
		if !isFinite(g) {
			safe[i] = 0
			if bad < 0 && (strict || stdDevs[i] > 0) {
				bad = i
			}
		}
	}
	p, err := Propagate(v, safe, measuredOf(values, stdDevs), corr, names, lims)
	if err != nil {
		return Propagated[T]{}, err
	}
	if bad >= 0 {
		return Propagated[T]{}, &UnavailableError{Reason: slopeReason(names[bad])}
	}
	return p, nil
}

// finAll resolves outputs: ps and errs have one entry for each output.
func finAll[T Float](ps []Propagated[T], errs []error) ([]Field[T], error) {
	return Fields(ps, errs)
}

func endWallPropagate[T Float](strict bool, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 2, "gamma and incident mach"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := EndWallReflectedShockPressureRatio(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	g, m := dvar(float64(values[0]), 0), dvar(float64(values[1]), 1)
	w := m.subc(1).mul(m.addc(1))
	r := g.scale(2).div(g.addc(1)).mul(w).addc(1)
	gm1 := g.subc(1)
	f := g.scale(3).subc(1).mul(r).sub(gm1).div(gm1.mul(r).add(g).addc(1))
	return fin(v, f.d[:2], values, stdDevs, corr, []string{"gamma", "incident_mach"}, []Limit{gammaLimit, {Lo: 1, HasLo: true}}, strict)
}

// EndWallReflectedShockPressureRatioU is EndWallReflectedShockPressureRatio with a standard deviation.
func EndWallReflectedShockPressureRatioU[T Float](gamma, incidentMach Measured[T]) (Uncertain[T], error) {
	p, err := endWallPropagate(false, []T{gamma.Value, incidentMach.Value}, []T{gamma.StdDev, incidentMach.StdDev}, nil)
	return p.Output, err
}

// EndWallReflectedShockPressureRatioPropagate takes slices [gamma, incident_mach] and an optional correlation matrix.
func EndWallReflectedShockPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return endWallPropagate(true, values, stdDevs, corr)
}

func polarLimits[T Float](values []T) []Limit {
	return []Limit{gammaLimit, {Lo: 1, HasLo: true}, {Lo: math.Asin(1 / float64(values[1])), HasLo: true, Hi: math.Pi / 2, HasHi: true}}
}

var polarNames = []string{"gamma", "mach", "beta"}

// normalPDual is the normal shock pressure ratio at the normal Mach number mn (1 below mn = 1).
func normalPDual(g, mn dual) dual {
	if mn.v < 1 {
		return dconst(1)
	}
	return g.scale(2).div(g.addc(1)).mul(mn.subc(1).mul(mn.addc(1))).addc(1)
}

// ShockPolarVelocityUncertain holds the two outputs of ShockPolarVelocityU.
type ShockPolarVelocityUncertain[T Float] struct{ U, V Field[T] }

// ShockPolarVelocityPropagated holds the two propagated outputs.
type ShockPolarVelocityPropagated[T Float] struct{ U, V Propagated[T] }

// ShockPolarPressureUncertain holds the two outputs of ShockPolarPressureU.
type ShockPolarPressureUncertain[T Float] struct{ Deflection, PressureRatio Field[T] }

// ShockPolarPressurePropagated holds the two propagated outputs.
type ShockPolarPressurePropagated[T Float] struct{ Deflection, PressureRatio Propagated[T] }

func polarVelAll[T Float](strict bool, values, stdDevs []T, corr [][]T) ([]Propagated[T], []error, error) {
	if err := checkArity(values, stdDevs, 3, "gamma, mach and beta"); err != nil {
		return nil, nil, err
	}
	pu, pv, err := ShockPolarVelocity(values[0], values[1], values[2])
	if err != nil {
		return nil, nil, err
	}
	g, m, b := dvar(float64(values[0]), 0), dvar(float64(values[1]), 1), dvar(float64(values[2]), 2)
	s, c := b.sin(), b.cos()
	mn := m.mul(s)
	if mn.v < 1 {
		mn = dconst(1)
	}
	mm := mn.mul(mn)
	rho := g.addc(1).mul(mm).div(g.subc(1).mul(mm).addc(2))
	loss := dconst(1).sub(rho.recip())
	u := dconst(1).sub(loss.mul(s).mul(s))
	v := loss.mul(s).mul(c)
	lims := polarLimits(values)
	ps := make([]Propagated[T], 2)
	errs := make([]error, 2)
	ps[0], errs[0] = fin(pu, u.d[:3], values, stdDevs, corr, polarNames, lims, strict)
	ps[1], errs[1] = fin(pv, v.d[:3], values, stdDevs, corr, polarNames, lims, strict)
	return ps, errs, nil
}

func polarPAll[T Float](strict bool, values, stdDevs []T, corr [][]T) ([]Propagated[T], []error, error) {
	if err := checkArity(values, stdDevs, 3, "gamma, mach and beta"); err != nil {
		return nil, nil, err
	}
	pt, pp, err := ShockPolarPressure(values[0], values[1], values[2])
	if err != nil {
		return nil, nil, err
	}
	g, m, b := dvar(float64(values[0]), 0), dvar(float64(values[1]), 1), dvar(float64(values[2]), 2)
	theta := obDual(0, g, m, b)
	p := normalPDual(g, m.mul(b.sin()))
	lims := polarLimits(values)
	ps := make([]Propagated[T], 2)
	errs := make([]error, 2)
	ps[0], errs[0] = fin(pt, theta.d[:3], values, stdDevs, corr, polarNames, lims, strict)
	ps[1], errs[1] = fin(pp, p.d[:3], values, stdDevs, corr, polarNames, lims, strict)
	return ps, errs, nil
}

func firstErr(errs []error) error {
	for _, e := range errs {
		if e != nil {
			return e
		}
	}
	return nil
}

// ShockPolarVelocityU is ShockPolarVelocity with standard deviations. An output with an infinite
// slope is a Field with NaN and Err; when both are unavailable the error is returned.
func ShockPolarVelocityU[T Float](gamma, mach, beta Measured[T]) (ShockPolarVelocityUncertain[T], error) {
	ps, errs, err := polarVelAll[T](false, []T{gamma.Value, mach.Value, beta.Value}, []T{gamma.StdDev, mach.StdDev, beta.StdDev}, nil)
	if err != nil {
		return ShockPolarVelocityUncertain[T]{}, err
	}
	f, err := finAll(ps, errs)
	if err != nil {
		return ShockPolarVelocityUncertain[T]{}, err
	}
	return ShockPolarVelocityUncertain[T]{U: f[0], V: f[1]}, nil
}

// ShockPolarVelocityPropagate takes slices [gamma, mach, beta] and an optional correlation matrix.
func ShockPolarVelocityPropagate[T Float](values, stdDevs []T, corr [][]T) (ShockPolarVelocityPropagated[T], error) {
	ps, errs, err := polarVelAll[T](true, values, stdDevs, corr)
	if err == nil {
		err = firstErr(errs)
	}
	if err != nil {
		return ShockPolarVelocityPropagated[T]{}, err
	}
	return ShockPolarVelocityPropagated[T]{U: ps[0], V: ps[1]}, nil
}

// ShockPolarPressureU is ShockPolarPressure with standard deviations.
func ShockPolarPressureU[T Float](gamma, mach, beta Measured[T]) (ShockPolarPressureUncertain[T], error) {
	ps, errs, err := polarPAll[T](false, []T{gamma.Value, mach.Value, beta.Value}, []T{gamma.StdDev, mach.StdDev, beta.StdDev}, nil)
	if err != nil {
		return ShockPolarPressureUncertain[T]{}, err
	}
	f, err := finAll(ps, errs)
	if err != nil {
		return ShockPolarPressureUncertain[T]{}, err
	}
	return ShockPolarPressureUncertain[T]{Deflection: f[0], PressureRatio: f[1]}, nil
}

// ShockPolarPressurePropagate takes slices [gamma, mach, beta] and an optional correlation matrix.
func ShockPolarPressurePropagate[T Float](values, stdDevs []T, corr [][]T) (ShockPolarPressurePropagated[T], error) {
	ps, errs, err := polarPAll[T](true, values, stdDevs, corr)
	if err == nil {
		err = firstErr(errs)
	}
	if err != nil {
		return ShockPolarPressurePropagated[T]{}, err
	}
	return ShockPolarPressurePropagated[T]{Deflection: ps[0], PressureRatio: ps[1]}, nil
}

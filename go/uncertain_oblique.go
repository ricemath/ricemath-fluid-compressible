package fluidcompressible

import "math"

// The uncertain forms of the oblique shock functions. A forward function is differentiated
// exactly with dual numbers. The wave angle for a deflection uses the implicit derivative of
// theta(gamma, M, beta) = theta. None of these formulas has a seam.

// obDual is the deflection (kind 0) or the downstream Mach number (kind 1) at wave angle b.
func obDual(kind int, g, m, b dual) dual {
	s, c := b.sin(), b.cos()
	mn := m.mul(s)
	if kind == 0 {
		y := c.scale(2).mul(mn.subc(1).mul(mn.addc(1)))
		x := s.mul(m.mul(m).mul(g.add(c.sub(s).mul(c.add(s)))).addc(2))
		return y.atan2(x)
	}
	rn := mn.mul(mn).recip()
	gm1 := g.subc(1)
	delta := s.mul(gm1.add(rn.scale(2))).atan2(c.mul(g.addc(1)))
	return rn.scale(2).add(gm1).div(g.scale(2).sub(gm1.mul(rn))).sqrt().div(delta.sin())
}

// critDual gives the wave angle and the deflection of the critical conditions.
func critDual(sonic bool, g, m dual) (beta, theta dual) {
	x := m.mul(m)
	w := m.subc(1).mul(m.addc(1))
	gm1, gp1 := g.subc(1), g.addc(1)
	var root, a dual
	if sonic {
		root = gp1.mul(gp1.mul(x).sub(dconst(3).sub(g).scale(2)).mul(x).add(g).addc(9)).sqrt()
		a = g.scale(3).subc(1).mul(x).add(dconst(3).sub(g))
	} else {
		root = gp1.mul(gp1.mul(x).add(gm1.scale(8)).mul(x).addc(16)).sqrt()
		a = g.scale(3).subc(1).mul(x).addc(4)
	}
	frac := gm1.mul(x).addc(2).scale(2).div(a.add(root))
	om := w.mul(frac).div(x)
	s2 := dconst(1).sub(om)
	beta = s2.sqrt().atan2(om.sqrt())
	ms1 := w.mul(dconst(1).sub(frac))
	theta = om.sqrt().scale(2).mul(ms1).atan2(s2.sqrt().mul(x.mul(gm1.add(om.scale(2))).addc(2)))
	return
}

func strictGrad[T Float](strict bool, grad []float64, std []T) {
	if !strict {
		lenientGrad(grad, std)
	}
}

func critPropagate[T Float](kind int, strict bool, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 2, "gamma and mach"); err != nil {
		return Propagated[T]{}, err
	}
	var v T
	var err error
	switch kind {
	case 0:
		v, err = ObliqueShockMaxDeflectionWaveAngle(values[0], values[1])
	case 1:
		v, err = ObliqueShockSonicWaveAngle(values[0], values[1])
	case 2:
		v, err = ObliqueShockSonicDeflection(values[0], values[1])
	default:
		v, err = ObliqueShockMaxDeflection(values[0], values[1])
	}
	if err != nil {
		return Propagated[T]{}, err
	}
	g, m := float64(values[0]), float64(values[1])
	var grad []float64
	if m == 1 {
		// At Mach 1 the wave angle has an infinite slope in Mach; a deflection has slope 0.
		grad = []float64{0, math.Inf(1)}
		if kind >= 2 {
			grad[1] = 0
		}
	} else {
		b, t := critDual(kind == 1 || kind == 2, dvar(g, 0), dvar(m, 1))
		if kind >= 2 {
			grad = []float64{t.d[0], t.d[1]}
		} else {
			grad = []float64{b.d[0], b.d[1]}
		}
	}
	strictGrad(strict, grad, stdDevs)
	return Propagate(v, grad, measuredOf(values, stdDevs), corr, []string{"gamma", "mach"}, []Limit{gammaLimit, {Lo: 1, HasLo: true}})
}

// ObliqueShockMaxDeflectionWaveAngleU is ObliqueShockMaxDeflectionWaveAngle with a standard deviation.
func ObliqueShockMaxDeflectionWaveAngleU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := critPropagate(0, false, []T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// ObliqueShockMaxDeflectionWaveAnglePropagate takes slices [gamma, mach] and an optional correlation matrix.
func ObliqueShockMaxDeflectionWaveAnglePropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return critPropagate(0, true, values, stdDevs, corr)
}

// ObliqueShockSonicWaveAngleU is ObliqueShockSonicWaveAngle with a standard deviation.
func ObliqueShockSonicWaveAngleU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := critPropagate(1, false, []T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// ObliqueShockSonicWaveAnglePropagate takes slices [gamma, mach] and an optional correlation matrix.
func ObliqueShockSonicWaveAnglePropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return critPropagate(1, true, values, stdDevs, corr)
}

// ObliqueShockSonicDeflectionU is ObliqueShockSonicDeflection with a standard deviation.
func ObliqueShockSonicDeflectionU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := critPropagate(2, false, []T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// ObliqueShockSonicDeflectionPropagate takes slices [gamma, mach] and an optional correlation matrix.
func ObliqueShockSonicDeflectionPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return critPropagate(2, true, values, stdDevs, corr)
}

// ObliqueShockMaxDeflectionU is ObliqueShockMaxDeflection with a standard deviation. The slope is 0 at Mach 1.
func ObliqueShockMaxDeflectionU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := critPropagate(3, false, []T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// ObliqueShockMaxDeflectionPropagate takes slices [gamma, mach] and an optional correlation matrix.
func ObliqueShockMaxDeflectionPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return critPropagate(3, true, values, stdDevs, corr)
}

func obPropagate[T Float](kind int, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 3, "gamma, mach and beta"); err != nil {
		return Propagated[T]{}, err
	}
	var v T
	var err error
	if kind == 0 {
		v, err = ObliqueShockDeflection(values[0], values[1], values[2])
	} else {
		v, err = ObliqueShockDownstreamMach(values[0], values[1], values[2])
	}
	if err != nil {
		return Propagated[T]{}, err
	}
	d := obDual(kind, dvar(float64(values[0]), 0), dvar(float64(values[1]), 1), dvar(float64(values[2]), 2))
	grad := []float64{d.d[0], d.d[1], d.d[2]}
	lenientGrad(grad, stdDevs)
	mu := math.Asin(1 / float64(values[1]))
	return Propagate(v, grad, measuredOf(values, stdDevs), corr, []string{"gamma", "mach", "beta"},
		[]Limit{gammaLimit, {Lo: 1, HasLo: true}, {Lo: mu, HasLo: true, Hi: math.Pi / 2, HasHi: true}})
}

// ObliqueShockDeflectionU is ObliqueShockDeflection with a standard deviation.
func ObliqueShockDeflectionU[T Float](gamma, mach, beta Measured[T]) (Uncertain[T], error) {
	p, err := ObliqueShockDeflectionPropagate([]T{gamma.Value, mach.Value, beta.Value}, []T{gamma.StdDev, mach.StdDev, beta.StdDev}, nil)
	return p.Output, err
}

// ObliqueShockDeflectionPropagate takes slices [gamma, mach, beta] and an optional correlation matrix.
func ObliqueShockDeflectionPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return obPropagate(0, values, stdDevs, corr)
}

// ObliqueShockDownstreamMachU is ObliqueShockDownstreamMach with a standard deviation.
func ObliqueShockDownstreamMachU[T Float](gamma, mach, beta Measured[T]) (Uncertain[T], error) {
	p, err := ObliqueShockDownstreamMachPropagate([]T{gamma.Value, mach.Value, beta.Value}, []T{gamma.StdDev, mach.StdDev, beta.StdDev}, nil)
	return p.Output, err
}

// ObliqueShockDownstreamMachPropagate takes slices [gamma, mach, beta] and an optional correlation matrix.
func ObliqueShockDownstreamMachPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return obPropagate(1, values, stdDevs, corr)
}

func wavePropagate[T Float](branch ShockBranch, strict bool, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 3, "gamma, mach and theta"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := ObliqueShockWaveAngle(values[0], values[1], values[2], branch)
	if err != nil {
		return Propagated[T]{}, err
	}
	d := obDual(0, dvar(float64(values[0]), 0), dvar(float64(values[1]), 1), dvar(float64(v), 2))
	tb := d.d[2]
	grad := []float64{-d.d[0] / tb, -d.d[1] / tb, 1 / tb}
	strictGrad(strict, grad, stdDevs)
	tmax, err := ObliqueShockMaxDeflection(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	return Propagate(v, grad, measuredOf(values, stdDevs), corr, []string{"gamma", "mach", "theta"},
		[]Limit{gammaLimit, {Lo: 1, HasLo: true}, {Lo: 0, HasLo: true, Hi: float64(tmax), HasHi: true}})
}

// ObliqueShockWaveAngleU is ObliqueShockWaveAngle with a standard deviation. The branch has no uncertainty.
func ObliqueShockWaveAngleU[T Float](gamma, mach, theta Measured[T], branch ShockBranch) (Uncertain[T], error) {
	p, err := wavePropagate(branch, false, []T{gamma.Value, mach.Value, theta.Value}, []T{gamma.StdDev, mach.StdDev, theta.StdDev}, nil)
	return p.Output, err
}

// ObliqueShockWaveAnglePropagate takes slices [gamma, mach, theta] and an optional correlation matrix.
func ObliqueShockWaveAnglePropagate[T Float](values, stdDevs []T, corr [][]T, branch ShockBranch) (Propagated[T], error) {
	return wavePropagate(branch, true, values, stdDevs, corr)
}

package fluidcompressible

import "math"

// The uncertain forms of the normal shock total pressure ratio and Pitot ratio.

// nsLogDual is the logarithm of the total pressure ratio (kind 4) or of the Pitot ratio.
func nsLogDual(pitot bool, g, m dual) dual {
	gm1, gp1 := g.dec(), g.addc(1)
	mm := m.mul(m)
	r := mm.recip()
	if pitot {
		a := r.scale(2).add(gm1).div(g.scale(2).sub(gm1.mul(r)))
		f := g.scale(2).mul(mm).sub(gm1).div(gp1)
		return f.ln().add(g.div(gm1).mul(gm1.mul(a).scale(0.5).ln1p()))
	}
	w := m.dec().mul(m.addc(1))
	p := g.scale(2).div(gp1).mul(w).addc(1)
	rho := gp1.div(r.scale(2).add(gm1))
	return g.div(gm1).mul(rho.ln()).sub(p.ln().div(gm1))
}

// p0Variant is the total pressure ratio from one side of its seams.
func p0Variant(g, m float64, high, small bool) float64 {
	gm1 := g - 1
	w := (m - 1) * (m + 1)
	r := 1 / (m * m)
	var av float64
	if high {
		av = 2 * (1 - r) / (2*r + gm1)
	} else {
		av = 2 * w / (2 + gm1*m*m)
	}
	if small {
		gp1 := g + 1
		q := 2 * w * (g + r) / (gp1 * gp1)
		return math.Exp(math.Log1p(av) - math.Log1p(gm1*q)/gm1)
	}
	bv := 2 * g * w / (g + 1)
	return math.Exp(g/gm1*math.Log1p(av) - math.Log1p(bv)/gm1)
}

func nsTotalPropagate[T Float](pitot bool, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 2, "gamma and mach"); err != nil {
		return Propagated[T]{}, err
	}
	var v T
	var err error
	if pitot {
		v, err = NormalShockPitotRatio(values[0], values[1])
	} else {
		v, err = NormalShockTotalPressureRatio(values[0], values[1])
	}
	if err != nil {
		return Propagated[T]{}, err
	}
	g, m := float64(values[0]), float64(values[1])
	d := nsLogDual(pitot, dvar(g, 0), dvar(m, 1))
	grad := []float64{float64(v) * d.d[0], float64(v) * d.d[1]}
	lenientGrad(grad, stdDevs)
	p, err := Propagate(v, grad, measuredOf(values, stdDevs), corr, []string{"gamma", "mach"}, []Limit{{Lo: 1, HasLo: true, LoOpen: true}, {Lo: 1, HasLo: true}})
	if err != nil {
		return Propagated[T]{}, err
	}
	if pitot {
		return p, nil
	}
	ug, um := float64(stdDevs[0]), float64(stdDevs[1])
	nearM := um > 0 && math.Abs(m-1e6) <= 2*um
	nearG := ug > 0 && math.Abs((g-1)-0.01) <= 2*ug
	if nearM || nearG {
		high := m >= 1e6
		gammaOffset := g - 1
		small := gammaOffset < 0.01 && m < 1e6
		ref := p0Variant(g, m, high, small)
		s := 0.0
		if nearM {
			oh := !high
			otherGammaOffset := g - 1
			s = math.Max(s, math.Abs(p0Variant(g, m, oh, otherGammaOffset < 0.01 && !oh)-ref))
		}
		if nearG && !high {
			s = math.Max(s, math.Abs(p0Variant(g, m, high, !small)-ref))
		}
		name := "gamma"
		if nearM {
			name = "mach"
		}
		if err := applyCorner(&p, s, name); err != nil {
			return Propagated[T]{}, err
		}
	}
	return p, nil
}

// NormalShockTotalPressureRatioU is NormalShockTotalPressureRatio with a standard deviation.
func NormalShockTotalPressureRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := NormalShockTotalPressureRatioPropagate([]T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// NormalShockTotalPressureRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func NormalShockTotalPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return nsTotalPropagate(false, values, stdDevs, corr)
}

// NormalShockPitotRatioU is NormalShockPitotRatio with a standard deviation.
func NormalShockPitotRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := NormalShockPitotRatioPropagate([]T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// NormalShockPitotRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func NormalShockPitotRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return nsTotalPropagate(true, values, stdDevs, corr)
}

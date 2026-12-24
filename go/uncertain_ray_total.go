package fluidcompressible

import "math"

// The uncertain forms of the Rayleigh total temperature and total pressure ratios.
// The plain total temperature ratio changes its expression at Mach 1; the two expressions
// are equal in mathematics, and the step between them is computed at run time.

func rayTT(g, m float64, high bool) float64 {
	if high {
		r := 1 / (m * m)
		return 2 * (g + 1) * (r + (g-1)*0.5) / ((r + g) * (r + g))
	}
	d := 1 + g*(m*m)
	q := (g - 1) * 0.5 * (m * m)
	return 2 * (g + 1) * (m * m) * (1 + q) / (d * d)
}

// gradRayTT is [d/dgamma, d/dM] of the Rayleigh total temperature ratio.
func gradRayTT(g, m float64) [2]float64 {
	m2 := m * m
	q := (g - 1) * 0.5 * m2
	d := 1 + g*m2
	n := 2 * (g + 1) * m2 * (1 + q)
	dng := 2*m2*(1+q) + (g+1)*m2*m2
	dnm := 2 * (g + 1) * (2*m*(1+q) + (g-1)*m*m2)
	return [2]float64{dng/(d*d) - 2*n*m2/(d*d*d), dnm/(d*d) - 4*n*g*m/(d*d*d)}
}

// gradRayPT is [d/dgamma, d/dM] of the Rayleigh total pressure ratio with value v.
func gradRayPT(v, g, m float64) [2]float64 {
	m2 := m * m
	w := m2 - 1
	a := 1 + (g-1)*w/(g+1)
	dag, dam := 2*w/((g+1)*(g+1)), (g-1)*2*m/(g+1)
	d := 1 + g*m2
	gm1 := g - 1
	dg := -math.Log(a)/(gm1*gm1) + g/gm1*dag/a + 1/(g+1) - m2/d
	dm := g/gm1*dam/a - 2*g*m/d
	return [2]float64{v * dg, v * dm}
}

func rayTotalPropagate[T Float](pt bool, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 2, "gamma and mach"); err != nil {
		return Propagated[T]{}, err
	}
	var v T
	var err error
	if pt {
		v, err = RayleighTotalPressureRatio(values[0], values[1])
	} else {
		v, err = RayleighTotalTemperatureRatio(values[0], values[1])
	}
	if err != nil {
		return Propagated[T]{}, err
	}
	g, m := float64(values[0]), float64(values[1])
	var grad [2]float64
	if pt {
		grad = gradRayPT(float64(v), g, m)
	} else {
		grad = gradRayTT(g, m)
	}
	gs := grad[:]
	lenientGrad(gs, stdDevs)
	p, err := Propagate(v, gs, measuredOf(values, stdDevs), corr, []string{"gamma", "mach"}, []Limit{gammaLimit, {Lo: 0, HasLo: true}})
	if err != nil {
		return Propagated[T]{}, err
	}
	if sd := float64(stdDevs[1]); !pt && sd > 0 && math.Abs(m-1) <= 2*sd {
		a, b := rayTT(g, 1, false), rayTT(g, 1, true)
		s := math.Abs(a - b)
		if s <= 8*0x1p-52*math.Abs(a) {
			s = 0
		}
		if err := applyCorner(&p, s, "mach"); err != nil {
			return Propagated[T]{}, err
		}
	}
	return p, nil
}

// RayleighTotalTemperatureRatioU is RayleighTotalTemperatureRatio with a standard deviation.
func RayleighTotalTemperatureRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := RayleighTotalTemperatureRatioPropagate([]T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// RayleighTotalTemperatureRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func RayleighTotalTemperatureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return rayTotalPropagate(false, values, stdDevs, corr)
}

// RayleighTotalPressureRatioU is RayleighTotalPressureRatio with a standard deviation.
func RayleighTotalPressureRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := RayleighTotalPressureRatioPropagate([]T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// RayleighTotalPressureRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func RayleighTotalPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return rayTotalPropagate(true, values, stdDevs, corr)
}

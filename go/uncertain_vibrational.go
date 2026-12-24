package fluidcompressible

import "math"

// The uncertain forms of the vibrational gas functions. The slopes are exact; the root of the
// normal shock energy residual has an implicit slope.

func vCp(g, th, t dual) dual {
	nx := th.div(t).scale(-1)
	ratio := nx.div(nx.expm1())
	return g.div(g.subc(1)).add(ratio.mul(ratio).mul(nx.exp()))
}

func vEnthalpy(g, th, t dual) dual {
	nx := th.div(t).scale(-1)
	return g.div(g.subc(1)).mul(t).add(th.mul(nx.exp()).div(nx.expm1().scale(-1)))
}

func vEntropy(g, th, t dual) dual {
	nx := th.div(t).scale(-1)
	rest := nx.expm1().scale(-1)
	return g.div(g.subc(1)).mul(t.ln()).add(nx.scale(-1).mul(nx.exp()).div(rest)).sub(rest.ln())
}

func vibGammaPropagate[T Float](strict bool, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 3, "gamma, theta_v and temperature"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := VibrationalGamma(values[0], values[1], values[2])
	if err != nil {
		return Propagated[T]{}, err
	}
	g, th, t := dvar(float64(values[0]), 0), dvar(float64(values[1]), 1), dvar(float64(values[2]), 2)
	c := vCp(g, th, t)
	f := c.div(c.subc(1))
	return fin(v, f.d[:3], values, stdDevs, corr, []string{"gamma", "theta_v", "temperature"}, []Limit{gammaLimit, lim(0, true), lim(0, true)}, strict)
}

// VibrationalGammaU is VibrationalGamma with a standard deviation.
func VibrationalGammaU[T Float](gamma, thetaV, temperature Measured[T]) (Uncertain[T], error) {
	p, err := vibGammaPropagate(false, []T{gamma.Value, thetaV.Value, temperature.Value}, []T{gamma.StdDev, thetaV.StdDev, temperature.StdDev}, nil)
	return p.Output, err
}

// VibrationalGammaPropagate takes slices [gamma, theta_v, temperature] and an optional correlation matrix.
func VibrationalGammaPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return vibGammaPropagate(true, values, stdDevs, corr)
}

func vibStatesPropagate[T Float](pressure, strict bool, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 4, "gamma, theta_v, total_temperature and temperature"); err != nil {
		return Propagated[T]{}, err
	}
	var v T
	var err error
	if pressure {
		v, err = VibrationalIsentropicPressureRatio(values[0], values[1], values[2], values[3])
	} else {
		v, err = VibrationalIsentropicMach(values[0], values[1], values[2], values[3])
	}
	if err != nil {
		return Propagated[T]{}, err
	}
	g, th := dvar(float64(values[0]), 0), dvar(float64(values[1]), 1)
	big, t := dvar(float64(values[2]), 2), dvar(float64(values[3]), 3)
	var d dual
	if pressure {
		d = vEntropy(g, th, big).sub(vEntropy(g, th, t)).exp()
	} else {
		c := vCp(g, th, t)
		drop := vEnthalpy(g, th, big).sub(vEnthalpy(g, th, t))
		arg := drop.scale(2).div(c.div(c.subc(1)).mul(t))
		if arg.v <= 0 {
			// The square root at 0: a slope is infinite where the argument changes.
			for i := range d.d {
				if arg.d[i] != 0 {
					d.d[i] = math.Inf(1)
				}
			}
		} else {
			d = arg.sqrt()
		}
	}
	p, err := fin(v, d.d[:4], values, stdDevs, corr, []string{"gamma", "theta_v", "total_temperature", "temperature"},
		[]Limit{gammaLimit, lim(0, true), lim(0, true), lim(0, true)}, strict)
	if err != nil {
		return Propagated[T]{}, err
	}
	// The temperature must not pass the total temperature.
	t0, t1 := float64(values[2]), float64(values[3])
	s0, s1 := float64(stdDevs[2]), float64(stdDevs[3])
	if p.Output.Warning == nil && (s1 > 0 || s0 > 0) && t1+2*s1 >= t0-2*s0 {
		p.Output.Warning = &Warning{Kind: NearLimit, Input: "temperature"}
	}
	return p, nil
}

// VibrationalIsentropicMachU is VibrationalIsentropicMach with a standard deviation. At equal
// temperatures the slope is infinite: exact inputs give the plain value with standard deviation 0.
func VibrationalIsentropicMachU[T Float](gamma, thetaV, totalTemperature, temperature Measured[T]) (Uncertain[T], error) {
	p, err := vibStatesPropagate(false, false, []T{gamma.Value, thetaV.Value, totalTemperature.Value, temperature.Value}, []T{gamma.StdDev, thetaV.StdDev, totalTemperature.StdDev, temperature.StdDev}, nil)
	return p.Output, err
}

// VibrationalIsentropicMachPropagate takes slices [gamma, theta_v, total_temperature, temperature] and an optional correlation matrix.
func VibrationalIsentropicMachPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return vibStatesPropagate(false, true, values, stdDevs, corr)
}

// VibrationalIsentropicPressureRatioU is VibrationalIsentropicPressureRatio with a standard deviation.
func VibrationalIsentropicPressureRatioU[T Float](gamma, thetaV, totalTemperature, temperature Measured[T]) (Uncertain[T], error) {
	p, err := vibStatesPropagate(true, false, []T{gamma.Value, thetaV.Value, totalTemperature.Value, temperature.Value}, []T{gamma.StdDev, thetaV.StdDev, totalTemperature.StdDev, temperature.StdDev}, nil)
	return p.Output, err
}

// VibrationalIsentropicPressureRatioPropagate takes slices [gamma, theta_v, total_temperature, temperature] and an optional correlation matrix.
func VibrationalIsentropicPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return vibStatesPropagate(true, true, values, stdDevs, corr)
}

// VibrationalShockUncertain holds the outputs of VibrationalNormalShockU.
type VibrationalShockUncertain[T Float] struct{ PressureRatio, DensityRatio, TemperatureRatio Field[T] }

// VibrationalShockPropagated holds the propagated outputs of VibrationalNormalShockPropagate.
type VibrationalShockPropagated[T Float] struct{ PressureRatio, DensityRatio, TemperatureRatio Propagated[T] }

func vshockAll[T Float](strict bool, values, stdDevs []T, corr [][]T) ([]Propagated[T], []error, error) {
	if err := checkArity(values, stdDevs, 4, "gamma, theta_v, mach and temperature"); err != nil {
		return nil, nil, err
	}
	plain, err := VibrationalNormalShock(values[0], values[1], values[2], values[3])
	if err != nil {
		return nil, nil, err
	}
	gf, thf, mf, tf := float64(values[0]), float64(values[1]), float64(values[2]), float64(values[3])
	st, err := VibrationalNormalShock(gf, thf, mf, tf)
	if err != nil {
		return nil, nil, err
	}
	g, th, m, t := dvar(gf, 0), dvar(thf, 1), dvar(mf, 2), dvar(tf, 3)
	var dp, dr, dt dual
	if mf == 1 {
		// The physical right derivative at the endpoint: the weak-shock limit.
		c := vCp(g, th, t)
		ge := c.div(c.subc(1)).v
		a, b := 4*ge/(ge+1), 4/(ge+1)
		mk := func(x float64) dual { r := dual{v: 1}; r.d[2] = x; return r }
		dp, dr, dt = mk(a), mk(b), mk(a-b)
	} else {
		// The root e = u2/u1 of the energy residual: implicit slope.
		e := 1 / st.DensityRatio
		g5, th5, m5, t5 := dvar(gf, 0), dvar(thf, 1), dvar(mf, 2), dvar(tf, 3)
		e5 := dvar(e, 4)
		c5 := vCp(g5, th5, t5)
		speed5 := c5.div(c5.subc(1)).mul(m5.mul(m5))
		tt5 := dconst(1).add(speed5.mul(dconst(1).sub(e5))).mul(e5)
		rise := vEnthalpy(g5, th5, t5.mul(tt5)).sub(vEnthalpy(g5, th5, t5))
		res := rise.sub(speed5.scale(0.5).mul(t5).mul(dconst(1).sub(e5)).mul(dconst(1).add(e5)))
		e4 := dual{v: e}
		for k := 0; k < 4; k++ {
			e4.d[k] = -res.d[k] / res.d[4]
		}
		c := vCp(g, th, t)
		speed := c.div(c.subc(1)).mul(m.mul(m))
		pressure := dconst(1).add(speed.mul(dconst(1).sub(e4)))
		dp, dr, dt = pressure, e4.recip(), pressure.mul(e4)
	}
	lims := []Limit{gammaLimit, lim(0, true), lim(1, false), lim(0, true)}
	names := []string{"gamma", "theta_v", "mach", "temperature"}
	vals := []T{plain.PressureRatio, plain.DensityRatio, plain.TemperatureRatio}
	ds := []dual{dp, dr, dt}
	ps := make([]Propagated[T], 3)
	errs := make([]error, 3)
	for i := range ds {
		ps[i], errs[i] = fin(vals[i], ds[i].d[:4], values, stdDevs, corr, names, lims, strict)
	}
	return ps, errs, nil
}

// VibrationalNormalShockU is VibrationalNormalShock with standard deviations. At Mach 1 the right derivative is used.
func VibrationalNormalShockU[T Float](gamma, thetaV, mach, temperature Measured[T]) (VibrationalShockUncertain[T], error) {
	ps, errs, err := vshockAll(false, []T{gamma.Value, thetaV.Value, mach.Value, temperature.Value}, []T{gamma.StdDev, thetaV.StdDev, mach.StdDev, temperature.StdDev}, nil)
	if err != nil {
		return VibrationalShockUncertain[T]{}, err
	}
	f, err := finAll(ps, errs)
	if err != nil {
		return VibrationalShockUncertain[T]{}, err
	}
	return VibrationalShockUncertain[T]{f[0], f[1], f[2]}, nil
}

// VibrationalNormalShockPropagate takes slices [gamma, theta_v, mach, temperature] and an optional correlation matrix.
func VibrationalNormalShockPropagate[T Float](values, stdDevs []T, corr [][]T) (VibrationalShockPropagated[T], error) {
	ps, errs, err := vshockAll(true, values, stdDevs, corr)
	if err == nil {
		err = firstErr(errs)
	}
	if err != nil {
		return VibrationalShockPropagated[T]{}, err
	}
	return VibrationalShockPropagated[T]{ps[0], ps[1], ps[2]}, nil
}

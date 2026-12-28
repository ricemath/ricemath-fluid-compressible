package fluidcompressible

import "math"

// The uncertain forms of the Taylor-Maccoll conical shock functions. The derivatives come from
// the same Runge-Kutta march in dual numbers (variables gamma, Mach, wave angle). The cone
// surface is the root of Vt = 0: its derivatives are implicit. The largest cone angle uses the
// partial derivatives at the peak (envelope theorem). The event cell of the march and the peak
// search are parts of the method, not seams of the formula.

func coneSlopeD(a, theta, vr, vt dual) (radial, tangent dual) {
	c := a.mul(dconst(1).sub(vr.mul(vr)).sub(vt.mul(vt)))
	cot := theta.cos().div(theta.sin())
	return vt, vt.mul(vt).mul(vr).sub(c.mul(vr.scale(2).add(vt.mul(cot)))).div(c.sub(vt.mul(vt)))
}

func coneStepD(a, theta, vr, vt, h dual) (radial, tangent dual) {
	d := dconst(0).sub(h)
	mid := theta.add(d.scale(0.5))
	k10, k11 := coneSlopeD(a, theta, vr, vt)
	k20, k21 := coneSlopeD(a, mid, vr.add(d.scale(0.5).mul(k10)), vt.add(d.scale(0.5).mul(k11)))
	k30, k31 := coneSlopeD(a, mid, vr.add(d.scale(0.5).mul(k20)), vt.add(d.scale(0.5).mul(k21)))
	k40, k41 := coneSlopeD(a, theta.add(d), vr.add(d.mul(k30)), vt.add(d.mul(k31)))
	sixth := d.scale(1.0 / 6.0)
	return vr.add(sixth.mul(k10.add(k20.add(k30).scale(2)).add(k40))), vt.add(sixth.mul(k11.add(k21.add(k31).scale(2)).add(k41)))
}

func conePressureRatioD(g, m dual) dual {
	return g.div(g.dec()).mul(g.dec().scale(0.5).mul(m).mul(m).ln1p()).exp()
}

// coneFlowDual returns the dual numbers of the cone angle, the surface Mach number and the surface
// pressure ratio, or false when the march finds no surface.
func coneFlowDual(gf, mf, bf float64) ([3]dual, bool) {
	g, m, b := dvar(gf, 0), dvar(mf, 1), dvar(bf, 2)
	deflection := obDual(0, g, m, b)
	behind := obDual(1, g, m, b)
	a := g.dec().scale(0.5)
	speed := dconst(1).add(a.mul(behind).mul(behind).recip()).recip().sqrt()
	const steps = 4000
	h := b.scale(1.0 / steps)
	theta := b
	vr := speed.mul(b.sub(deflection).cos())
	vt := dconst(0).sub(speed.mul(b.sub(deflection).sin()))
	if vt.v >= 0 {
		return [3]dual{}, false
	}
	for i := 1; i < steps; i++ {
		nr, nt := coneStepD(a, theta, vr, vt, h)
		if nt.v >= 0 {
			high := coneBisect(a, theta, vr, vt, h.v)
			hv := dvar(high, 3)
			radialEnd, tangentEnd := coneStepD(a, theta, vr, vt, hv)
			surface, dh := coneFold(radialEnd, tangentEnd)
			root := dual{v: high}
			copy(root.d[:3], dh[:])
			cone := theta.sub(root)
			squared := surface.mul(surface)
			mc := squared.div(a.mul(dconst(1).sub(squared))).sqrt()
			mn := m.mul(b.sin())
			w := dconst(0)
			if mn.v > 1 {
				w = mn.dec().mul(mn.addc(1))
			}
			jump := g.scale(2).div(g.addc(1)).mul(w).addc(1)
			rise := conePressureRatioD(g, behind).div(conePressureRatioD(g, mc))
			return [3]dual{cone, mc, jump.mul(rise)}, true
		}
		theta = theta.sub(h)
		vr, vt = nr, nt
	}
	return [3]dual{}, false
}

// coneBisect finds the step length below hi at which the tangent speed reaches zero.
func coneBisect(a, theta, vr, vt dual, hi float64) float64 {
	low, high := 0.0, hi
	for j := 0; j < 53; j++ {
		mid := (low + high) / 2
		if _, t := coneStepD(a, theta, vr, vt, dconst(mid)); t.v < 0 {
			low = mid
		} else {
			high = mid
		}
	}
	return high
}

// coneFold moves the end of the last step onto the surface, where the tangent speed is zero.
func coneFold(radialEnd, tangentEnd dual) (radial dual, derivatives [3]float64) {
	var dh [3]float64
	for k := range dh {
		dh[k] = -tangentEnd.d[k] / tangentEnd.d[3]
	}
	r := dual{v: radialEnd.v}
	for k := 0; k < 3; k++ {
		r.d[k] = radialEnd.d[k] + radialEnd.d[3]*dh[k]
	}
	return r, dh
}

func noConeSurface() error {
	return &UnavailableError{Reason: "no cone surface for this wave angle"}
}

// ConeFlowUncertain holds the outputs of ConicalShockFlowTaylorMaccollU.
type ConeFlowUncertain[T Float] struct{ ConeAngle, SurfaceMach, SurfacePressureRatio Field[T] }

// ConeFlowPropagated holds the propagated outputs of ConicalShockFlowTaylorMaccollPropagate.
type ConeFlowPropagated[T Float] struct{ ConeAngle, SurfaceMach, SurfacePressureRatio Propagated[T] }

func coneFlowAll[T Float](strict bool, values, stdDevs []T, corr [][]T) ([]Propagated[T], []error, error) {
	if err := checkArity(values, stdDevs, 3, "gamma, mach and beta"); err != nil {
		return nil, nil, err
	}
	plain, err := ConicalShockFlowTaylorMaccoll(values[0], values[1], values[2])
	if err != nil {
		return nil, nil, err
	}
	outs, ok := coneFlowDual(float64(values[0]), float64(values[1]), float64(values[2]))
	if !ok {
		return nil, nil, noConeSurface()
	}
	lims := []Limit{gammaLimit, {Lo: 1, HasLo: true}, {Lo: math.Asin(1 / float64(values[1])), HasLo: true, Hi: math.Pi / 2, HasHi: true}}
	vals := []T{plain.ConeAngle, plain.SurfaceMach, plain.SurfacePressureRatio}
	ps := make([]Propagated[T], 3)
	errs := make([]error, 3)
	for k := range outs {
		grad := []float64{outs[k].d[0], outs[k].d[1], outs[k].d[2]}
		strictGrad(strict, grad, stdDevs)
		ps[k], errs[k] = Propagate(vals[k], grad, measuredOf(values, stdDevs), corr, polarNames, lims)
	}
	return ps, errs, nil
}

// ConicalShockFlowTaylorMaccollU is ConicalShockFlowTaylorMaccoll with standard deviations.
func ConicalShockFlowTaylorMaccollU[T Float](gamma, mach, beta Measured[T]) (ConeFlowUncertain[T], error) {
	ps, errs, err := coneFlowAll(false, []T{gamma.Value, mach.Value, beta.Value}, []T{gamma.StdDev, mach.StdDev, beta.StdDev}, nil)
	if err != nil {
		return ConeFlowUncertain[T]{}, err
	}
	f, err := finAll(ps, errs)
	if err != nil {
		return ConeFlowUncertain[T]{}, err
	}
	return ConeFlowUncertain[T]{f[0], f[1], f[2]}, nil
}

// ConicalShockFlowTaylorMaccollPropagate takes slices [gamma, mach, beta] and an optional correlation matrix.
func ConicalShockFlowTaylorMaccollPropagate[T Float](values, stdDevs []T, corr [][]T) (ConeFlowPropagated[T], error) {
	ps, errs, err := coneFlowAll(true, values, stdDevs, corr)
	if err == nil {
		err = firstErr(errs)
	}
	if err != nil {
		return ConeFlowPropagated[T]{}, err
	}
	return ConeFlowPropagated[T]{ps[0], ps[1], ps[2]}, nil
}

func coneMaxPropagate[T Float](strict bool, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 2, "gamma and mach"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := ConicalShockMaxConeAngleTaylorMaccoll(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	beta, _, err := conePeak(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	outs, ok := coneFlowDual(float64(values[0]), float64(values[1]), float64(beta))
	if !ok {
		return Propagated[T]{}, noConeSurface()
	}
	grad := []float64{outs[0].d[0], outs[0].d[1]}
	strictGrad(strict, grad, stdDevs)
	return Propagate(v, grad, measuredOf(values, stdDevs), corr, []string{"gamma", "mach"}, []Limit{gammaLimit, lim(1, true)})
}

// ConicalShockMaxConeAngleTaylorMaccollU is ConicalShockMaxConeAngleTaylorMaccoll with a standard deviation.
func ConicalShockMaxConeAngleTaylorMaccollU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := coneMaxPropagate(false, []T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// ConicalShockMaxConeAngleTaylorMaccollPropagate takes slices [gamma, mach] and an optional correlation matrix.
func ConicalShockMaxConeAngleTaylorMaccollPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return coneMaxPropagate(true, values, stdDevs, corr)
}

func coneWavePropagate[T Float](branch ShockBranch, strict bool, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 3, "gamma, mach and cone angle"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := ConicalShockWaveAngleTaylorMaccoll(values[0], values[1], values[2], branch)
	if err != nil {
		return Propagated[T]{}, err
	}
	outs, ok := coneFlowDual(float64(values[0]), float64(values[1]), float64(v))
	if !ok {
		return Propagated[T]{}, noConeSurface()
	}
	c := outs[0].d
	grad := []float64{-c[0] / c[2], -c[1] / c[2], 1 / c[2]}
	strictGrad(strict, grad, stdDevs)
	tmax, err := ConicalShockMaxConeAngleTaylorMaccoll(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	return Propagate(v, grad, measuredOf(values, stdDevs), corr, []string{"gamma", "mach", "cone_angle"},
		[]Limit{gammaLimit, lim(1, true), hiLim(lim(0, true), float64(tmax))})
}

// ConicalShockWaveAngleTaylorMaccollU is ConicalShockWaveAngleTaylorMaccoll with a standard deviation.
// The branch has no uncertainty.
func ConicalShockWaveAngleTaylorMaccollU[T Float](gamma, mach, coneAngle Measured[T], branch ShockBranch) (Uncertain[T], error) {
	p, err := coneWavePropagate(branch, false, []T{gamma.Value, mach.Value, coneAngle.Value}, []T{gamma.StdDev, mach.StdDev, coneAngle.StdDev}, nil)
	return p.Output, err
}

// ConicalShockWaveAngleTaylorMaccollPropagate takes slices [gamma, mach, cone_angle] and an optional correlation matrix.
func ConicalShockWaveAngleTaylorMaccollPropagate[T Float](values, stdDevs []T, corr [][]T, branch ShockBranch) (Propagated[T], error) {
	return coneWavePropagate(branch, true, values, stdDevs, corr)
}

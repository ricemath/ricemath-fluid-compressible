package fluidcompressible

import (
	"errors"
	"math"
)

// The uncertain forms of the inverses that take a regime, and of the Fanno friction
// parameter. An inverse uses the implicit derivative of the equation that the plain
// function solves. The regime has no uncertainty.

func slopeReason(name string) string {
	return "the slope with respect to `" + name + "` is not finite here"
}

func lim(lo float64, loOpen bool) Limit { return Limit{Lo: lo, HasLo: true, LoOpen: loOpen} }

func hiLim(l Limit, hi float64, open bool) Limit {
	l.Hi, l.HasHi, l.HiOpen = hi, true, open
	return l
}

// gradFannoFriction is [d/dgamma, d/dM] of the Fanno friction parameter.
func gradFannoFriction(g, m float64) [2]float64 {
	t := 1 + (g-1)*m*m*0.5
	w := m*m - 1
	u := w / t
	return [2]float64{w/(g*g*m*m) - math.Log1p(u)/(2*g*g) - u/(2*g), 2 * w / (g * m * m * m * t)}
}

// FannoFrictionParameterU is FannoFrictionParameter with a standard deviation. The slope is 0 at Mach 1.
func FannoFrictionParameterU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := FannoFrictionParameterPropagate([]T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// FannoFrictionParameterPropagate takes slices [gamma, mach] and an optional correlation matrix.
func FannoFrictionParameterPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 2, "gamma and mach"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := FannoFrictionParameter(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	grad := gradFannoFriction(float64(values[0]), float64(values[1]))
	gs := grad[:]
	lenientGrad(gs, stdDevs)
	return Propagate(v, gs, measuredOf(values, stdDevs), corr, []string{"gamma", "mach"}, []Limit{gammaLimit, lim(0, true)})
}

// regimeSpec describes one inverse that takes a regime.
type regimeSpec[T Float] struct {
	name   string // name of the second input
	plainT func(g, x T) (T, error)
	plainF func(g, x float64) (float64, error)
	// fwd gives [F_gamma, F_x] of the equation at gamma g, ratio y and Mach m.
	fwd func(g, y, m float64) [2]float64
	// edge reports the end of the range where the slope is infinite; gammaFree
	// says that the result does not depend on gamma there.
	edge      func(y, m, fx float64) (edge, gammaFree bool)
	limits    func(g float64) Limit
	extraWarn func(p *Propagated[T], g, y, sdY float64)
}

func regimePropagate[T Float](s regimeSpec[T], strict bool, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 2, "gamma and the ratio"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := s.plainT(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	g, y := float64(values[0]), float64(values[1])
	m, err := s.plainF(g, y)
	if err != nil {
		return Propagated[T]{}, err
	}
	f := s.fwd(g, y, m)
	edge, gammaFree := s.edge(y, m, f[1])
	var grad [2]float64
	if edge {
		if strict {
			return Propagated[T]{}, &UnavailableError{Reason: "the slope of the result is infinite at the end of the range of the input"}
		}
		if stdDevs[1] > 0 {
			return Propagated[T]{}, &UnavailableError{Reason: slopeReason(s.name)}
		}
		if !gammaFree && stdDevs[0] > 0 {
			return Propagated[T]{}, &UnavailableError{Reason: slopeReason("gamma")}
		}
	} else {
		grad = [2]float64{-f[0] / f[1], 1 / f[1]}
	}
	gs := grad[:]
	lenientGrad(gs, stdDevs)
	p, err := Propagate(v, gs, measuredOf(values, stdDevs), corr, []string{"gamma", s.name}, []Limit{gammaLimit, s.limits(g)})
	if err != nil {
		return Propagated[T]{}, err
	}
	if s.extraWarn != nil {
		s.extraWarn(&p, g, y, float64(stdDevs[1]))
	}
	return p, nil
}

// regimeU is the shared body of the U forms; an exact input at the edge gives the plain value.
func regimeU[T Float](s regimeSpec[T], gamma, x Measured[T]) (Uncertain[T], error) {
	p, err := regimePropagate(s, false, []T{gamma.Value, x.Value}, []T{gamma.StdDev, x.StdDev}, nil)
	return p.Output, err
}

func ofRegime[T Float](f func(T, T, Regime) (T, error), r Regime) func(T, T) (T, error) {
	return func(g, x T) (T, error) { return f(g, x, r) }
}

func ofRegimeF(f func(float64, float64, Regime) (float64, error), r Regime) func(float64, float64) (float64, error) {
	return func(g, x float64) (float64, error) { return f(g, x, r) }
}

func noEdge(_, _, fx float64) (bool, bool) { return !isFinite(fx) || fx == 0, false }

func areaSpec[T Float](r Regime) regimeSpec[T] {
	return regimeSpec[T]{
		name:   "ratio",
		plainT: ofRegime(IsentropicMachFromAreaRatio[T], r),
		plainF: ofRegimeF(IsentropicMachFromAreaRatio[float64], r),
		fwd:    func(g, y, m float64) [2]float64 { return gradIsenA(newSmoothTerms(y, g, m)) },
		edge:   func(y, _, _ float64) (bool, bool) { return y == 1, true },
		limits: func(float64) Limit { return lim(1, false) },
	}
}

// IsentropicMachFromAreaRatioU is IsentropicMachFromAreaRatio with a standard deviation. At ratio 1
// the slope is infinite: an exact ratio gives the plain value with standard deviation 0.
func IsentropicMachFromAreaRatioU[T Float](gamma, ratio Measured[T], regime Regime) (Uncertain[T], error) {
	return regimeU(areaSpec[T](regime), gamma, ratio)
}

// IsentropicMachFromAreaRatioPropagate takes slices [gamma, ratio] and an optional correlation
// matrix. At ratio 1 it returns an *UnavailableError also when the inputs are exact.
func IsentropicMachFromAreaRatioPropagate[T Float](values, stdDevs []T, corr [][]T, regime Regime) (Propagated[T], error) {
	return regimePropagate(areaSpec[T](regime), true, values, stdDevs, corr)
}

func rayleighSpec[T Float](kind int, r Regime) regimeSpec[T] {
	s := regimeSpec[T]{name: "ratio"}
	switch kind {
	case 0:
		s.plainT, s.plainF = ofRegime(RayleighMachFromTotalTemperatureRatio[T], r), ofRegimeF(RayleighMachFromTotalTemperatureRatio[float64], r)
		s.fwd = func(g, _, m float64) [2]float64 { return gradRayTT(g, m) }
	case 1:
		s.plainT, s.plainF = ofRegime(RayleighMachFromTotalPressureRatio[T], r), ofRegimeF(RayleighMachFromTotalPressureRatio[float64], r)
		s.fwd = func(g, y, m float64) [2]float64 { return gradRayPT(y, g, m) }
	default:
		s.plainT = RayleighMachFromPressureRatio[T]
		s.plainF = RayleighMachFromPressureRatio[float64]
		s.fwd = func(g, y, m float64) [2]float64 { return gradRayP(newSmoothTerms(y, g, m)) }
	}
	s.edge = func(_, m, fx float64) (bool, bool) {
		atOne := m == 1 && kind < 2
		return atOne || m == 0 || !isFinite(fx) || fx == 0, atOne || (m == 0 && kind == 0)
	}
	s.limits = func(g float64) Limit {
		switch kind {
		case 0:
			l := lim(0, false)
			if r != RegimeSubsonic {
				l = lim((g-1)/g*((g+1)/g), true)
			}
			return hiLim(l, 1, false)
		case 1:
			l := lim(1, false)
			if r == RegimeSubsonic {
				l = hiLim(l, (g+1)*math.Exp(g/(g-1)*math.Log(2/(g+1))), false)
			}
			return l
		}
		return hiLim(lim(0, true), g+1, false)
	}
	return s
}

// RayleighMachFromTotalTemperatureRatioU is RayleighMachFromTotalTemperatureRatio with a standard deviation.
func RayleighMachFromTotalTemperatureRatioU[T Float](gamma, ratio Measured[T], regime Regime) (Uncertain[T], error) {
	return regimeU(rayleighSpec[T](0, regime), gamma, ratio)
}

// RayleighMachFromTotalTemperatureRatioPropagate takes slices [gamma, ratio] and an optional correlation matrix.
func RayleighMachFromTotalTemperatureRatioPropagate[T Float](values, stdDevs []T, corr [][]T, regime Regime) (Propagated[T], error) {
	return regimePropagate(rayleighSpec[T](0, regime), true, values, stdDevs, corr)
}

// RayleighMachFromTotalPressureRatioU is RayleighMachFromTotalPressureRatio with a standard deviation.
func RayleighMachFromTotalPressureRatioU[T Float](gamma, ratio Measured[T], regime Regime) (Uncertain[T], error) {
	return regimeU(rayleighSpec[T](1, regime), gamma, ratio)
}

// RayleighMachFromTotalPressureRatioPropagate takes slices [gamma, ratio] and an optional correlation matrix.
func RayleighMachFromTotalPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T, regime Regime) (Propagated[T], error) {
	return regimePropagate(rayleighSpec[T](1, regime), true, values, stdDevs, corr)
}

// RayleighMachFromPressureRatioU is RayleighMachFromPressureRatio with a standard deviation.
func RayleighMachFromPressureRatioU[T Float](gamma, ratio Measured[T]) (Uncertain[T], error) {
	return regimeU(rayleighSpec[T](2, RegimeSubsonic), gamma, ratio)
}

// RayleighMachFromPressureRatioPropagate takes slices [gamma, ratio] and an optional correlation matrix.
func RayleighMachFromPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return regimePropagate(rayleighSpec[T](2, RegimeSubsonic), true, values, stdDevs, corr)
}

// branchSpec is an inverse of the Fanno branch functions: total pressure (friction false) or friction.
func branchSpec[T Float](friction bool, r Regime) regimeSpec[T] {
	s := regimeSpec[T]{name: "value"}
	if friction {
		s.plainT, s.plainF = ofRegime(FannoMachFromFrictionParameter[T], r), ofRegimeF(FannoMachFromFrictionParameter[float64], r)
		s.fwd = func(g, _, m float64) [2]float64 { return gradFannoFriction(g, m) }
	} else {
		s.plainT, s.plainF = ofRegime(FannoMachFromTotalPressureRatio[T], r), ofRegimeF(FannoMachFromTotalPressureRatio[float64], r)
		s.fwd = func(g, y, m float64) [2]float64 { return gradIsenA(newSmoothTerms(y, g, m)) }
	}
	s.edge = func(_, m, fx float64) (bool, bool) { return false, false }
	s.limits = func(float64) Limit {
		if friction {
			return lim(0, false)
		}
		return lim(1, false)
	}
	if friction && r == RegimeSupersonic {
		s.extraWarn = func(p *Propagated[T], g, y, sd float64) {
			top := (g+1)/(2*g)*math.Log((g+1)/(g-1)) - 1/g
			if p.Output.Warning == nil && sd > 0 && y+2*sd >= top {
				p.Output.Warning = &Warning{Kind: NearLimit, Input: "value"}
			}
		}
	}
	return s
}

// branchPropagate gives the implicit slope; at Mach 1 the forward slope is 0 and the result is unavailable.
func branchPropagate[T Float](friction bool, r Regime, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	s := branchSpec[T](friction, r)
	fwd := s.fwd
	s.fwd = func(g, y, m float64) [2]float64 {
		f := fwd(g, y, m)
		if math.Abs(m-1) < 0x1p-52 {
			f[1] = 0
		}
		return f
	}
	s.edge = func(_, _, fx float64) (bool, bool) { return false, false }
	return regimePropagate(s, false, values, stdDevs, corr)
}

func branchU[T Float](friction bool, gamma, v Measured[T], r Regime) (Uncertain[T], error) {
	p, err := branchPropagate[T](friction, r, []T{gamma.Value, v.Value}, []T{gamma.StdDev, v.StdDev}, nil)
	if err != nil {
		var ua *UnavailableError
		if errors.As(err, &ua) && gamma.StdDev <= 0 && v.StdDev <= 0 {
			x, perr := branchSpec[T](friction, r).plainT(gamma.Value, v.Value)
			return Uncertain[T]{Value: x}, perr
		}
	}
	return p.Output, err
}

// FannoMachFromFrictionParameterU is FannoMachFromFrictionParameter with a standard deviation.
func FannoMachFromFrictionParameterU[T Float](gamma, v Measured[T], regime Regime) (Uncertain[T], error) {
	return branchU(true, gamma, v, regime)
}

// FannoMachFromFrictionParameterPropagate takes slices [gamma, value] and an optional correlation matrix.
func FannoMachFromFrictionParameterPropagate[T Float](values, stdDevs []T, corr [][]T, regime Regime) (Propagated[T], error) {
	return branchPropagate(true, regime, values, stdDevs, corr)
}

// FannoMachFromTotalPressureRatioU is FannoMachFromTotalPressureRatio with a standard deviation.
func FannoMachFromTotalPressureRatioU[T Float](gamma, v Measured[T], regime Regime) (Uncertain[T], error) {
	return branchU(false, gamma, v, regime)
}

// FannoMachFromTotalPressureRatioPropagate takes slices [gamma, value] and an optional correlation matrix.
func FannoMachFromTotalPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T, regime Regime) (Propagated[T], error) {
	return branchPropagate(false, regime, values, stdDevs, corr)
}

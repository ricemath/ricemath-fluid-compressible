package fluidcompressible

import "math"

// The uncertain forms of the inverse functions that have no seam. The derivatives are the
// implicit derivatives of the equation F(gamma, x) = ratio that the plain function solves:
// dx/dratio = 1/F_x and dx/dgamma = -F_gamma/F_x. The value is the plain result bit for bit.

// invKind selects the forward function of one inverse.
type invKind int

const (
	iIsenT invKind = iota
	iIsenP
	iIsenRho
	iNsP
	iNsRho
	iNsT
	iNsMach2
	iNsPt
	iFannoT
	iFannoP
)

// gradNsPt is [d/dgamma, d/dM] of the normal-shock total pressure ratio with value s.v.
func gradNsPt(s smoothTerms) [2]float64 {
	w := s.m*s.m - 1
	p := 1 + 2*s.g/s.gp1*w
	den := s.gm1 + 2*s.r
	rho := s.gp1 / den
	dpg, dpm := 2*w/(s.gp1*s.gp1), 4*s.g*s.m/s.gp1
	drg, drm := (2*s.r-2)/(den*den), -s.gp1*2*s.dr/(den*den)
	dg := -1/(s.gm1*s.gm1)*math.Log(rho) + s.g/s.gm1*drg/rho - dpg/(p*s.gm1) + math.Log(p)/(s.gm1*s.gm1)
	dm := s.g/s.gm1*drm/rho - dpm/(p*s.gm1)
	return [2]float64{s.v * dg, s.v * dm}
}

func invForward(k invKind, y, g, m float64) [2]float64 {
	s := newSmoothTerms(y, g, m)
	switch k { //nolint:exhaustive // the remaining kinds share the default case
	case iIsenT:
		return gradIsenT(s)
	case iIsenP:
		return gradIsenP(s)
	case iIsenRho:
		return gradIsenRho(s)
	case iNsP:
		return gradNsP(s)
	case iNsRho:
		return gradNsRho(s)
	case iNsT:
		return gradNsT(s)
	case iNsMach2:
		return gradNsM(s)
	case iFannoT:
		return gradFannoT(s)
	case iFannoP:
		return gradFannoP(s)
	}
	return gradNsPt(s)
}

// invLimits returns the names and the limits of [gamma, second input] of kind k.
func invLimits(k invKind, g float64) (string, Limit) {
	one := Limit{Lo: 1, HasLo: true}
	switch k { //nolint:exhaustive // the remaining kinds share the default case
	case iNsRho:
		one.HasHi, one.HiOpen, one.Hi = true, true, (g+1)/(g-1)
	case iNsMach2:
		return "mach2", Limit{Lo: math.Sqrt((g - 1) / (2 * g)), HasLo: true, LoOpen: true, Hi: 1, HasHi: true}
	case iFannoT:
		return "ratio", Limit{Lo: 0, HasLo: true, LoOpen: true, Hi: (g + 1) / 2, HasHi: true}
	case iFannoP:
		return "ratio", Limit{Lo: 0, HasLo: true, LoOpen: true}
	case iNsPt:
		return "ratio", Limit{Lo: 0, HasLo: true, LoOpen: true, Hi: 1, HasHi: true}
	}
	return "ratio", one
}

// invPropagate is the shared body of the Propagate and U forms of the inverses.
func invPropagate[T Float](k invKind, plain func(T, T) (T, error), strict bool, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 2, "gamma and the ratio"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := plain(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	g, y, m := float64(values[0]), float64(values[1]), float64(v)
	name, lim := invLimits(k, g)
	var grad [2]float64
	if k == iNsPt && values[1] == 1 {
		if strict || stdDevs[1] > 0 {
			return Propagated[T]{}, &UnavailableError{Reason: "the slope of the result is infinite at the end of the range of the input"}
		}
	} else {
		f := invForward(k, y, g, m)
		grad = [2]float64{-f[0] / f[1], 1 / f[1]}
	}
	gs := grad[:]
	lenientGrad(gs, stdDevs)
	return Propagate(v, gs, measuredOf(values, stdDevs), corr, []string{"gamma", name}, []Limit{gammaLimit, lim})
}

func invU[T Float](k invKind, plain func(T, T) (T, error), gamma, x Measured[T]) (Uncertain[T], error) {
	p, err := invPropagate(k, plain, false, []T{gamma.Value, x.Value}, []T{gamma.StdDev, x.StdDev}, nil)
	return p.Output, err
}

// IsentropicMachFromTemperatureRatioU is IsentropicMachFromTemperatureRatio with a standard deviation.
func IsentropicMachFromTemperatureRatioU[T Float](gamma, ratio Measured[T]) (Uncertain[T], error) {
	return invU(iIsenT, IsentropicMachFromTemperatureRatio[T], gamma, ratio)
}

// IsentropicMachFromTemperatureRatioPropagate takes slices [gamma, ratio] and an optional correlation matrix.
func IsentropicMachFromTemperatureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return invPropagate(iIsenT, IsentropicMachFromTemperatureRatio[T], true, values, stdDevs, corr)
}

// IsentropicMachFromPressureRatioU is IsentropicMachFromPressureRatio with a standard deviation.
func IsentropicMachFromPressureRatioU[T Float](gamma, ratio Measured[T]) (Uncertain[T], error) {
	return invU(iIsenP, IsentropicMachFromPressureRatio[T], gamma, ratio)
}

// IsentropicMachFromPressureRatioPropagate takes slices [gamma, ratio] and an optional correlation matrix.
func IsentropicMachFromPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return invPropagate(iIsenP, IsentropicMachFromPressureRatio[T], true, values, stdDevs, corr)
}

// IsentropicMachFromDensityRatioU is IsentropicMachFromDensityRatio with a standard deviation.
func IsentropicMachFromDensityRatioU[T Float](gamma, ratio Measured[T]) (Uncertain[T], error) {
	return invU(iIsenRho, IsentropicMachFromDensityRatio[T], gamma, ratio)
}

// IsentropicMachFromDensityRatioPropagate takes slices [gamma, ratio] and an optional correlation matrix.
func IsentropicMachFromDensityRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return invPropagate(iIsenRho, IsentropicMachFromDensityRatio[T], true, values, stdDevs, corr)
}

// NormalShockMachFromPressureRatioU is NormalShockMachFromPressureRatio with a standard deviation.
func NormalShockMachFromPressureRatioU[T Float](gamma, ratio Measured[T]) (Uncertain[T], error) {
	return invU(iNsP, NormalShockMachFromPressureRatio[T], gamma, ratio)
}

// NormalShockMachFromPressureRatioPropagate takes slices [gamma, ratio] and an optional correlation matrix.
func NormalShockMachFromPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return invPropagate(iNsP, NormalShockMachFromPressureRatio[T], true, values, stdDevs, corr)
}

// NormalShockMachFromDensityRatioU is NormalShockMachFromDensityRatio with a standard deviation.
func NormalShockMachFromDensityRatioU[T Float](gamma, ratio Measured[T]) (Uncertain[T], error) {
	return invU(iNsRho, NormalShockMachFromDensityRatio[T], gamma, ratio)
}

// NormalShockMachFromDensityRatioPropagate takes slices [gamma, ratio] and an optional correlation matrix.
func NormalShockMachFromDensityRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return invPropagate(iNsRho, NormalShockMachFromDensityRatio[T], true, values, stdDevs, corr)
}

// NormalShockMachFromTemperatureRatioU is NormalShockMachFromTemperatureRatio with a standard deviation.
func NormalShockMachFromTemperatureRatioU[T Float](gamma, ratio Measured[T]) (Uncertain[T], error) {
	return invU(iNsT, NormalShockMachFromTemperatureRatio[T], gamma, ratio)
}

// NormalShockMachFromTemperatureRatioPropagate takes slices [gamma, ratio] and an optional correlation matrix.
func NormalShockMachFromTemperatureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return invPropagate(iNsT, NormalShockMachFromTemperatureRatio[T], true, values, stdDevs, corr)
}

// NormalShockMachFromDownstreamMachU is NormalShockMachFromDownstreamMach with a standard deviation.
func NormalShockMachFromDownstreamMachU[T Float](gamma, mach2 Measured[T]) (Uncertain[T], error) {
	return invU(iNsMach2, NormalShockMachFromDownstreamMach[T], gamma, mach2)
}

// NormalShockMachFromDownstreamMachPropagate takes slices [gamma, mach2] and an optional correlation matrix.
func NormalShockMachFromDownstreamMachPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return invPropagate(iNsMach2, NormalShockMachFromDownstreamMach[T], true, values, stdDevs, corr)
}

// NormalShockMachFromTotalPressureRatioU is NormalShockMachFromTotalPressureRatio with a standard deviation.
// At ratio 1 the slope is infinite: the call gives the plain value with a standard deviation of 0 when the
// ratio is exact, and an *UnavailableError otherwise.
func NormalShockMachFromTotalPressureRatioU[T Float](gamma, ratio Measured[T]) (Uncertain[T], error) {
	return invU(iNsPt, NormalShockMachFromTotalPressureRatio[T], gamma, ratio)
}

// NormalShockMachFromTotalPressureRatioPropagate takes slices [gamma, ratio] and an optional correlation
// matrix. It returns an *UnavailableError at ratio 1.
func NormalShockMachFromTotalPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return invPropagate(iNsPt, NormalShockMachFromTotalPressureRatio[T], true, values, stdDevs, corr)
}

// FannoMachFromTemperatureRatioU is FannoMachFromTemperatureRatio with a standard deviation.
func FannoMachFromTemperatureRatioU[T Float](gamma, ratio Measured[T]) (Uncertain[T], error) {
	return invU(iFannoT, FannoMachFromTemperatureRatio[T], gamma, ratio)
}

// FannoMachFromTemperatureRatioPropagate takes slices [gamma, ratio] and an optional correlation matrix.
func FannoMachFromTemperatureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return invPropagate(iFannoT, FannoMachFromTemperatureRatio[T], true, values, stdDevs, corr)
}

// FannoMachFromPressureRatioU is FannoMachFromPressureRatio with a standard deviation.
func FannoMachFromPressureRatioU[T Float](gamma, ratio Measured[T]) (Uncertain[T], error) {
	return invU(iFannoP, FannoMachFromPressureRatio[T], gamma, ratio)
}

// FannoMachFromPressureRatioPropagate takes slices [gamma, ratio] and an optional correlation matrix.
func FannoMachFromPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return invPropagate(iFannoP, FannoMachFromPressureRatio[T], true, values, stdDevs, corr)
}

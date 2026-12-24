package fluidcompressible

import "math"

// The uncertain forms of the functions of (gamma, mach) that have no seam: the only
// edges are the ends of the input ranges. The value is the plain result bit for bit.
// The derivatives are exact and computed in float64; the result is rounded once to T.
// A near_limit warning names an input whose value plus or minus 2 standard deviations
// leaves its range (gamma > 1; the range of mach is that of the plain function).

// smoothKind selects the gradient of one function.
type smoothKind int

const (
	kIsenT smoothKind = iota
	kIsenP
	kIsenRho
	kIsenA
	kFannoT
	kFannoP
	kFannoRho
	kFannoV
	kNsM
	kNsP
	kNsRho
	kNsT
	kRayP
	kRayRho
	kRayV
)

// smoothGradient returns [d/dgamma, d/dmach] of function k with plain value v.
func smoothGradient(k smoothKind, v, g, m float64) [2]float64 {
	t := 1 + (g-1)*m*m*0.5
	tg, tm := m*m*0.5, (g-1)*m
	c := g*0.5 + 0.5
	gm1, gp1 := g-1, g+1
	r, dr := 1/(m*m), -2/(m*m*m)
	switch k {
	case kIsenT:
		return [2]float64{tg, tm}
	case kIsenP, kIsenRho:
		a, da := g/gm1, -1/(gm1*gm1)
		if k == kIsenRho {
			a = 1 / gm1
		}
		return [2]float64{v * (da*math.Log(t) + a*tg/t), v * a * tm / t}
	case kIsenA:
		d := gm1 * (m*m - 1) / gp1
		e := gp1 / (gm1 * 2)
		l := math.Log1p(d)
		return [2]float64{v * (-1/(gm1*gm1)*l + e*(m*m-1)*2/(gp1*gp1)/(1+d)), v * (e*2*gm1*m/gp1/(1+d) - 1/m)}
	case kFannoT:
		return [2]float64{0.5/t - c*(m*m*0.5)/(t*t), -c * tm / (t * t)}
	case kFannoP:
		return [2]float64{v * 0.5 * (0.5/c - m*m*0.5/t), v * (-0.5*tm/t - 1/m)}
	case kFannoRho:
		return [2]float64{v * (0.25*m*m/t - 0.25/c), v * (0.5*tm/t - 1/m)}
	case kFannoV:
		return [2]float64{v * (0.25/c - 0.25*m*m/t), math.Sqrt(c) / (t * math.Sqrt(t))}
	case kNsM:
		n, dn := 2*r+gm1, 2*dr
		den := 2*g - gm1*r
		s := 1 / (2 * math.Sqrt(n/den))
		return [2]float64{s * (den - n*(2-r)) / (den * den), s * (dn*den + n*gm1*dr) / (den * den)}
	case kNsP:
		return [2]float64{2 * (m*m - 1) / (gp1 * gp1), 4 * g * m / gp1}
	case kNsRho:
		den := gm1 + 2*r
		return [2]float64{(2*r - 2) / (den * den), -gp1 * 2 * dr / (den * den)}
	case kNsT:
		w := m*m - 1
		p := 1 + 2*g/gp1*w
		den := gm1 + 2*r
		rho := gp1 / den
		dpg, dpm := 2*w/(gp1*gp1), 4*g*m/gp1
		drg, drm := (2*r-2)/(den*den), -gp1*2*dr/(den*den)
		return [2]float64{(dpg*rho - p*drg) / (rho * rho), (dpm*rho - p*drm) / (rho * rho)}
	case kRayP:
		den := 1 + g*m*m
		return [2]float64{1/den - gp1*m*m/(den*den), -gp1 * 2 * g * m / (den * den)}
	case kRayRho:
		return [2]float64{(1 - r) / (gp1 * gp1), dr / gp1}
	default: // kRayV
		if m == 0 {
			return [2]float64{}
		}
		den := r + g
		return [2]float64{(r - 1) / (den * den), -gp1 * dr / (den * den)}
	}
}

// smoothMachLimit is the lower limit of mach of function k.
func smoothMachLimit(k smoothKind) Limit {
	switch k {
	case kIsenA, kFannoP, kFannoRho, kRayRho:
		return Limit{Lo: 0, HasLo: true, LoOpen: true}
	case kNsM, kNsP, kNsRho, kNsT:
		return Limit{Lo: 1, HasLo: true}
	}
	return Limit{Lo: 0, HasLo: true}
}

// smoothPropagate is the shared body of the Propagate forms: values and stdDevs hold
// [gamma, mach]; corr is nil for independent inputs.
func smoothPropagate[T Float](k smoothKind, plain func(T, T) (T, error), values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if len(values) != 2 || len(stdDevs) != 2 {
		return Propagated[T]{}, &InvalidInputError{Name: "inputs", Reason: "must have gamma and mach"}
	}
	v, err := plain(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	grad := smoothGradient(k, float64(v), float64(values[0]), float64(values[1]))
	in := []Measured[T]{Measured[T]{Value: values[0], StdDev: stdDevs[0]}, Measured[T]{Value: values[1], StdDev: stdDevs[1]}}
	lim := []Limit{Limit{Lo: 1, HasLo: true, LoOpen: true}, smoothMachLimit(k)}
	return Propagate(v, grad[:], in, corr, []string{"gamma", "mach"}, lim)
}

// smoothU is the shared body of the U forms.
func smoothU[T Float](k smoothKind, plain func(T, T) (T, error), gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := smoothPropagate(k, plain, []T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// IsentropicTemperatureRatioU is IsentropicTemperatureRatio with a standard deviation.
func IsentropicTemperatureRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kIsenT, IsentropicTemperatureRatio[T], gamma, mach)
}

// IsentropicTemperatureRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func IsentropicTemperatureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kIsenT, IsentropicTemperatureRatio[T], values, stdDevs, corr)
}

// IsentropicPressureRatioU is IsentropicPressureRatio with a standard deviation.
func IsentropicPressureRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kIsenP, IsentropicPressureRatio[T], gamma, mach)
}

// IsentropicPressureRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func IsentropicPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kIsenP, IsentropicPressureRatio[T], values, stdDevs, corr)
}

// IsentropicDensityRatioU is IsentropicDensityRatio with a standard deviation.
func IsentropicDensityRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kIsenRho, IsentropicDensityRatio[T], gamma, mach)
}

// IsentropicDensityRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func IsentropicDensityRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kIsenRho, IsentropicDensityRatio[T], values, stdDevs, corr)
}

// IsentropicAreaRatioU is IsentropicAreaRatio with a standard deviation.
func IsentropicAreaRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kIsenA, IsentropicAreaRatio[T], gamma, mach)
}

// IsentropicAreaRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func IsentropicAreaRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kIsenA, IsentropicAreaRatio[T], values, stdDevs, corr)
}

// FannoTemperatureRatioU is FannoTemperatureRatio with a standard deviation.
func FannoTemperatureRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kFannoT, FannoTemperatureRatio[T], gamma, mach)
}

// FannoTemperatureRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func FannoTemperatureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kFannoT, FannoTemperatureRatio[T], values, stdDevs, corr)
}

// FannoPressureRatioU is FannoPressureRatio with a standard deviation.
func FannoPressureRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kFannoP, FannoPressureRatio[T], gamma, mach)
}

// FannoPressureRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func FannoPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kFannoP, FannoPressureRatio[T], values, stdDevs, corr)
}

// FannoDensityRatioU is FannoDensityRatio with a standard deviation.
func FannoDensityRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kFannoRho, FannoDensityRatio[T], gamma, mach)
}

// FannoDensityRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func FannoDensityRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kFannoRho, FannoDensityRatio[T], values, stdDevs, corr)
}

// FannoVelocityRatioU is FannoVelocityRatio with a standard deviation.
func FannoVelocityRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kFannoV, FannoVelocityRatio[T], gamma, mach)
}

// FannoVelocityRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func FannoVelocityRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kFannoV, FannoVelocityRatio[T], values, stdDevs, corr)
}

// NormalShockMachU is NormalShockMach with a standard deviation.
func NormalShockMachU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kNsM, NormalShockMach[T], gamma, mach)
}

// NormalShockMachPropagate takes slices [gamma, mach] and an optional correlation matrix.
func NormalShockMachPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kNsM, NormalShockMach[T], values, stdDevs, corr)
}

// NormalShockPressureRatioU is NormalShockPressureRatio with a standard deviation.
func NormalShockPressureRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kNsP, NormalShockPressureRatio[T], gamma, mach)
}

// NormalShockPressureRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func NormalShockPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kNsP, NormalShockPressureRatio[T], values, stdDevs, corr)
}

// NormalShockDensityRatioU is NormalShockDensityRatio with a standard deviation.
func NormalShockDensityRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kNsRho, NormalShockDensityRatio[T], gamma, mach)
}

// NormalShockDensityRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func NormalShockDensityRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kNsRho, NormalShockDensityRatio[T], values, stdDevs, corr)
}

// NormalShockTemperatureRatioU is NormalShockTemperatureRatio with a standard deviation.
func NormalShockTemperatureRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kNsT, NormalShockTemperatureRatio[T], gamma, mach)
}

// NormalShockTemperatureRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func NormalShockTemperatureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kNsT, NormalShockTemperatureRatio[T], values, stdDevs, corr)
}

// RayleighPressureRatioU is RayleighPressureRatio with a standard deviation.
func RayleighPressureRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kRayP, RayleighPressureRatio[T], gamma, mach)
}

// RayleighPressureRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func RayleighPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kRayP, RayleighPressureRatio[T], values, stdDevs, corr)
}

// RayleighDensityRatioU is RayleighDensityRatio with a standard deviation.
func RayleighDensityRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kRayRho, RayleighDensityRatio[T], gamma, mach)
}

// RayleighDensityRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func RayleighDensityRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kRayRho, RayleighDensityRatio[T], values, stdDevs, corr)
}

// RayleighVelocityRatioU is RayleighVelocityRatio with a standard deviation.
func RayleighVelocityRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kRayV, RayleighVelocityRatio[T], gamma, mach)
}

// RayleighVelocityRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func RayleighVelocityRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kRayV, RayleighVelocityRatio[T], values, stdDevs, corr)
}

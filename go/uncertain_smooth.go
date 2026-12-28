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

// smoothTerms holds the shared sub-expressions of the gradients.
type smoothTerms = *smoothTermValues

// smoothTermValues stores the shared gradient inputs.
type smoothTermValues struct {
	v, g, m, t, tg, tm, c, gm1, gp1, r, dr float64
}

func newSmoothTerms(v, g, m float64) smoothTerms {
	return &smoothTermValues{
		v: v, g: g, m: m,
		t: 1 + (g-1)*m*m*0.5, tg: m * m * 0.5, tm: (g - 1) * m,
		c: g*0.5 + 0.5, gm1: g - 1, gp1: g + 1,
		r: 1 / (m * m), dr: -2 / (m * m * m),
	}
}

func gradIsenT(s smoothTerms) [2]float64 { return [2]float64{s.tg, s.tm} }

func gradIsenP(s smoothTerms) [2]float64 {
	a, da := s.g/s.gm1, -1/(s.gm1*s.gm1)
	return [2]float64{s.v * (da*math.Log(s.t) + a*s.tg/s.t), s.v * a * s.tm / s.t}
}

func gradIsenRho(s smoothTerms) [2]float64 {
	a, da := 1/s.gm1, -1/(s.gm1*s.gm1)
	return [2]float64{s.v * (da*math.Log(s.t) + a*s.tg/s.t), s.v * a * s.tm / s.t}
}

func gradIsenA(s smoothTerms) [2]float64 {
	m, gm1, gp1 := s.m, s.gm1, s.gp1
	d := gm1 * (m*m - 1) / gp1
	e := gp1 / (gm1 * 2)
	l := math.Log1p(d)
	return [2]float64{s.v * (-1/(gm1*gm1)*l + e*(m*m-1)*2/(gp1*gp1)/(1+d)), s.v * (e*2*gm1*m/gp1/(1+d) - 1/m)}
}

func gradFannoT(s smoothTerms) [2]float64 {
	return [2]float64{0.5/s.t - s.c*(s.m*s.m*0.5)/(s.t*s.t), -s.c * s.tm / (s.t * s.t)}
}

func gradFannoP(s smoothTerms) [2]float64 {
	return [2]float64{s.v * 0.5 * (0.5/s.c - s.m*s.m*0.5/s.t), s.v * (-0.5*s.tm/s.t - 1/s.m)}
}

func gradFannoRho(s smoothTerms) [2]float64 {
	return [2]float64{s.v * (0.25*s.m*s.m/s.t - 0.25/s.c), s.v * (0.5*s.tm/s.t - 1/s.m)}
}

func gradFannoV(s smoothTerms) [2]float64 {
	return [2]float64{s.v * (0.25/s.c - 0.25*s.m*s.m/s.t), math.Sqrt(s.c) / (s.t * math.Sqrt(s.t))}
}

func gradNsM(s smoothTerms) [2]float64 {
	n, dn := 2*s.r+s.gm1, 2*s.dr
	den := 2*s.g - s.gm1*s.r
	k := 1 / (2 * math.Sqrt(n/den))
	return [2]float64{k * (den - n*(2-s.r)) / (den * den), k * (dn*den + n*s.gm1*s.dr) / (den * den)}
}

func gradNsP(s smoothTerms) [2]float64 {
	return [2]float64{2 * (s.m*s.m - 1) / (s.gp1 * s.gp1), 4 * s.g * s.m / s.gp1}
}

func gradNsRho(s smoothTerms) [2]float64 {
	den := s.gm1 + 2*s.r
	return [2]float64{(2*s.r - 2) / (den * den), -s.gp1 * 2 * s.dr / (den * den)}
}

func gradNsT(s smoothTerms) [2]float64 {
	w := s.m*s.m - 1
	p := 1 + 2*s.g/s.gp1*w
	den := s.gm1 + 2*s.r
	rho := s.gp1 / den
	dpg, dpm := 2*w/(s.gp1*s.gp1), 4*s.g*s.m/s.gp1
	drg, drm := (2*s.r-2)/(den*den), -s.gp1*2*s.dr/(den*den)
	return [2]float64{(dpg*rho - p*drg) / (rho * rho), (dpm*rho - p*drm) / (rho * rho)}
}

func gradRayP(s smoothTerms) [2]float64 {
	den := 1 + s.g*s.m*s.m
	return [2]float64{1/den - s.gp1*s.m*s.m/(den*den), -s.gp1 * 2 * s.g * s.m / (den * den)}
}

func gradRayRho(s smoothTerms) [2]float64 {
	return [2]float64{(1 - s.r) / (s.gp1 * s.gp1), s.dr / s.gp1}
}

func gradRayV(s smoothTerms) [2]float64 {
	if s.m == 0 {
		return [2]float64{}
	}
	den := s.r + s.g
	return [2]float64{(s.r - 1) / (den * den), -s.gp1 * s.dr / (den * den)}
}

// smoothGradients maps each kind to its gradient.
var smoothGradients = [...]func(smoothTerms) [2]float64{
	kIsenT: gradIsenT, kIsenP: gradIsenP, kIsenRho: gradIsenRho, kIsenA: gradIsenA,
	kFannoT: gradFannoT, kFannoP: gradFannoP, kFannoRho: gradFannoRho, kFannoV: gradFannoV,
	kNsM: gradNsM, kNsP: gradNsP, kNsRho: gradNsRho, kNsT: gradNsT,
	kRayP: gradRayP, kRayRho: gradRayRho, kRayV: gradRayV,
}

// smoothGradient returns [d/dgamma, d/dmach] of function k with plain value v.
func smoothGradient(k smoothKind, v, g, m float64) [2]float64 {
	return smoothGradients[k](newSmoothTerms(v, g, m))
}

// smoothMachLimit is the lower limit of mach of function k.
func smoothMachLimit(k smoothKind) Limit {
	if k == kIsenA || k == kFannoP || k == kFannoRho || k == kRayRho {
		return Limit{Lo: 0, HasLo: true, LoOpen: true}
	}
	if k >= kNsM && k <= kNsT {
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
	in := []Measured[T]{{Value: values[0], StdDev: stdDevs[0]}, {Value: values[1], StdDev: stdDevs[1]}}
	lim := []Limit{{Lo: 1, HasLo: true, LoOpen: true}, smoothMachLimit(k)}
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

// FannoTotalPressureRatioU is FannoTotalPressureRatio with a standard deviation. The formula is the
// isentropic area ratio: at Mach 1 the value is 1 and the slope is 0.
func FannoTotalPressureRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	return smoothU(kIsenA, FannoTotalPressureRatio[T], gamma, mach)
}

// FannoTotalPressureRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func FannoTotalPressureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	return smoothPropagate(kIsenA, FannoTotalPressureRatio[T], values, stdDevs, corr)
}

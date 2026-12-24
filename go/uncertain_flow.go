package fluidcompressible

import "math"

// The uncertain forms of the Rayleigh temperature ratio and of the Prandtl-Meyer
// functions. Derivatives are exact and computed in float64. The plain Prandtl-Meyer
// angle changes its expression at sqrt(M²-1) = 1/2: the step of the value across that
// seam is computed at run time in the precision T.

const pmSeamX = 0.5

var gammaLimit = Limit{Lo: 1, HasLo: true, LoOpen: true}

// lenientGrad zeroes a slope that is not finite when its input has no deviation.
func lenientGrad[T Float](grad []float64, std []T) {
	for i, g := range grad {
		if !isFinite(g) && !(float64(std[i]) > 0) {
			grad[i] = 0
		}
	}
}

func measuredOf[T Float](values, std []T) []Measured[T] {
	in := make([]Measured[T], len(values))
	for i := range in {
		in[i] = Measured[T]{Value: values[i], StdDev: std[i]}
	}
	return in
}

func checkArity[T Float](values, std []T, n int, what string) error {
	if len(values) != n || len(std) != n {
		return &InvalidInputError{Name: "inputs", Reason: "must have " + what}
	}
	return nil
}

// RayleighTemperatureRatioU is RayleighTemperatureRatio with a standard deviation.
func RayleighTemperatureRatioU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := RayleighTemperatureRatioPropagate([]T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// RayleighTemperatureRatioPropagate takes slices [gamma, mach] and an optional correlation matrix.
func RayleighTemperatureRatioPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 2, "gamma and mach"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := RayleighTemperatureRatio(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	g, m := float64(values[0]), float64(values[1])
	grad := []float64{0, 0}
	if m != 0 {
		den := 1/m + g*m
		t := (g + 1) / den
		grad[0] = 2 * t * (1/den - (g+1)*m/(den*den))
		grad[1] = 2 * t * (-(g + 1) * (g - 1/(m*m)) / (den * den))
	}
	return Propagate(v, grad, measuredOf(values, stdDevs), corr, []string{"gamma", "mach"}, []Limit{gammaLimit, {Lo: 0, HasLo: true}})
}

// nuGrad returns [d nu/d gamma, d nu/d M] of the Prandtl-Meyer angle at mach >= 1.
func nuGrad(g, m float64) [2]float64 {
	x2 := (m - 1) * (m + 1)
	x := math.Sqrt(x2)
	k := (g + 1) / (g - 1)
	dk := -2 / ((g - 1) * (g - 1))
	dm := x / (m * (1 + (g-1)/2*m*m))
	var dg float64
	if x <= 0.5 {
		ik := 1 / k
		dik := -dk / (k * k)
		ikp, xp, sum := 1.0, x2*x, 0.0
		for n := 0; n < 200; n++ {
			nn := float64(n)
			term := -(nn + 1) * ikp * dik * xp / (2*nn + 3)
			sum += term
			if math.Abs(term) <= 1e-18*math.Abs(sum) {
				break
			}
			ikp *= ik
			xp = -xp * x2
		}
		dg = sum
	} else {
		rk := math.Sqrt(k)
		dg = (math.Atan(x/rk)/(2*rk) - x/(2*(k+x2))) * dk
	}
	return [2]float64{dg, dm}
}

// nuSeamStep is the step of PrandtlMeyerAngle across sqrt(M²-1) = 1/2, in the precision T.
func nuSeamStep[T Float](gamma T) float64 {
	k := (gamma + 1) / (gamma - 1)
	x := T(pmSeamX)
	rootK := sqrt(k)
	closed := T(rootK*atan(x/rootK)) - atan(x)
	return math.Abs(float64(prandtlMeyerSeries(k, x) - closed))
}

func pmSeamMach() float64 { return math.Sqrt(1.25) }

// nearPmSeam is true when mach is within 2 standard deviations (of x = sqrt(M²-1)) of the seam.
func nearPmSeam(mach, sdMach float64) bool {
	if !(sdMach > 0) || mach <= 1 {
		return false
	}
	x := math.Sqrt((mach - 1) * (mach + 1))
	return math.Abs(x-pmSeamX) <= 2*(mach/x*sdMach)
}

// applyCorner applies a one-sided step of the value near a seam of input name.
func applyCorner[T Float](p *Propagated[T], step float64, name string) error {
	grad := make([]float64, len(p.Gradient))
	for i, g := range p.Gradient {
		grad[i] = float64(g)
	}
	return ApplySeams(p, Seam{Input: name, Sides: []SeamSide{{Value: 0, Gradient: grad}, {Value: step, Gradient: grad}}})
}

func pmFinish[T Float](v T, grad []float64, values, std []T, corr [][]T, names []string, lim []Limit, seam func(*Propagated[T]) error) (Propagated[T], error) {
	lenientGrad(grad, std)
	p, err := Propagate(v, grad, measuredOf(values, std), corr, names, lim)
	if err != nil {
		return Propagated[T]{}, err
	}
	if err := seam(&p); err != nil {
		return Propagated[T]{}, err
	}
	return p, nil
}

// PrandtlMeyerAngleU is PrandtlMeyerAngle with a standard deviation.
func PrandtlMeyerAngleU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	p, err := PrandtlMeyerAnglePropagate([]T{gamma.Value, mach.Value}, []T{gamma.StdDev, mach.StdDev}, nil)
	return p.Output, err
}

// PrandtlMeyerAnglePropagate takes slices [gamma, mach] and an optional correlation matrix.
func PrandtlMeyerAnglePropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 2, "gamma and mach"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := PrandtlMeyerAngle(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	g := nuGrad(float64(values[0]), float64(values[1]))
	return pmFinish(v, g[:], values, stdDevs, corr, []string{"gamma", "mach"}, []Limit{gammaLimit, {Lo: 1, HasLo: true}}, func(p *Propagated[T]) error {
		if nearPmSeam(float64(values[1]), float64(stdDevs[1])) {
			return applyCorner(p, nuSeamStep(values[0]), "mach")
		}
		return nil
	})
}

// PrandtlMeyerMaxAngleU is PrandtlMeyerMaxAngle with a standard deviation.
func PrandtlMeyerMaxAngleU[T Float](gamma Measured[T]) (Uncertain[T], error) {
	p, err := PrandtlMeyerMaxAnglePropagate([]T{gamma.Value}, []T{gamma.StdDev}, nil)
	return p.Output, err
}

// PrandtlMeyerMaxAnglePropagate takes slices [gamma] and an optional correlation matrix.
func PrandtlMeyerMaxAnglePropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 1, "gamma"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := PrandtlMeyerMaxAngle(values[0])
	if err != nil {
		return Propagated[T]{}, err
	}
	gf := float64(values[0])
	k := (gf + 1) / (gf - 1)
	dk := -2 / ((gf - 1) * (gf - 1))
	grad := []float64{math.Pi / 2 * 0.5 / math.Sqrt(k) * dk}
	return Propagate(v, grad, measuredOf(values, stdDevs), corr, []string{"gamma"}, []Limit{gammaLimit})
}

// PrandtlMeyerMachU is PrandtlMeyerMach with a standard deviation.
func PrandtlMeyerMachU[T Float](gamma, nu Measured[T]) (Uncertain[T], error) {
	p, err := PrandtlMeyerMachPropagate([]T{gamma.Value, nu.Value}, []T{gamma.StdDev, nu.StdDev}, nil)
	return p.Output, err
}

// PrandtlMeyerMachPropagate takes slices [gamma, nu] and an optional correlation matrix.
func PrandtlMeyerMachPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 2, "gamma and nu"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := PrandtlMeyerMach(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	gf, mf := float64(values[0]), float64(v)
	grad := []float64{0, math.Inf(1)}
	if mf != 1 {
		n := nuGrad(gf, mf)
		grad = []float64{-n[0] / n[1], 1 / n[1]}
	}
	nuMax, err := PrandtlMeyerMaxAngle(values[0])
	if err != nil {
		return Propagated[T]{}, err
	}
	lim := []Limit{gammaLimit, {Lo: 0, HasLo: true, Hi: float64(nuMax), HasHi: true, HiOpen: true}}
	return pmFinish(v, grad, values, stdDevs, corr, []string{"gamma", "nu"}, lim, func(p *Propagated[T]) error {
		if nearPmSeam(mf, float64(p.Output.StdDev)) {
			return applyCorner(p, nuSeamStep(values[0])/nuGrad(gf, pmSeamMach())[1], "nu")
		}
		return nil
	})
}

// ExpansionFanMachU is ExpansionFanMach with a standard deviation.
func ExpansionFanMachU[T Float](gamma, mach, turn Measured[T]) (Uncertain[T], error) {
	p, err := ExpansionFanMachPropagate([]T{gamma.Value, mach.Value, turn.Value}, []T{gamma.StdDev, mach.StdDev, turn.StdDev}, nil)
	return p.Output, err
}

// ExpansionFanMachPropagate takes slices [gamma, mach, turn] and an optional correlation matrix.
func ExpansionFanMachPropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 3, "gamma, mach and turn"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := ExpansionFanMach(values[0], values[1], values[2])
	if err != nil {
		return Propagated[T]{}, err
	}
	gf, m1, m2 := float64(values[0]), float64(values[1]), float64(v)
	grad := []float64{0, 1, math.Inf(1)}
	d2 := nuGrad(gf, m2)[1]
	if m2 != 1 {
		n1, n2 := nuGrad(gf, m1), nuGrad(gf, m2)
		grad = []float64{(n1[0] - n2[0]) / n2[1], n1[1] / n2[1], 1 / n2[1]}
	}
	nuMax, err := PrandtlMeyerMaxAngle(values[0])
	if err != nil {
		return Propagated[T]{}, err
	}
	nuIn, err := PrandtlMeyerAngle(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	lim := []Limit{gammaLimit, {Lo: 1, HasLo: true}, {Lo: 0, HasLo: true, Hi: float64(nuMax - nuIn), HasHi: true, HiOpen: true}}
	return pmFinish(v, grad, values, stdDevs, corr, []string{"gamma", "mach", "turn"}, lim, func(p *Propagated[T]) error {
		s := 0.0
		if nearPmSeam(m1, float64(stdDevs[1])) {
			s += nuSeamStep(values[0]) / d2
		}
		if nearPmSeam(m2, float64(p.Output.StdDev)) {
			s += nuSeamStep(values[0]) / nuGrad(gf, pmSeamMach())[1]
		}
		if s > 0 {
			return applyCorner(p, s, "mach")
		}
		return nil
	})
}

// MachAngleU is MachAngle with a standard deviation.
func MachAngleU[T Float](mach Measured[T]) (Uncertain[T], error) {
	p, err := MachAnglePropagate([]T{mach.Value}, []T{mach.StdDev}, nil)
	return p.Output, err
}

// MachAnglePropagate takes slices [mach] and an optional correlation matrix.
func MachAnglePropagate[T Float](values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := checkArity(values, stdDevs, 1, "mach"); err != nil {
		return Propagated[T]{}, err
	}
	v, err := MachAngle(values[0])
	if err != nil {
		return Propagated[T]{}, err
	}
	mf := float64(values[0])
	grad := []float64{-1 / (mf * math.Sqrt((mf-1)*(mf+1)))}
	return pmFinish(v, grad, values, stdDevs, corr, []string{"mach"}, []Limit{{Lo: 1, HasLo: true}}, func(*Propagated[T]) error { return nil })
}

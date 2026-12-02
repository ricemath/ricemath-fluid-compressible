package fluidcompressible

import (
	"errors"
	"math"
)

func checkRayleighInverse[T Float](gamma, ratio T) error {
	if err := checkGamma(gamma); err != nil {
		return err
	}
	return checkNonNegative("ratio", ratio)
}

func rayleighBracket[T Float](regime Regime) (T, T, growth) {
	if regime == RegimeSubsonic {
		return 0, 1, growNo
	}
	return 1, 2, growUp
}

// RayleighMachFromTotalTemperatureRatio solves ratio=2*(gamma+1)*M^2*
// (1+(gamma-1)*M^2/2)/(1+gamma*M^2)^2 on regime (no unit).
// Errors: InvalidInputError for gamma not finite or <=1, then ratio not finite or <0;
// NoValueError outside [0,1] (subsonic) or ((gamma^2-1)/gamma^2,1] (supersonic),
// or a nonfinite result; NoConvergenceError at the solver step limit.
func RayleighMachFromTotalTemperatureRatio[T Float](gamma T, ratio T, regime Regime) (T, error) {
	if err := checkRayleighInverse(gamma, ratio); err != nil {
		return 0, err
	}
	if ratio == 1 {
		return value(T(1))
	}
	limit := ((gamma - 1) / gamma) * ((gamma + 1) / gamma)
	if ratio > 1 || (regime == RegimeSupersonic && ratio <= limit) {
		return 0, &NoValueError{Reason: "no Mach number of the branch gives the temperature ratio"}
	}
	if regime == RegimeSubsonic && ratio == 0 {
		return value(T(0))
	}
	f := func(m T) (T, error) { return RayleighTotalTemperatureRatio(gamma, m) }
	lo, hi, grow := rayleighBracket[T](regime)
	return finiteSolve(f, lo, hi, grow, ratio)
}

// RayleighMachFromTotalPressureRatio solves ratio=p*((2+(gamma-1)*M^2)/
// (gamma+1))^(gamma/(gamma-1)), p=(gamma+1)/(1+gamma*M^2), on regime (no unit).
// Errors: InvalidInputError for gamma not finite or <=1, then ratio not finite or <0;
// NoValueError for ratio<1, above the Mach-zero limit on the subsonic branch,
// or a nonfinite root; NoConvergenceError at the solver step limit.
func RayleighMachFromTotalPressureRatio[T Float](gamma T, ratio T, regime Regime) (T, error) {
	if err := checkRayleighInverse(gamma, ratio); err != nil {
		return 0, err
	}
	if ratio == 1 {
		return value(T(1))
	}
	if ratio < 1 {
		return 0, &NoValueError{Reason: "the total pressure ratio must be at least 1"}
	}
	if regime == RegimeSubsonic && rayleighAboveMachZero(gamma, ratio) {
		return 0, &NoValueError{Reason: "no Mach number of the branch gives the total pressure ratio"}
	}
	lo, hi, grow := rayleighBracket[T](regime)
	f := func(m T) (T, error) { return rayleighTotalPressureAt(gamma, m) }
	mach, err := solveMonotone(f, lo, hi, grow, ratio)
	var noValue *NoValueError
	if errors.As(err, &noValue) && regime == RegimeSubsonic {
		return value(T(0))
	}
	if err != nil {
		return 0, err
	}
	return value(mach)
}

// RayleighMachFromPressureRatio returns M=sqrt(((gamma+1)/ratio-1)/gamma) (no unit).
// Errors: InvalidInputError for gamma not finite or <=1, then ratio not finite or <0;
// NoValueError for ratio zero, above the exact gamma+1 endpoint, or a nonfinite result.
func RayleighMachFromPressureRatio[T Float](gamma T, ratio T) (T, error) {
	if err := checkRayleighInverse(gamma, ratio); err != nil {
		return 0, err
	}
	limit := rayleighTwoSum(gamma, T(1))
	if ratio == 0 || ratio > limit.hi || (ratio == limit.hi && limit.lo < 0) {
		return 0, &NoValueError{Reason: "no finite Mach number gives the pressure ratio"}
	}
	return value(sqrt(((gamma+1)/ratio - 1) / gamma))
}

// rayleighPair represents hi+lo, retaining the rounding error for endpoint comparisons.
type rayleighPair[T Float] struct{ hi, lo T }

func rayleighTwoSum[T Float](a, b T) rayleighPair[T] {
	s := a + b
	v := s - a
	return rayleighPair[T]{s, (a - (s - v)) + (b - v)}
}

func rayleighSplit[T Float](x T) rayleighPair[T] {
	factor := choose(is32[T](), T(4097), T(134217729))
	c := factor * x
	hi := c - (c - x)
	return rayleighPair[T]{hi, x - hi}
}

func rayleighTwoProd[T Float](a, b T) rayleighPair[T] {
	p := a * b
	aa, bb := rayleighSplit(a), rayleighSplit(b)
	return rayleighPair[T]{p, T(T(T(aa.hi*bb.hi)-p)+T(aa.hi*bb.lo)+T(aa.lo*bb.hi)) + T(aa.lo*bb.lo)}
}

func rayleighAdd[T Float](x, y rayleighPair[T]) rayleighPair[T] {
	s := rayleighTwoSum(x.hi, y.hi)
	e := s.lo + (x.lo + y.lo)
	return rayleighTwoSum(s.hi, e)
}

func rayleighSub[T Float](x, y rayleighPair[T]) rayleighPair[T] {
	return rayleighAdd(x, rayleighPair[T]{-y.hi, -y.lo})
}

func rayleighMul[T Float](x, y rayleighPair[T]) rayleighPair[T] {
	p := rayleighTwoProd(x.hi, y.hi)
	e := p.lo + (T(x.hi*y.lo) + T(x.lo*y.hi))
	return rayleighTwoSum(p.hi, e)
}

func rayleighDiv[T Float](x, y rayleighPair[T]) rayleighPair[T] {
	q := x.hi / y.hi
	r := rayleighSub(x, rayleighMul(rayleighPair[T]{q, 0}, y))
	return rayleighTwoSum(q, r.hi/y.hi)
}

// log(1+x)=2*atanh(x/(x+2)), reducing x until it is at most 1/2.
func rayleighLog1p[T Float](x rayleighPair[T]) rayleighPair[T] {
	var k T
	for steps := 0; x.hi > 0.5; steps++ {
		x = rayleighMul(rayleighSub(x, rayleighPair[T]{1, 0}), rayleighPair[T]{0.5, 0})
		k++
		if steps >= 4096 {
			break
		}
	}
	z := rayleighDiv(x, rayleighAdd(x, rayleighPair[T]{2, 0}))
	sum := rayleighArtanhSeries(z)
	if k != 0 {
		ln2 := rayleighArtanhSeries(rayleighDiv(rayleighPair[T]{1, 0}, rayleighPair[T]{3, 0}))
		sum = rayleighAdd(sum, rayleighMul(ln2, rayleighPair[T]{k, 0}))
	}
	return sum
}

func rayleighArtanhSeries[T Float](z rayleighPair[T]) rayleighPair[T] {
	z2 := rayleighMul(z, z)
	term, sum := z, z
	odd := T(1)
	stop := epsilon[T]() * epsilon[T]()
	for range 40 {
		term = rayleighMul(term, z2)
		odd += 2
		piece := rayleighDiv(term, rayleighPair[T]{odd, 0})
		sum = rayleighAdd(sum, piece)
		if abs(piece.hi) <= abs(sum.hi)*stop {
			break
		}
	}
	return rayleighAdd(sum, sum)
}

func rayleighExp[T Float](x rayleighPair[T]) rayleighPair[T] {
	term := rayleighPair[T]{1, 0}
	sum := term
	var n T
	stop := epsilon[T]() * epsilon[T]()
	for range 60 {
		n++
		term = rayleighDiv(rayleighMul(term, x), rayleighPair[T]{n, 0})
		sum = rayleighAdd(sum, term)
		if abs(term.hi) <= abs(sum.hi)*stop {
			break
		}
	}
	return sum
}

// Compare against the exact Mach-zero limit, 2*exp(-log1p(u)/(2*u)), u=(gamma-1)/2.
func rayleighAboveMachZero[T Float](gamma, ratio T) bool {
	u := rayleighMul(rayleighSub(rayleighPair[T]{gamma, 0}, rayleighPair[T]{1, 0}), rayleighPair[T]{0.5, 0})
	s := rayleighDiv(rayleighLog1p(u), rayleighAdd(u, u))
	p0 := rayleighMul(rayleighPair[T]{2, 0}, rayleighExp(rayleighPair[T]{-s.hi, -s.lo}))
	return ratio > p0.hi || (ratio == p0.hi && p0.lo < 0)
}

func rayleighTotalPressureAt[T Float](gamma, mach T) (T, error) {
	v, err := RayleighTotalPressureRatio(gamma, mach)
	var noValue *NoValueError
	if errors.As(err, &noValue) {
		return choose(is32[T](), T(math.MaxFloat32), fromF64[T](math.MaxFloat64)), nil
	}
	return v, err
}

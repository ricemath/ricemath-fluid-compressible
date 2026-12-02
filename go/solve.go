package fluidcompressible

type growth uint8

const (
	growNo growth = iota
	growUp
	growDown
	growthSteps = 2200
	refineSteps = 200
)

func inside[T Float](a, b, target T) bool {
	return (a <= target && target <= b) || (b <= target && target <= a)
}

func solverNoValue() error { return &NoValueError{Reason: "no value of the branch gives the target"} }

type bracket[T Float] struct{ lo, hi, fLo, fHi T }

func growBracket[T Float](f func(T) (T, error), lo, hi T, grow growth, target T) (bracket[T], error) {
	b := bracket[T]{lo: lo, hi: hi}
	var err error
	b.fLo, err = f(lo)
	if err != nil {
		return b, err
	}
	b.fHi, err = f(hi)
	if err != nil {
		return b, err
	}
	for steps := 1; !inside(b.fLo, b.fHi, target); steps++ {
		if grow == growNo || steps > growthSteps {
			return b, solverNoValue()
		}
		if grow == growUp {
			b.lo, b.fLo = b.hi, b.fHi
			b.hi *= 2
			if !isFinite(b.hi) {
				return b, solverNoValue()
			}
			b.fHi, err = f(b.hi)
		} else {
			b.hi, b.fHi = b.lo, b.fLo
			b.lo *= 0.5
			if b.lo == 0 {
				return b, solverNoValue()
			}
			b.fLo, err = f(b.lo)
		}
		if err != nil {
			return b, err
		}
	}
	return b, nil
}

func bracketSmall[T Float](lo, hi T) bool {
	return hi-lo <= 2*epsilon[T]()*fmax(abs(lo), abs(hi))
}

// solveMonotone grows a bracket, then uses safeguarded Illinois refinement.
func solveMonotone[T Float](f func(T) (T, error), lo, hi T, grow growth, target T) (T, error) {
	b, err := growBracket(f, lo, hi, grow, target)
	if err != nil {
		return 0, err
	}
	lo, hi = b.lo, b.hi
	if b.fLo == target {
		return lo, nil
	}
	if b.fHi == target {
		return hi, nil
	}
	gLo, gHi := b.fLo-target, b.fHi-target
	wLo, wHi := gLo, gHi
	loNegative := gLo < 0
	lastEnd := 0
	widths := [2]T{hi - lo, hi - lo}
	for step := 0; step < refineSteps; step++ {
		width := hi - lo
		if bracketSmall(lo, hi) {
			break
		}
		x := hi - T(wHi*(width/(wHi-wLo)))
		if x <= lo || x >= hi || isNaN(x) || width > T(0.5)*widths[0] {
			x = lo + T(width*0.5)
		}
		widths = [2]T{widths[1], width}
		if x <= lo || x >= hi {
			break
		}
		fx, e := f(x)
		if e != nil {
			return 0, e
		}
		if fx == target {
			return x, nil
		}
		gx := fx - target
		if (gx < 0) == loNegative {
			lo, gLo, wLo = x, gx, gx
			if lastEnd == -1 {
				wHi *= 0.5
			}
			lastEnd = -1
		} else {
			hi, gHi, wHi = x, gx, gx
			if lastEnd == 1 {
				wLo *= 0.5
			}
			lastEnd = 1
		}
		if bracketSmall(lo, hi) {
			return choose(abs(gLo) <= abs(gHi), lo, hi), nil
		}
	}
	if bracketSmall(lo, hi) || lo+T((hi-lo)*0.5) <= lo {
		return choose(abs(gLo) <= abs(gHi), lo, hi), nil
	}
	return 0, &NoConvergenceError{Reason: "the bracketing solver reached its step limit"}
}

func finiteSolve[T Float](f func(T) (T, error), lo, hi T, grow growth, target T) (T, error) {
	mach, err := solveMonotone(f, lo, hi, grow, target)
	if err != nil {
		return 0, err
	}
	return value(mach)
}

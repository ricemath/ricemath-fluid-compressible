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

type bracket[T Float] struct{ x, y [2]T }

func growBracket[T Float](f func(T) (T, error), lo, hi T, grow growth, target T) (bracket[T], error) {
	b := bracket[T]{x: [2]T{lo, hi}}
	for i := range b.x {
		y, err := f(b.x[i])
		if err != nil {
			return b, err
		}
		b.y[i] = y
	}
	side := choose(grow == growUp, 1, 0)
	for steps := 1; !inside(b.y[0], b.y[1], target); steps++ {
		if grow == growNo || steps > growthSteps {
			return b, solverNoValue()
		}
		b.x[1-side], b.y[1-side] = b.x[side], b.y[side]
		b.x[side] *= choose(grow == growUp, T(2), T(0.5))
		if !isFinite(b.x[side]) || b.x[side] == 0 {
			return b, solverNoValue()
		}
		y, err := f(b.x[side])
		if err != nil {
			return b, err
		}
		b.y[side] = y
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
	xEnds := b.x
	if b.y[0] == target {
		return xEnds[0], nil
	}
	if b.y[1] == target {
		return xEnds[1], nil
	}
	g := [2]T{b.y[0] - target, b.y[1] - target}
	w := g
	loNegative := g[0] < 0
	lastEnd := -1
	widths := [2]T{xEnds[1] - xEnds[0], xEnds[1] - xEnds[0]}
	for step := 0; step < refineSteps; step++ {
		width := xEnds[1] - xEnds[0]
		if bracketSmall(xEnds[0], xEnds[1]) {
			break
		}
		x := xEnds[1] - T(w[1]*(width/(w[1]-w[0])))
		if x <= xEnds[0] || x >= xEnds[1] || isNaN(x) || width > T(0.5)*widths[0] {
			x = xEnds[0] + T(width*0.5)
		}
		widths = [2]T{widths[1], width}
		if x <= xEnds[0] || x >= xEnds[1] {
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
		side := choose((gx < 0) == loNegative, 0, 1)
		xEnds[side] = x
		g[side], w[side] = gx, gx
		if lastEnd == side {
			w[1-side] *= 0.5
		}
		lastEnd = side
	}
	if bracketSmall(xEnds[0], xEnds[1]) || xEnds[0]+T((xEnds[1]-xEnds[0])*0.5) <= xEnds[0] {
		return choose(abs(g[0]) <= abs(g[1]), xEnds[0], xEnds[1]), nil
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

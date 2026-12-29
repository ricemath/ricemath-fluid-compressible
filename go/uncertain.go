package fluidcompressible

import (
	"errors"
	"math"
)

// Measured is one measured number: a value and its standard deviation.
type Measured[T Float] struct{ Value, StdDev T }

// NewMeasured returns a measured number. It returns a *BadStdDevError when std is negative, infinite or NaN.
// The value is not checked here: the function that receives it checks its range.
func NewMeasured[T Float](value, std T) (Measured[T], error) {
	if !isFinite(std) || std < 0 {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{Value: value, StdDev: std}, nil
}

// Exact returns a number with no uncertainty.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// Error sentinels of the uncertain forms, for errors.Is.
var (
	ErrBadStdDev      = errors.New("bad std_dev")
	ErrBadCorrelation = errors.New("bad correlation")
	ErrUnavailable    = errors.New("unavailable")
)

// BadStdDevError reports a standard deviation that is negative, infinite or NaN (Input empty when unknown).
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is ErrBadStdDev.
func (*BadStdDevError) Is(target error) bool { return target == ErrBadStdDev }

// BadCorrelationError reports a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrBadCorrelation.
func (*BadCorrelationError) Is(target error) bool { return target == ErrBadCorrelation }

// UnavailableError reports an output that has no correct standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrUnavailable.
func (*UnavailableError) Is(target error) bool { return target == ErrUnavailable }

// WarningKind is the kind of a warning.
type WarningKind string

// NearLimit marks a nominal value plus or minus 2 standard deviations that leaves the range of an input.
const NearLimit WarningKind = "near_limit"

// Warning is a note on a result that is still complete.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String returns "near_limit: <input>".
func (w Warning) String() string { return string(w.Kind) + ": " + w.Input }

// Uncertain is a result with its standard deviation.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
}

// Field is one output of a function with more outputs. When Err is not nil the
// Value and StdDev are NaN and Err is an *UnavailableError.
type Field[T Float] struct {
	Uncertain[T]
	Err error
}

// Propagated is a result with the full partial derivatives (also of an exact input).
type Propagated[T Float] struct {
	Output   Uncertain[T]
	Gradient []T
	std      []float64
	corr     [][]float64
}

// Limit is the range of one input. A zero Limit has no bound.
type Limit struct {
	Lo, Hi         float64
	HasLo, HasHi   bool
	LoOpen, HiOpen bool
}

func badCorr(reason string) error { return &BadCorrelationError{Reason: reason} }

func checkCorrelation(r [][]float64, n int) error {
	if len(r) != n {
		return badCorr("must be square with one row for each input")
	}
	for i := range r {
		if len(r[i]) != n {
			return badCorr("must be square with one row for each input")
		}
		if r[i][i] != 1 {
			return badCorr("must have 1 on the diagonal")
		}
		for j := 0; j < i; j++ {
			if !isFinite(r[i][j]) || r[i][j] != r[j][i] {
				return badCorr("must be symmetric and finite")
			}
		}
	}
	const tol = 1e-12
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := r[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -tol {
			return badCorr("must be positive semidefinite")
		}
		for i := j + 1; i < n; i++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			if d <= tol {
				if math.Abs(s) > 1e-9 {
					return badCorr("must be positive semidefinite")
				}
			} else {
				l[i][j] = s / math.Sqrt(d)
			}
		}
		if d > tol {
			l[j][j] = math.Sqrt(d)
		}
	}
	return nil
}

func toF64s[T Float](x []T) []float64 {
	out := make([]float64, len(x))
	for i, v := range x {
		out[i] = float64(v)
	}
	return out
}

func variance(grad, u []float64, r [][]float64) float64 {
	var v float64
	for i := range grad {
		if u[i] == 0 {
			continue
		}
		for j := range grad {
			if u[j] == 0 {
				continue
			}
			rij := 0.0
			switch {
			case r != nil:
				rij = r[i][j]
			case i == j:
				rij = 1
			}
			v += grad[i] * grad[j] * u[i] * u[j] * rij
		}
	}
	return v
}

// Propagate is the shared tail of every propagation: it validates the standard
// deviations and the correlation matrix (nil means identity), forms sqrt(g' C g)
// and the range warning, and rounds once to T. limits and names may be nil.
// A gradient entry that is not finite and belongs to an input with a standard
// deviation gives an *UnavailableError.
func Propagate[T Float](value T, grad []float64, in []Measured[T], corr [][]T, names []string, limits []Limit) (Propagated[T], error) {
	n := len(in)
	if len(grad) != n {
		return Propagated[T]{}, &InvalidInputError{Name: "gradient", Reason: "must have one entry for each input"}
	}
	name := func(i int) string {
		if i < len(names) {
			return names[i]
		}
		return ""
	}
	u, r, err := checkInputs(in, corr, name)
	if err != nil {
		return Propagated[T]{}, err
	}
	for i, g := range grad {
		if !isFinite(g) && u[i] > 0 {
			return Propagated[T]{}, &UnavailableError{Reason: "the derivative is not finite"}
		}
	}
	sd := math.Sqrt(math.Max(variance(grad, u, r), 0))
	if math.IsInf(sd, 0) || math.IsNaN(sd) {
		return Propagated[T]{}, &UnavailableError{Reason: "the standard deviation is not finite"}
	}
	p := Propagated[T]{Output: Uncertain[T]{Value: value, StdDev: T(sd)}, std: u, corr: r}
	p.Gradient = make([]T, n)
	for i, g := range grad {
		p.Gradient[i] = T(g)
	}
	if w := rangeWarning(in, u, limits, name); w != nil {
		p.Output.Warning = w
	}
	return p, nil
}

// checkInputs validates the standard deviations and the correlation matrix.
func checkInputs[T Float](in []Measured[T], corr [][]T, name func(int) string) (u []float64, r [][]float64, err error) {
	u = make([]float64, len(in))
	for i, m := range in {
		if !isFinite(m.StdDev) || m.StdDev < 0 {
			return nil, nil, &BadStdDevError{Input: name(i)}
		}
		u[i] = float64(m.StdDev)
	}
	if corr == nil {
		return u, nil, nil
	}
	r = make([][]float64, len(corr))
	for i := range corr {
		r[i] = toF64s(corr[i])
	}
	if correlationErr := checkCorrelation(r, len(in)); correlationErr != nil {
		return nil, nil, correlationErr
	}
	return u, r, nil
}

// rangeWarning returns a near_limit warning for the first input whose interval leaves its range.
func rangeWarning[T Float](in []Measured[T], u []float64, limits []Limit, name func(int) string) *Warning {
	for i := range in {
		if i >= len(limits) || !(u[i] > 0) {
			continue
		}
		v, l := float64(in[i].Value), limits[i]
		low, high := v-2*u[i], v+2*u[i]
		below := l.HasLo && (low < l.Lo || (l.LoOpen && low == l.Lo))
		above := l.HasHi && (high > l.Hi || (l.HiOpen && high == l.Hi))
		if below || above {
			return &Warning{Kind: NearLimit, Input: name(i)}
		}
	}
	return nil
}

// Seam describes a change of expression within 2 standard deviations of an input.
type Seam struct {
	Input string
	Sides []SeamSide
}

// SeamSide is one combination of sides of the seams: the value and the full gradient there.
type SeamSide struct {
	Value    float64
	Gradient []float64
}

// ApplySeams compares the combinations of sides at run time. s is the largest
// difference of the values; u is the largest deviation propagated with the whole
// gradient of any combination. For s at most 0.01 u the result keeps its value,
// carries near_limit, has deviation u + s and the whole gradient scaled by
// (u + s)/u when u is positive. A larger s returns an *UnavailableError and p is unchanged.
func ApplySeams[T Float](p *Propagated[T], seams ...Seam) error {
	if len(seams) == 0 {
		return nil
	}
	u, s, input := float64(p.Output.StdDev), 0.0, ""
	for _, sm := range seams {
		if input == "" {
			input = sm.Input
		}
		for i, a := range sm.Sides {
			if len(a.Gradient) != len(p.std) {
				return &InvalidInputError{Name: "seam", Reason: "gradient must have one entry for each input"}
			}
			u = math.Max(u, math.Sqrt(math.Max(variance(a.Gradient, p.std, p.corr), 0)))
			for _, b := range sm.Sides[i+1:] {
				s = math.Max(s, math.Abs(a.Value-b.Value))
			}
		}
	}
	if s > 0.01*u {
		return &UnavailableError{Reason: "the formula changes within 2 standard deviations and the value jumps"}
	}
	if p.Output.Warning == nil {
		p.Output.Warning = &Warning{Kind: NearLimit, Input: input}
	}
	if s > 0 {
		p.Output.StdDev = T(u + s)
		if u > 0 {
			for i, g := range p.Gradient {
				p.Gradient[i] = T(float64(g) * (u + s) / u)
			}
		}
	}
	return nil
}

// Fields resolves the outputs of a function with several outputs. An output whose
// error is an *UnavailableError becomes a Field with NaN and Err; any other error
// (bad std_dev, bad correlation, plain error) is returned as the function error.
// When every output is unavailable the first error is returned.
func Fields[T Float](all []Propagated[T], errs []error) ([]Field[T], error) {
	if len(all) != len(errs) {
		return nil, &InvalidInputError{Name: "outputs", Reason: "must have one result for each output"}
	}
	out := make([]Field[T], len(errs))
	nan := T(math.NaN())
	available := 0
	var first error
	for i, e := range errs {
		if e == nil {
			out[i] = Field[T]{Uncertain: all[i].Output}
			available++
			continue
		}
		var ua *UnavailableError
		if !errors.As(e, &ua) {
			return nil, e
		}
		if first == nil {
			first = e
		}
		out[i] = Field[T]{Uncertain: Uncertain[T]{Value: nan, StdDev: nan}, Err: e}
	}
	if available == 0 && first != nil {
		return nil, first
	}
	return out, nil
}

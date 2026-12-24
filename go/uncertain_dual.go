package fluidcompressible

import "math"

// dual is a value with up to four partial derivatives, used to differentiate a formula
// exactly. All of the work is in float64.
type dual struct {
	v float64
	d [5]float64
}

func dconst(v float64) dual { return dual{v: v} }

func dvar(v float64, i int) dual {
	r := dual{v: v}
	r.d[i] = 1
	return r
}

func (a dual) add(b dual) dual {
	r := dual{v: a.v + b.v}
	for i := range r.d {
		r.d[i] = a.d[i] + b.d[i]
	}
	return r
}

func (a dual) sub(b dual) dual {
	r := dual{v: a.v - b.v}
	for i := range r.d {
		r.d[i] = a.d[i] - b.d[i]
	}
	return r
}

func (a dual) mul(b dual) dual {
	r := dual{v: a.v * b.v}
	for i := range r.d {
		r.d[i] = a.d[i]*b.v + a.v*b.d[i]
	}
	return r
}

func (a dual) div(b dual) dual {
	r := dual{v: a.v / b.v}
	for i := range r.d {
		r.d[i] = (a.d[i] - r.v*b.d[i]) / b.v
	}
	return r
}

func (a dual) addc(c float64) dual { a.v += c; return a }
func (a dual) subc(c float64) dual { a.v -= c; return a }

func (a dual) scale(c float64) dual {
	for i := range a.d {
		a.d[i] *= c
	}
	a.v *= c
	return a
}

func (a dual) apply(v, slope float64) dual {
	r := dual{v: v}
	for i := range r.d {
		r.d[i] = a.d[i] * slope
	}
	return r
}

func (a dual) sqrt() dual  { s := math.Sqrt(a.v); return a.apply(s, 0.5/s) }
func (a dual) ln() dual    { return a.apply(math.Log(a.v), 1/a.v) }
func (a dual) ln1p() dual  { return a.apply(math.Log1p(a.v), 1/(1+a.v)) }
func (a dual) exp() dual   { e := math.Exp(a.v); return a.apply(e, e) }
func (a dual) sin() dual   { return a.apply(math.Sin(a.v), math.Cos(a.v)) }
func (a dual) cos() dual   { return a.apply(math.Cos(a.v), -math.Sin(a.v)) }
func (a dual) tan() dual   { t := math.Tan(a.v); return a.apply(t, 1+t*t) }
func (a dual) atan() dual  { return a.apply(math.Atan(a.v), 1/(1+a.v*a.v)) }
func (a dual) recip() dual { return dconst(1).div(a) }

func (a dual) atan2(x dual) dual {
	den := a.v*a.v + x.v*x.v
	r := dual{v: math.Atan2(a.v, x.v)}
	for i := range r.d {
		r.d[i] = (x.v*a.d[i] - a.v*x.d[i]) / den
	}
	return r
}

func (a dual) expm1() dual { return a.apply(math.Expm1(a.v), math.Exp(a.v)) }

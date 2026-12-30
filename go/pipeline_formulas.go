package fluidcompressible

// PipelineFormula names a gas pipeline flow formula.
type PipelineFormula uint8

// The formulas, in the order of the Rust enum and of PipelineFlowAll.
const (
	PipelineWeymouth PipelineFormula = iota
	PipelinePanhandleA
	PipelinePanhandleB
	PipelineSpitzglassHigh
	PipelineOliphant
	PipelineFritzsche
	PipelineMuller
	PipelineIgt
)

// PipelineInput holds the inputs in SI units: sg (gas density relative to air), tAvg (K), length (m),
// diameter (m), p1 and p2 (Pa), zAvg, efficiency, viscosity (Pa s), tStd (K) and pStd (Pa).
type PipelineInput[T Float] struct {
	SG, TAvg, Length, Diameter, P1, P2      T
	ZAvg, Efficiency, Viscosity, TStd, PStd T
}

// NewPipelineInput returns an input with the defaults: tStd 288.7 K, pStd 101325 Pa, zAvg 1, efficiency 1, viscosity 1e-5 Pa s.
func NewPipelineInput[T Float](sg, tAvg, length, diameter, p1, p2 T) PipelineInput[T] {
	return PipelineInput[T]{
		SG: sg, TAvg: tAvg, Length: length, Diameter: diameter, P1: p1, P2: p2,
		ZAvg: 1, Efficiency: 1, Viscosity: fromF64[T](1e-5), TStd: fromF64[T](288.7), PStd: fromF64[T](101325),
	}
}

type pipePar struct {
	c, a, n, sg, mu float64
	usesZ           bool
	kind            uint8
	d               float64
}

func pipeParOf(f PipelineFormula) pipePar {
	switch f {
	case PipelineWeymouth:
		return pipePar{137.32958, 1, 0.5, 0.5, 0, true, 0, 2.667}
	case PipelinePanhandleA:
		return pipePar{158.02053, 1.0788, 0.5394, 0.5394 * 0.8539, 0, true, 0, 2.6182}
	case PipelinePanhandleB:
		return pipePar{152.88116, 1.02, 0.51, 0.51 * 0.961, 0, true, 0, 2.53}
	case PipelineSpitzglassHigh:
		return pipePar{125.1060, 1, 0.5, 0.5, 0, true, 1, 2.5}
	case PipelineOliphant:
		return pipePar{84.5872, 1, 0.5, 0.5, 0, false, 2, 2.5}
	case PipelineFritzsche:
		return pipePar{93.5, 1, 0.538, 0.538 * 0.8587, 0, true, 0, 2.69}
	case PipelineMuller:
		return pipePar{15.7743, 1, 0.575, 0.425, 0.15, true, 0, 2.725}
	case PipelineIgt:
		return pipePar{24.6241, 1, 5.0 / 9.0, 4.0 / 9.0, 1.0 / 9.0, true, 0, 8.0 / 3.0}
	}
	return pipePar{24.6241, 1, 5.0 / 9.0, 4.0 / 9.0, 1.0 / 9.0, true, 0, 8.0 / 3.0}
}

func pipePw[T Float](x T, y float64) T { return exp(fromF64[T](y) * ln(x)) }

func pipeGOfD[T Float](p pipePar, d T) T {
	switch p.kind {
	case 1:
		h := 1 + fromF64[T](0.09144)/d + T(fromF64[T](150.0/127.0)*d)
		return pipePw(d, 2.5) / sqrt(h)
	case 2:
		return pipePw(d, 2.5) + T(fromF64[T](0.20915)*pipePw(d, 3))
	}
	return pipePw(d, p.d)
}

func pipeCore[T Float](f PipelineFormula, i PipelineInput[T], dp2, l, d T) (T, error) {
	p := pipeParOf(f)
	den := T(l * i.TAvg)
	if p.usesZ {
		den = T(den * i.ZAvg)
	}
	q := T(fromF64[T](p.c)*i.Efficiency) * pipePw(i.TStd/i.PStd, p.a) * pipePw(dp2/den, p.n) / pipePw(i.SG, p.sg) * pipeGOfD(p, d)
	if p.mu != 0 {
		q /= pipePw(i.Viscosity, p.mu)
	}
	return value(q)
}

const (
	pipeSkipP1 = 1 << iota
	pipeSkipP2
	pipeSkipL
	pipeSkipD
)

func pipeCheck[T Float](f PipelineFormula, i PipelineInput[T], skip uint8) error {
	type nv struct {
		n string
		v T
		s uint8
	}
	list := []nv{
		{"sg", i.SG, 0},
		{"t_avg", i.TAvg, 0},
		{"length", i.Length, pipeSkipL},
		{"diameter", i.Diameter, pipeSkipD},
		{"p1", i.P1, pipeSkipP1},
		{"p2", i.P2, pipeSkipP2},
		{"z_avg", i.ZAvg, 0},
		{"efficiency", i.Efficiency, 0},
	}
	if pipeParOf(f).mu != 0 {
		list = append(list, nv{"viscosity", i.Viscosity, 0})
	}
	list = append(list, nv{"t_std", i.TStd, 0}, nv{"p_std", i.PStd, 0})
	for _, e := range list {
		if skip&e.s == 0 {
			if err := checkPositive(e.n, e.v); err != nil {
				return err
			}
		}
	}
	// A formula or a solve may ignore a field, but NaN is never a valid input.
	for _, e := range []nv{{"length", i.Length, 0}, {"diameter", i.Diameter, 0}, {"p1", i.P1, 0}, {"p2", i.P2, 0}, {"viscosity", i.Viscosity, 0}} {
		if e.v != e.v {
			return &InvalidInputError{Name: e.n, Reason: "must not be NaN"}
		}
	}
	if skip&(pipeSkipP1|pipeSkipP2) == 0 {
		return check("p2", "must be less than p1", i.P2 < i.P1)
	}
	return nil
}

func pipeDP2[T Float](i PipelineInput[T]) T { return T(i.P1-i.P2) * (i.P1 + i.P2) }

// PipelineFlow returns the volume flow (m^3/s at the standard state) of the named formula.
// InvalidInputError: an input not finite and above 0, or p2 not below p1.
func PipelineFlow[T Float](f PipelineFormula, i PipelineInput[T]) (T, error) {
	if err := pipeCheck(f, i, 0); err != nil {
		return 0, err
	}
	return pipeCore(f, i, pipeDP2(i), i.Length, i.Diameter)
}

// PipelineFlowAll returns the eight flows in the order of the PipelineFormula constants.
func PipelineFlowAll[T Float](i PipelineInput[T]) ([8]T, error) {
	var out [8]T
	if err := pipeCheck(PipelineMuller, i, 0); err != nil {
		return out, err
	}
	for k := range out {
		q, err := PipelineFlow(PipelineFormula(k), i)
		if err != nil {
			return [8]T{}, err
		}
		out[k] = q
	}
	return out, nil
}

func pipeDP2ForFlow[T Float](f PipelineFormula, i PipelineInput[T], q T) (T, error) {
	if err := checkPositive("q", q); err != nil {
		return 0, err
	}
	k, err := pipeCore(f, i, 1, i.Length, i.Diameter)
	if err != nil {
		return 0, err
	}
	return value(pipePw(q/k, 1/pipeParOf(f).n))
}

// PipelineInletPressure returns p1 (Pa) that gives the flow q at p2.
func PipelineInletPressure[T Float](f PipelineFormula, i PipelineInput[T], q T) (T, error) {
	if err := pipeCheck(f, i, pipeSkipP1); err != nil {
		return 0, err
	}
	dp2, err := pipeDP2ForFlow(f, i, q)
	if err != nil {
		return 0, err
	}
	return value(sqrt(T(i.P2*i.P2) + dp2))
}

// PipelineOutletPressure returns p2 (Pa) that gives the flow q at p1. NoValueError: q above the flow at p2 = 0.
func PipelineOutletPressure[T Float](f PipelineFormula, i PipelineInput[T], q T) (T, error) {
	if err := pipeCheck(f, i, pipeSkipP2); err != nil {
		return 0, err
	}
	dp2, err := pipeDP2ForFlow(f, i, q)
	if err != nil {
		return 0, err
	}
	r := T(i.P1*i.P1) - dp2
	if r <= 0 {
		return 0, &NoValueError{Reason: "the flow is above the flow at zero outlet pressure"}
	}
	return value(sqrt(r))
}

// PipelineLength returns the length (m) that gives the flow q.
func PipelineLength[T Float](f PipelineFormula, i PipelineInput[T], q T) (T, error) {
	if err := pipeCheck(f, i, pipeSkipL); err != nil {
		return 0, err
	}
	if err := checkPositive("q", q); err != nil {
		return 0, err
	}
	k, err := pipeCore(f, i, pipeDP2(i), 1, i.Diameter)
	if err != nil {
		return 0, err
	}
	return value(pipePw(k/q, 1/pipeParOf(f).n))
}

// PipelineDiameter returns the inner diameter (m) that gives the flow q. NoValueError: none between 1e-4 m and 1e3 m.
func PipelineDiameter[T Float](f PipelineFormula, i PipelineInput[T], q T) (T, error) {
	if err := pipeCheck(f, i, pipeSkipD); err != nil {
		return 0, err
	}
	if err := checkPositive("q", q); err != nil {
		return 0, err
	}
	p := pipeParOf(f)
	dp2 := pipeDP2(i)
	if p.kind == 0 {
		k, err := pipeCore(f, i, dp2, i.Length, 1)
		if err != nil {
			return 0, err
		}
		return value(pipePw(q/k, 1/p.d))
	}
	lo, hi := fromF64[T](-9.210340371976182), fromF64[T](6.907755278982137)
	h := func(x T) (T, error) {
		v, err := pipeCore(f, i, dp2, i.Length, exp(x))
		return v - q, err
	}
	hl, err := h(lo)
	if err != nil {
		return 0, err
	}
	hh, err := h(hi)
	if err != nil {
		return 0, err
	}
	if hl > 0 || hh < 0 {
		return 0, &NoValueError{Reason: "no diameter between 1e-4 m and 1e3 m gives this flow"}
	}
	root, err := pipeBisect(h, lo, hi, true)
	if err != nil {
		return 0, err
	}
	return value(exp(root))
}

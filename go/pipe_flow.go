package fluidcompressible

// IsothermalFlow is the result of IsothermalMassFlux: mass flux G (kg/(m^2 s)), outlet pressure (Pa)
// and whether the flow is choked.
type IsothermalFlow[T Float] struct {
	MassFlux       T
	OutletPressure T
	Choked         bool
}

// AdiabaticFlow is the result of AdiabaticMassFlux: mass flux G (kg/(m^2 s)), inlet and outlet Mach
// numbers, outlet temperature (K), outlet pressure (Pa) and whether the flow is choked.
type AdiabaticFlow[T Float] struct {
	MassFlux       T
	Mach1, Mach2   T
	Temperature2   T
	OutletPressure T
	Choked         bool
}

// pipeBisect halves [lo, hi] up to 400 times; f(mid) < 0 equal to loNegative moves lo up.
func pipeBisect[T Float](f func(T) (T, error), lo, hi T, loNegative bool) (T, error) {
	for range 400 {
		mid := lo + T(hi-lo)*0.5
		if mid <= lo || mid >= hi {
			break
		}
		y, err := f(mid)
		if err != nil {
			return 0, err
		}
		if (y < 0) == loNegative {
			lo = mid
		} else {
			hi = mid
		}
	}
	return lo + T(hi-lo)*0.5, nil
}

func pipeLossNumber[T Float](frictionFactor, length, diameter T) (T, error) {
	if err := checkPositive("friction_factor", frictionFactor); err != nil {
		return 0, err
	}
	if err := checkPositive("length", length); err != nil {
		return 0, err
	}
	if err := checkPositive("diameter", diameter); err != nil {
		return 0, err
	}
	return value(T(frictionFactor*length) / diameter)
}

func pipeChokeS[T Float](n T) T {
	if n == 0 {
		return 0
	}
	f := func(s T) (T, error) { return T(s*(s+2)) - 2*ln1p(s) - n, nil }
	s, err := pipeBisect(f, 0, sqrt(n), true)
	if err != nil {
		return 0
	}
	return s
}

func checkPipeIso[T Float](temperature, gasConstant T) error {
	if err := checkPositive("temperature", temperature); err != nil {
		return err
	}
	return checkPositive("gas_constant", gasConstant)
}

func checkPipeOrder[T Float](p1, p2 T) error {
	return check("p2", "must not exceed p1", p2 <= p1)
}

// IsothermalChokePressureRatio returns p1/p2* of the choked isothermal flow with loss number
// loss = f L / D (Darcy f, no unit); the result is at least 1.
// InvalidInputError: loss finite and at least 0. NoValueError: result not finite.
func IsothermalChokePressureRatio[T Float](loss T) (T, error) {
	if err := checkNonNegative("loss", loss); err != nil {
		return 0, err
	}
	return value(1 + pipeChokeS(loss))
}

// IsothermalMassFlux returns the mass flux G (kg/(m^2 s)) of isothermal gas flow in a pipe for inlet
// pressure p1 and outlet pressure p2 (Pa), temperature (K), gas constant (J/(kg K)), Darcy friction
// factor (no unit), length and diameter (m). Below the choke pressure the flow is choked and the
// result holds the outlet pressure p2* of the choke.
// InvalidInputError: p1, p2, temperature, gas_constant, friction_factor, length, diameter finite and
// greater than 0; p2 at most p1. NoValueError: result not finite.
func IsothermalMassFlux[T Float](p1, p2, temperature, gasConstant, frictionFactor, length, diameter T) (IsothermalFlow[T], error) {
	var zero IsothermalFlow[T]
	if err := checkPositive("p1", p1); err != nil {
		return zero, err
	}
	if err := checkPositive("p2", p2); err != nil {
		return zero, err
	}
	if err := checkPipeOrder(p1, p2); err != nil {
		return zero, err
	}
	if err := checkPipeIso(temperature, gasConstant); err != nil {
		return zero, err
	}
	n, err := pipeLossNumber(frictionFactor, length, diameter)
	if err != nil {
		return zero, err
	}
	rt := T(gasConstant * temperature)
	p2Star := p1 / (1 + pipeChokeS(n))
	if p2 < p2Star {
		g, fluxErr := value(p2Star / sqrt(rt))
		return IsothermalFlow[T]{MassFlux: g, OutletPressure: p2Star, Choked: true}, fluxErr
	}
	var g T
	if p2 != p1 {
		lnR := ln1p((p1 - p2) / p2)
		g = sqrt(T((p1-p2)*(p1+p2)) / T(rt*(n+2*lnR)))
	}
	g, err = value(g)
	return IsothermalFlow[T]{MassFlux: g, OutletPressure: p2}, err
}

// IsothermalOutletPressure returns the outlet pressure p2 (Pa) of isothermal flow with inlet
// pressure p1 (Pa) and mass flux (kg/(m^2 s)); other inputs as IsothermalMassFlux.
// InvalidInputError: mass_flux finite and at least 0; the others as IsothermalMassFlux.
// NoValueError: mass flux above the choked maximum.
func IsothermalOutletPressure[T Float](p1, massFlux, temperature, gasConstant, frictionFactor, length, diameter T) (T, error) {
	if err := checkPositive("p1", p1); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mass_flux", massFlux); err != nil {
		return 0, err
	}
	if err := checkPipeIso(temperature, gasConstant); err != nil {
		return 0, err
	}
	n, err := pipeLossNumber(frictionFactor, length, diameter)
	if err != nil {
		return 0, err
	}
	rt := T(gasConstant * temperature)
	xStar := 1 / (1 + pipeChokeS(n))
	b := T(T(massFlux*massFlux)*rt) / T(p1*p1)
	if massFlux == 0 {
		return p1, nil
	}
	if b > T(xStar*xStar) {
		return 0, &NoValueError{Reason: "the mass flux is above the choked maximum for this inlet pressure"}
	}
	psi := func(x T) (T, error) { return T((1-x)*(1+x)) - T(b*(n-2*ln(x))), nil }
	x, err := pipeBisect(psi, xStar, 1, false)
	if err != nil {
		return 0, err
	}
	return value(p1 * x)
}

// IsothermalInletPressure returns the inlet pressure p1 (Pa) of isothermal flow with outlet
// pressure p2 (Pa) and mass flux (kg/(m^2 s)); other inputs as IsothermalMassFlux.
// InvalidInputError: mass_flux finite and at least 0; the others as IsothermalMassFlux.
// NoValueError: outlet velocity would be above sqrt(R T).
func IsothermalInletPressure[T Float](p2, massFlux, temperature, gasConstant, frictionFactor, length, diameter T) (T, error) {
	if err := checkPositive("p2", p2); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mass_flux", massFlux); err != nil {
		return 0, err
	}
	if err := checkPipeIso(temperature, gasConstant); err != nil {
		return 0, err
	}
	n, err := pipeLossNumber(frictionFactor, length, diameter)
	if err != nil {
		return 0, err
	}
	rt := T(gasConstant * temperature)
	a := T(T(massFlux*massFlux)*rt) / T(p2*p2)
	if massFlux == 0 {
		return p2, nil
	}
	if a > 1 {
		return 0, &NoValueError{Reason: "the outlet velocity would be above sqrt(R T)"}
	}
	phi := func(s T) (T, error) { return T(s*(s+2)) - T(a*(n+2*ln1p(s))), nil }
	s, err := pipeBisect(phi, 0, sqrt(T(a*n)), true)
	if err != nil {
		return 0, err
	}
	return value(p2 * (1 + s))
}

func checkAdiabaticInputs[T Float](gamma, p1, t1, p2, gasConstant, loss T) error {
	if err := checkGamma(gamma); err != nil {
		return err
	}
	for _, c := range []struct {
		name string
		v    T
	}{{"p1", p1}, {"t1", t1}, {"p2", p2}} {
		if err := checkPositive(c.name, c.v); err != nil {
			return err
		}
	}
	if err := checkPipeOrder(p1, p2); err != nil {
		return err
	}
	if err := checkPositive("gas_constant", gasConstant); err != nil {
		return err
	}
	return checkPositive("loss", loss)
}

// AdiabaticMassFlux returns the adiabatic (Fanno) pipe flow for ratio of specific heats gamma (no
// unit), inlet pressure p1 (Pa), inlet temperature t1 (K), outlet pressure p2 (Pa), gas constant
// (J/(kg K)) and loss number loss = f L / D (Darcy f, no unit). The flow is subsonic.
// InvalidInputError: gamma finite and greater than 1; p1, t1, p2, gas_constant, loss finite and
// greater than 0; p2 at most p1. NoValueError: result not finite.
func AdiabaticMassFlux[T Float](gamma, p1, t1, p2, gasConstant, loss T) (AdiabaticFlow[T], error) {
	var zero AdiabaticFlow[T]
	if err := checkAdiabaticInputs(gamma, p1, t1, p2, gasConstant, loss); err != nil {
		return zero, err
	}
	n := loss
	flux := func(m1 T) T { return T(p1*m1) * sqrt(gamma/T(gasConstant*t1)) }
	if p2 == p1 {
		return AdiabaticFlow[T]{Temperature2: t1, OutletPressure: p1}, nil
	}
	mChoke, err := FannoMachFromFrictionParameter(gamma, n, RegimeSubsonic)
	if err != nil {
		return zero, err
	}
	pc, err := FannoPressureRatio(gamma, mChoke)
	if err != nil {
		return zero, err
	}
	rc := 1 / pc
	if p2/p1 <= rc {
		return adiabaticChoked(gamma, t1, p1*rc, mChoke, flux(mChoke))
	}
	return adiabaticSubsonic(gamma, p1, t1, p2, gasConstant, n, mChoke)
}

// adiabaticChoked builds the choked result from the choke Mach number and its mass flux.
func adiabaticChoked[T Float](gamma, t1, pOut, mChoke, rawFlux T) (AdiabaticFlow[T], error) {
	var zero AdiabaticFlow[T]
	g, err := value(rawFlux)
	if err != nil {
		return zero, err
	}
	tc, err := FannoTemperatureRatio(gamma, mChoke)
	if err != nil {
		return zero, err
	}
	t2, err := value(t1 / tc)
	return AdiabaticFlow[T]{MassFlux: g, Mach1: mChoke, Mach2: 1, Temperature2: t2, OutletPressure: pOut, Choked: true}, err
}

// adiabaticSubsonic solves the unchoked adiabatic case for the inlet Mach number.
func adiabaticSubsonic[T Float](gamma, p1, t1, p2, gasConstant, n, mChoke T) (AdiabaticFlow[T], error) {
	var zero AdiabaticFlow[T]
	flux := func(m1 T) T { return T(p1*m1) * sqrt(gamma/T(gasConstant*t1)) }
	target := p2 / p1
	outlet := func(m1 T) (T, error) {
		fp, err := FannoFrictionParameter(gamma, m1)
		if err != nil {
			return 0, err
		}
		return FannoMachFromFrictionParameter(gamma, fmax(fp-n, 0), RegimeSubsonic)
	}
	h := func(m1 T) (T, error) {
		m2, err := outlet(m1)
		if err != nil {
			return 0, err
		}
		pr2, err := FannoPressureRatio(gamma, m2)
		if err != nil {
			return 0, err
		}
		pr1, err := FannoPressureRatio(gamma, m1)
		if err != nil {
			return 0, err
		}
		return pr2/pr1 - target, nil
	}
	m1, err := pipeBisect(h, 0, mChoke, false)
	if err != nil {
		return zero, err
	}
	m2, err := outlet(m1)
	if err != nil {
		return zero, err
	}
	g, err := value(flux(m1))
	if err != nil {
		return zero, err
	}
	ta, err := FannoTemperatureRatio(gamma, m2)
	if err != nil {
		return zero, err
	}
	tb, err := FannoTemperatureRatio(gamma, m1)
	if err != nil {
		return zero, err
	}
	t2, err := value(T(t1*ta) / tb)
	return AdiabaticFlow[T]{MassFlux: g, Mach1: m1, Mach2: m2, Temperature2: t2, OutletPressure: p2}, err
}

// VolumetricFlowAtReference converts a mass flow (kg/s) to the volume flow (m^3/s) of an ideal gas at
// the reference pressure (Pa) and temperature (K), with gas constant (J/(kg K)).
// InvalidInputError: mass_flow finite and at least 0; the others finite and greater than 0.
// NoValueError: result not finite.
func VolumetricFlowAtReference[T Float](massFlow, gasConstant, referencePressure, referenceTemperature T) (T, error) {
	if err := checkNonNegative("mass_flow", massFlow); err != nil {
		return 0, err
	}
	if err := checkPositive("gas_constant", gasConstant); err != nil {
		return 0, err
	}
	if err := checkPositive("reference_pressure", referencePressure); err != nil {
		return 0, err
	}
	if err := checkPositive("reference_temperature", referenceTemperature); err != nil {
		return 0, err
	}
	return value(T(T(massFlow*gasConstant)*referenceTemperature) / referencePressure)
}

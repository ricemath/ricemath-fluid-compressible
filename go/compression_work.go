package fluidcompressible

// GasConstant is the molar gas constant in J/(mol K).
const GasConstant = 8.31446261815324

func compCheckK[T Float](k T) error {
	return check("k", "must be finite and greater than 1", isFinite(k) && k > 1)
}

func compCheckEta[T Float](name string, e T) error {
	return check(name, "must be finite, greater than 0 and at most 1", isFinite(e) && e > 0 && e <= 1)
}

func compCheckPR[T Float](pr T) error {
	return check("pressure_ratio", "must be finite and greater than 1", isFinite(pr) && pr > 1)
}

func firstError(errs ...error) error {
	for _, e := range errs {
		if e != nil {
			return e
		}
	}
	return nil
}

// IsothermalWorkCompression returns the work (J/mol) z R t ln(p2/p1).
func IsothermalWorkCompression[T Float](p1, p2, t, z T) (T, error) {
	if err := firstError(checkPositive("p1", p1), checkPositive("p2", p2), checkPositive("t", t), checkPositive("z", z)); err != nil {
		return 0, err
	}
	return value(T(T(z*fromF64[T](GasConstant))*t) * ln(p2/p1))
}

// IsentropicWorkCompression returns the work (J/mol) with isentropic efficiency eta.
func IsentropicWorkCompression[T Float](t1, k, p1, p2, z, eta T) (T, error) {
	if err := firstError(checkPositive("t1", t1), compCheckK(k), checkPositive("p1", p1), checkPositive("p2", p2),
		checkPositive("z", z), compCheckEta("eta", eta)); err != nil {
		return 0, err
	}
	a := (k - 1) / k
	m := expM1(a * ln(p2/p1))
	return value(T(T(z*fromF64[T](GasConstant))*t1) * m / T(a*eta))
}

// IsentropicTRiseCompression returns the outlet temperature (K) of a compression with efficiency eta.
func IsentropicTRiseCompression[T Float](t1, p1, p2, k, eta T) (T, error) {
	if err := firstError(checkPositive("t1", t1), checkPositive("p1", p1), checkPositive("p2", p2), compCheckK(k),
		compCheckEta("eta", eta)); err != nil {
		return 0, err
	}
	a := (k - 1) / k
	m := expM1(a * ln(p2/p1))
	return value(t1 + T(t1*m)/eta)
}

// PolytropicExponent returns n from k and the polytropic efficiency. NoValueError: n not finite or negative.
func PolytropicExponent[T Float](k, etaP T) (T, error) {
	if err := firstError(compCheckK(k), compCheckEta("eta_p", etaP)); err != nil {
		return 0, err
	}
	den := 1 - T(k*(1-etaP))
	if den <= 0 {
		return 0, &NoValueError{Reason: "the exponent is not finite or negative for this efficiency"}
	}
	return value(T(k*etaP) / den)
}

// PolytropicEfficiencyFromExponent returns the polytropic efficiency from k and n. NoValueError: outside (0, 1].
func PolytropicEfficiencyFromExponent[T Float](k, n T) (T, error) {
	if err := compCheckK(k); err != nil {
		return 0, err
	}
	if err := check("n", "must be finite and greater than 1", isFinite(n) && n > 1); err != nil {
		return 0, err
	}
	e := T(n*(k-1)) / T(k*(n-1))
	if !(e > 0 && e <= 1) {
		return 0, &NoValueError{Reason: "the efficiency is not in (0, 1] for this exponent"}
	}
	return value(e)
}

func compEtaS[T Float](pr, k, etaP T) T {
	l := ln(pr)
	a := (k - 1) / k
	return expM1(a*l) / expM1(a*l/etaP)
}

// IsentropicEfficiencyFromPolytropic returns the isentropic efficiency of a compression with the pressure ratio.
func IsentropicEfficiencyFromPolytropic[T Float](pressureRatio, k, etaP T) (T, error) {
	if err := firstError(compCheckPR(pressureRatio), compCheckK(k), compCheckEta("eta_p", etaP)); err != nil {
		return 0, err
	}
	return value(compEtaS(pressureRatio, k, etaP))
}

// PolytropicEfficiencyFromIsentropic returns the polytropic efficiency from the isentropic efficiency (bisection).
func PolytropicEfficiencyFromIsentropic[T Float](pressureRatio, k, etaS T) (T, error) {
	if err := firstError(compCheckPR(pressureRatio), compCheckK(k), compCheckEta("eta_s", etaS)); err != nil {
		return 0, err
	}
	var lo, hi T = 0, 1
	for range 200 {
		mid := lo + T(hi-lo)*0.5
		if mid <= lo || mid >= hi {
			break
		}
		s := compEtaS(pressureRatio, k, mid)
		if !isFinite(s) || s < etaS {
			lo = mid
		} else {
			hi = mid
		}
	}
	return value(lo + T(hi-lo)*0.5)
}

// CompressionPower returns the power (W) from the work (J/mol) and the molar flow (mol/s).
func CompressionPower[T Float](workPerMol, molarFlow T) (T, error) {
	if err := firstError(checkPositive("work_per_mol", workPerMol), checkPositive("molar_flow", molarFlow)); err != nil {
		return 0, err
	}
	return value(T(workPerMol * molarFlow))
}

// CompressionPowerMass returns the power (W) from the work (J/mol), the molar mass (kg/mol) and the mass flow (kg/s).
func CompressionPowerMass[T Float](workPerMol, molarMass, massFlow T) (T, error) {
	if err := firstError(checkPositive("work_per_mol", workPerMol), checkPositive("molar_mass", molarMass),
		checkPositive("mass_flow", massFlow)); err != nil {
		return 0, err
	}
	return value(T(workPerMol*massFlow) / molarMass)
}

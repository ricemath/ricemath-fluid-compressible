package fluidcompressible

// NozzleRegime is the operating regime of a converging-diverging nozzle.
type NozzleRegime uint8

// The regimes, in the order of the Rust enum.
const (
	NozzleSubsonic NozzleRegime = iota
	NozzleShockInside
	NozzleOverexpanded
	NozzleDesign
	NozzleUnderexpanded
)

// DischargeFlow is the result of NozzleDischargeMassFlow: mass flow (kg/s) and whether it is choked.
type DischargeFlow[T Float] struct {
	MassFlow T
	Choked   bool
}

// NozzlePressureRatios holds the three pressure ratios p/p0 of a nozzle: R1 (flow just choked,
// subsonic exit), R2 (normal shock at the exit) and R3 (design, shock free supersonic exit).
type NozzlePressureRatios[T Float] struct{ R1, R2, R3 T }

// NozzleShock is the result of NozzleShockLocation: Mach before the shock, area ratio at the shock,
// exit Mach and total pressure ratio across the shock.
type NozzleShock[T Float] struct {
	ShockMach, ShockAreaRatio, ExitMach, TotalPressureRatio T
}

const nozzleG0 = 9.80665

func nozzleFlowParam[T Float](k, mach T) T {
	q := T((k-1)*0.5) * mach * mach
	e := -(k + 1) / T(2*(k-1))
	return sqrt(k) * mach * exp(e*ln1p(q))
}

func nozzleCheckKR[T Float](k, r T) error {
	if err := checkGamma(k); err != nil {
		return err
	}
	return checkPositive("r", r)
}

func nozzleStaticRatio[T Float](k, mach T) (T, error) {
	p, err := IsentropicPressureRatio(k, mach)
	return 1 / p, err
}

// NozzleMassFlowParameter returns mdot sqrt(R T0)/(A p0) at Mach number mach (no unit).
// InvalidInputError: k finite above 1, mach finite and at least 0.
func NozzleMassFlowParameter[T Float](mach, k T) (T, error) {
	if err := checkGamma(k); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mach", mach); err != nil {
		return 0, err
	}
	return value(nozzleFlowParam(k, mach))
}

// NozzleChokedFlowParameter returns the mass flow parameter at Mach 1 (no unit).
func NozzleChokedFlowParameter[T Float](k T) (T, error) {
	if err := checkGamma(k); err != nil {
		return 0, err
	}
	return value(nozzleFlowParam(k, 1))
}

// NozzleMassFlow returns the mass flow (kg/s) through area (m^2) at Mach number mach, with p0 (Pa), t0 (K),
// ratio of specific heats k and gas constant r (J/(kg K)).
func NozzleMassFlow[T Float](area, mach, p0, t0, k, r T) (T, error) {
	if err := checkPositive("area", area); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mach", mach); err != nil {
		return 0, err
	}
	if err := checkPositive("p0", p0); err != nil {
		return 0, err
	}
	if err := checkPositive("t0", t0); err != nil {
		return 0, err
	}
	if err := nozzleCheckKR(k, r); err != nil {
		return 0, err
	}
	return value(T(area*p0) * nozzleFlowParam(k, mach) / sqrt(T(r*t0)))
}

// NozzleChokedMassFlow returns the mass flow (kg/s) at the throat at Mach 1.
func NozzleChokedMassFlow[T Float](throatArea, p0, t0, k, r T) (T, error) {
	return NozzleMassFlow(throatArea, 1, p0, t0, k, r)
}

// NozzleThroatAreaForMassFlow returns the throat area (m^2) that passes mdot (kg/s) when choked.
func NozzleThroatAreaForMassFlow[T Float](mdot, p0, t0, k, r T) (T, error) {
	if err := checkPositive("mdot", mdot); err != nil {
		return 0, err
	}
	if err := checkPositive("p0", p0); err != nil {
		return 0, err
	}
	if err := checkPositive("t0", t0); err != nil {
		return 0, err
	}
	if err := nozzleCheckKR(k, r); err != nil {
		return 0, err
	}
	return value(T(mdot*sqrt(T(r*t0))) / T(p0*nozzleFlowParam(k, 1)))
}

// NozzleCriticalPressureRatio returns p*/p0 = (2/(k+1))^(k/(k-1)) (no unit).
func NozzleCriticalPressureRatio[T Float](k T) (T, error) {
	if err := checkGamma(k); err != nil {
		return 0, err
	}
	return value(exp(k / (k - 1) * ln(2/(k+1))))
}

// NozzleDischargeMassFlow returns the mass flow (kg/s) through an orifice or nozzle of area (m^2)
// from p0 to backPressure (Pa), with discharge coefficient, and whether the flow is choked.
func NozzleDischargeMassFlow[T Float](area, p0, t0, backPressure, k, r, dischargeCoefficient T) (DischargeFlow[T], error) {
	var zero DischargeFlow[T]
	if err := checkPositive("area", area); err != nil {
		return zero, err
	}
	if err := checkPositive("p0", p0); err != nil {
		return zero, err
	}
	if err := checkPositive("t0", t0); err != nil {
		return zero, err
	}
	if err := checkPositive("back_pressure", backPressure); err != nil {
		return zero, err
	}
	if err := check("back_pressure", "must be at most p0", backPressure <= p0); err != nil {
		return zero, err
	}
	if err := nozzleCheckKR(k, r); err != nil {
		return zero, err
	}
	if err := checkPositive("discharge_coefficient", dischargeCoefficient); err != nil {
		return zero, err
	}
	x := backPressure / p0
	crit, err := NozzleCriticalPressureRatio(k)
	if err != nil {
		return zero, err
	}
	choked := x <= crit
	mach := T(1)
	if !choked {
		e := -(k - 1) / k
		mach = sqrt(2 / (k - 1) * expM1(e*ln(x)))
	}
	m, err := NozzleMassFlow(area, mach, p0, t0, k, r)
	if err != nil {
		return zero, err
	}
	m, err = value(T(m * dischargeCoefficient))
	return DischargeFlow[T]{MassFlow: m, Choked: choked}, err
}

func nozzleCheckAreaRatio[T Float](a T) error {
	return check("area_ratio", "must be finite and at least 1", isFinite(a) && a >= 1)
}

func nozzleCheckBackRatio[T Float](x T) error {
	return check("back_pressure_ratio", "must be finite, greater than 0 and at most 1", isFinite(x) && x > 0 && x <= 1)
}

// NozzleRatios returns the pressure ratios R1, R2 and R3 (p/p0, no unit) of a nozzle with exit to throat area ratio.
func NozzleRatios[T Float](areaRatio, k T) (NozzlePressureRatios[T], error) {
	var zero NozzlePressureRatios[T]
	if err := nozzleCheckAreaRatio(areaRatio); err != nil {
		return zero, err
	}
	if err := checkGamma(k); err != nil {
		return zero, err
	}
	m1, err := IsentropicMachFromAreaRatio(k, areaRatio, RegimeSubsonic)
	if err != nil {
		return zero, err
	}
	m3, err := IsentropicMachFromAreaRatio(k, areaRatio, RegimeSupersonic)
	if err != nil {
		return zero, err
	}
	r1, err := nozzleStaticRatio(k, m1)
	if err != nil {
		return zero, err
	}
	r3, err := nozzleStaticRatio(k, m3)
	if err != nil {
		return zero, err
	}
	r2 := r3 * (1 + T(2*k)/(k+1)*(T(m3*m3)-1))
	for _, v := range []T{r1, r2, r3} {
		if _, err := value(v); err != nil {
			return zero, err
		}
	}
	return NozzlePressureRatios[T]{r1, r2, r3}, nil
}

// NozzleRegimeOf returns the regime of a nozzle from the area ratio and the back pressure ratio p_b/p0.
func NozzleRegimeOf[T Float](areaRatio, backPressureRatio, k T) (NozzleRegime, error) {
	if err := nozzleCheckAreaRatio(areaRatio); err != nil {
		return 0, err
	}
	if err := nozzleCheckBackRatio(backPressureRatio); err != nil {
		return 0, err
	}
	if err := checkGamma(k); err != nil {
		return 0, err
	}
	p, err := NozzleRatios(areaRatio, k)
	if err != nil {
		return 0, err
	}
	x := backPressureRatio
	switch {
	case x > p.R1:
		return NozzleSubsonic, nil
	case x > p.R2:
		return NozzleShockInside, nil
	case abs(x-p.R3) <= fromF64[T](1e-9)*p.R3:
		return NozzleDesign, nil
	case x > p.R3:
		return NozzleOverexpanded, nil
	}
	return NozzleUnderexpanded, nil
}

// NozzleShockLocation returns the normal shock inside the diverging part. NoValueError: regime is not ShockInside.
func NozzleShockLocation[T Float](areaRatio, backPressureRatio, k T) (NozzleShock[T], error) {
	var zero NozzleShock[T]
	reg, err := NozzleRegimeOf(areaRatio, backPressureRatio, k)
	if err != nil {
		return zero, err
	}
	if reg != NozzleShockInside {
		return zero, &NoValueError{Reason: "the nozzle regime is not ShockInside"}
	}
	fstar := nozzleFlowParam(k, 1)
	target := fstar / T(areaRatio*backPressureRatio)
	me, err := solveMonotone(func(m T) (T, error) {
		s, staticErr := nozzleStaticRatio(k, m)
		return nozzleFlowParam(k, m) / s, staticErr
	}, 0.5, 1, growDown, target)
	if err != nil {
		return zero, err
	}
	pt := fmin(fstar/T(areaRatio*nozzleFlowParam(k, me)), 1)
	ms, err := NormalShockMachFromTotalPressureRatio(k, pt)
	if err != nil {
		return zero, err
	}
	as, err := IsentropicAreaRatio(k, ms)
	if err != nil {
		return zero, err
	}
	out := NozzleShock[T]{ms, as, me, pt}
	for _, v := range []T{ms, as, me, pt} {
		if _, err := value(v); err != nil {
			return zero, err
		}
	}
	return out, nil
}

// NozzleThrustCoefficient returns the thrust coefficient CF (no unit) of a nozzle with a shock free supersonic exit.
func NozzleThrustCoefficient[T Float](areaRatio, ambientPressureRatio, k T) (T, error) {
	if err := nozzleCheckAreaRatio(areaRatio); err != nil {
		return 0, err
	}
	if err := checkNonNegative("ambient_pressure_ratio", ambientPressureRatio); err != nil {
		return 0, err
	}
	if err := checkGamma(k); err != nil {
		return 0, err
	}
	me, err := IsentropicMachFromAreaRatio(k, areaRatio, RegimeSupersonic)
	if err != nil {
		return 0, err
	}
	pe, err := nozzleStaticRatio(k, me)
	if err != nil {
		return 0, err
	}
	q := T((k-1)*0.5) * me * me
	momentum := T(nozzleFlowParam(k, 1)*me) * sqrt(k) / sqrt(1+q)
	return value(momentum + T((pe-ambientPressureRatio)*areaRatio))
}

// NozzleThrust returns the thrust (N) = coefficient * p0 * throatArea.
func NozzleThrust[T Float](throatArea, p0, coefficient T) (T, error) {
	if err := checkPositive("area", throatArea); err != nil {
		return 0, err
	}
	if err := checkPositive("p0", p0); err != nil {
		return 0, err
	}
	if err := check("coefficient", "must be finite", isFinite(coefficient)); err != nil {
		return 0, err
	}
	return value(T(coefficient*p0) * throatArea)
}

// NozzleCharacteristicVelocity returns c* (m/s).
func NozzleCharacteristicVelocity[T Float](t0, k, r T) (T, error) {
	if err := checkPositive("t0", t0); err != nil {
		return 0, err
	}
	if err := nozzleCheckKR(k, r); err != nil {
		return 0, err
	}
	return value(sqrt(T(r*t0)) / nozzleFlowParam(k, 1))
}

// NozzleSpecificImpulse returns Isp (s) = CF c* / g0 with g0 = 9.80665 m/s^2.
func NozzleSpecificImpulse[T Float](thrustCoefficient, characteristicVelocity T) (T, error) {
	if err := check("thrust_coefficient", "must be finite", isFinite(thrustCoefficient)); err != nil {
		return 0, err
	}
	if err := checkPositive("characteristic_velocity", characteristicVelocity); err != nil {
		return 0, err
	}
	return value(T(thrustCoefficient*characteristicVelocity) / fromF64[T](nozzleG0))
}

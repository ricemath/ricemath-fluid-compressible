package fluidcompressible

import "errors"

// vibState returns cp/R, h/R and the temperature part of s/R at temperature t of a gas with one vibrational mode.
func vibState[T Float](gamma, theta, t T) (cp, h, entropy T) {
	x := theta / t
	rest := -expM1(-x)
	ratio := x / rest
	cp = gamma/(gamma-1) + T(T(ratio*ratio)*exp(-x))
	h = T(gamma/(gamma-1)*t) + T(theta*exp(-x))/rest
	return cp, h, T(gamma/(gamma-1)*ln(t)) + T(x*exp(-x))/rest - ln(rest)
}

func vibCp[T Float](g, th, t T) T       { c, _, _ := vibState(g, th, t); return c }
func vibEnthalpy[T Float](g, th, t T) T { _, h, _ := vibState(g, th, t); return h }
func vibEntropy[T Float](g, th, t T) T  { _, _, s := vibState(g, th, t); return s }

// checkVib checks gamma, then each positive value in order.
func checkVib[T Float](gamma T, vals ...T) error {
	if err := checkGamma(gamma); err != nil {
		return err
	}
	for _, v := range vals {
		if err := checkPositive("value", v); err != nil {
			return err
		}
	}
	return nil
}

// VibrationalGamma returns the ratio of specific heats cp/(cp-R) of a gas with one vibrational mode at the temperature; gamma is the low-temperature value and thetaV the vibration temperature, in the unit of the temperature. InvalidInputError identifies invalid gamma, thetaV or temperature (the last two reported as value) in order. NoValueError reports a nonfinite result.
func VibrationalGamma[T Float](gamma, thetaV, temperature T) (T, error) {
	if err := checkVib(gamma, thetaV, temperature); err != nil {
		return 0, err
	}
	c := vibCp(gamma, thetaV, temperature)
	return value(c / (c - 1))
}

func checkVibStates[T Float](gamma, thetaV, total, static T) error {
	if err := checkVib(gamma, thetaV, total, static); err != nil {
		return err
	}
	return check("value", "static temperature is above the total temperature", static <= total)
}

// VibrationalIsentropicMach returns the Mach number of an isentropic expansion of a vibrating gas from totalTemperature to temperature. InvalidInputError identifies invalid gamma, thetaV or the temperatures (reported as value), or a static temperature above the total. NoValueError reports a nonfinite result.
func VibrationalIsentropicMach[T Float](gamma, thetaV, totalTemperature, temperature T) (T, error) {
	if err := checkVibStates(gamma, thetaV, totalTemperature, temperature); err != nil {
		return 0, err
	}
	c := vibCp(gamma, thetaV, temperature)
	drop := vibEnthalpy(gamma, thetaV, totalTemperature) - vibEnthalpy(gamma, thetaV, temperature)
	return value(sqrt(2 * drop / T(c/(c-1)*temperature)))
}

// VibrationalIsentropicPressureRatio returns p0/p of an isentropic expansion of a vibrating gas from totalTemperature to temperature. InvalidInputError identifies invalid gamma, thetaV or the temperatures (reported as value), or a static temperature above the total. NoValueError reports a nonfinite result.
func VibrationalIsentropicPressureRatio[T Float](gamma, thetaV, totalTemperature, temperature T) (T, error) {
	if err := checkVibStates(gamma, thetaV, totalTemperature, temperature); err != nil {
		return 0, err
	}
	return value(exp(vibEntropy(gamma, thetaV, totalTemperature) - vibEntropy(gamma, thetaV, temperature)))
}

// VibrationalShock holds the ratios across a normal shock in a vibrating gas.
type VibrationalShock[T Float] struct {
	PressureRatio, DensityRatio, TemperatureRatio T
}

// VibrationalNormalShock returns the pressure, density and temperature ratios across a normal shock at Mach number mach in a vibrating gas at the upstream temperature. InvalidInputError identifies invalid gamma, thetaV, mach (>= 1) or temperature. NoValueError reports a nonfinite result.
func VibrationalNormalShock[T Float](gamma, thetaV, mach, temperature T) (VibrationalShock[T], error) {
	if err := errors.Join(checkVib(gamma, thetaV), checkAtLeastOne("mach", mach), checkVib(gamma, temperature)); err != nil {
		return VibrationalShock[T]{}, err
	}
	if mach <= 1 {
		return VibrationalShock[T]{1, 1, 1}, nil
	}
	c := vibCp(gamma, thetaV, temperature)
	speed := T(c/(c-1)*mach) * mach
	h1 := vibEnthalpy(gamma, thetaV, temperature)
	low, high := T(0), T(1)
	for i := 0; i < mantissaDigits[T](); i++ {
		e := 0.5 * (low + high)
		t := (1 + T(speed*(1-e))) * e
		rise := -h1
		if t > 0 {
			rise = vibEnthalpy(gamma, thetaV, T(temperature*t)) - h1
		}
		residual := rise - T(T(T(0.5*speed)*temperature)*(1-e))*(1+e)
		low, high = choose(residual < 0, e, low), choose(residual < 0, high, e)
	}
	e := 0.5 * (low + high)
	pressure := 1 + T(speed*(1-e))
	d, err := value(1 / e)
	pr, err2 := value(pressure)
	tr, err3 := value(pressure * e)
	return VibrationalShock[T]{pr, d, tr}, errors.Join(err, err2, err3)
}

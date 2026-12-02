package fluidcompressible

import "math"

// Abs and conversions are exact; Sqrt is correctly rounded (also for float32).
// The remaining math wrappers use Go algorithms rather than Rust libm, computing
// float32 inputs in float64 before rounding. Fixture tolerances cover the difference.
func is32[T Float]() bool { return T(1+1.0/16777216) == 1 }

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func isFinite[T Float](x T) bool { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }

//nolint:revive // Matches the Rust Float method name.
func exp_m1[T Float](x T) T { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T     { return T(math.Log(float64(x))) }

//nolint:revive // Matches the Rust Float method name.
func ln_1p[T Float](x T) T    { return T(math.Log1p(float64(x))) }
func sin[T Float](x T) T      { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T      { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T      { return T(math.Tan(float64(x))) }
func asin[T Float](x T) T     { return T(math.Asin(float64(x))) }
func atan[T Float](x T) T     { return T(math.Atan(float64(x))) }
func atan2[T Float](x, y T) T { return T(math.Atan2(float64(x), float64(y))) }
func checkGamma[T Float](g T) error {
	return checkInput("gamma", "must be finite and greater than 1", isFinite(g) && g > 1)
}

func checkNonNegative[T Float](name string, v T) error {
	return checkInput(name, "must be finite and at least 0", isFinite(v) && v >= 0)
}

func checkPositive[T Float](name string, v T) error {
	return checkInput(name, "must be finite and greater than 0", isFinite(v) && v > 0)
}

func checkAtLeastOne[T Float](name string, v T) error {
	return checkInput(name, "must be finite and at least 1", isFinite(v) && v >= 1)
}

func checkWaveAngle[T Float](v T) error {
	return checkInput("beta", "must be finite, greater than 0 and at most pi / 2", isFinite(v) && v > 0 && v <= fromF64[T](math.Pi/2))
}

func checkInput(name, reason string, ok bool) error {
	if !ok {
		return &InvalidInputError{Name: name, Reason: reason}
	}
	return nil
}

func value[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}

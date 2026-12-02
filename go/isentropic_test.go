package fluidcompressible

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func replayAll[T Float](t *testing.T, counts []int) {
	t.Helper()
	functions := []func(T, T) (T, error){IsentropicTemperatureRatio[T], IsentropicPressureRatio[T], IsentropicDensityRatio[T], IsentropicAreaRatio[T]}
	for i, name := range []string{"temperature", "pressure", "density", "area"} {
		r := replay2(t, "isentropic_"+name+"_ratio", functions[i])
		if r.rows != 121+i/3 || r.errorRows != counts[i] {
			t.Fatalf("%s: %+v", name, r)
		}
	}
}
func TestReplayF64(t *testing.T) { replayAll[float64](t, []int{7, 16, 16, 23}) }
func TestReplayF32(t *testing.T) { replayAll[float32](t, []int{11, 24, 22, 29}) }
func must[T Float](t *testing.T, v T, err error) T {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return v
}
func result[T Float](v T, err error) func(*testing.T) T {
	return func(t *testing.T) T { t.Helper(); return must(t, v, err) }
}
func TestIsentropicGasLawAndAreaMinimum(t *testing.T) {
	for _, g := range []float64{1.4, 1.1, 5.0 / 3, 1 + 1.0/1048576} {
		for _, m := range []float64{0.01, 0.3, 1, 2.5, 7} {
			temp := result(IsentropicTemperatureRatio(g, m))(t)
			p := result(IsentropicPressureRatio(g, m))(t)
			rho := result(IsentropicDensityRatio(g, m))(t)
			if !close(rho*temp, p, 64*(1+math.Abs(math.Log(p)))) {
				t.Fatalf("gas law g=%g m=%g", g, m)
			}
		}
		prev := math.Inf(1)
		for _, m := range []float64{0.01, 0.1, 0.5, 0.9, 0.999} {
			a := result(IsentropicAreaRatio(g, m))(t)
			if !(a > 1 && a < prev) {
				t.Fatal(g, m, a)
			}
			prev = a
		}
		prev = 1
		for _, m := range []float64{1.001, 1.1, 2, 5, 20} {
			a := result(IsentropicAreaRatio(g, m))(t)
			if !(a > prev) {
				t.Fatal(g, m, a)
			}
			prev = a
		}
	}
}
func TestIsentropicPressureRatioNearGammaOne(t *testing.T) {
	for _, m := range []float64{0.1, 1, 3} {
		p := result(IsentropicPressureRatio(1+1.0/1048576, m))(t)
		if math.Abs(p/math.Exp(m*m/2)-1) >= 1e-5*(1+m*m*m*m) {
			t.Fatal(m, p)
		}
	}
}
func TestIsentropicF32AgreesWithF64(t *testing.T) {
	for _, g := range []float32{1.4, 1.3, 5.0 / 3} {
		for _, m := range []float32{0, 0.5, 1, 2, 10} {
			a := []float32{result(IsentropicTemperatureRatio(g, m))(t), result(IsentropicPressureRatio(g, m))(t), result(IsentropicDensityRatio(g, m))(t)}
			b := []float64{result(IsentropicTemperatureRatio(float64(g), float64(m)))(t), result(IsentropicPressureRatio(float64(g), float64(m)))(t), result(IsentropicDensityRatio(float64(g), float64(m)))(t)}
			for i := range a {
				if math.Abs(float64(a[i])-b[i])/b[i] >= 64*float64(epsilon[float32]()) {
					t.Fatal(g, m, a, b)
				}
			}
		}
	}
}
func TestIsentropicMachZeroAndOneAndErrors(t *testing.T) {
	for _, g := range []float64{1.4, 1.1, 5.0 / 3} {
		for _, f := range []func(float64, float64) (float64, error){IsentropicTemperatureRatio[float64], IsentropicPressureRatio[float64], IsentropicDensityRatio[float64]} {
			if result(f(g, 0))(t) != 1 {
				t.Fatal("Mach zero")
			}
		}
		if result(IsentropicAreaRatio(g, 1))(t) != 1 {
			t.Fatal("Mach one")
		}
	}
	if result(IsentropicAreaRatio(float32(1.4), float32(1)))(t) != 1 {
		t.Fatal("f32 sonic")
	}
	for _, f := range []func(float64, float64) (float64, error){IsentropicTemperatureRatio[float64], IsentropicPressureRatio[float64], IsentropicDensityRatio[float64], IsentropicAreaRatio[float64]} {
		for _, pair := range [][2]float64{{0.5, -1}, {1, 1}, {math.NaN(), math.Inf(1)}, {1.4, math.NaN()}, {1.4, -1}, {1.4, math.Inf(1)}} {
			_, err := f(pair[0], pair[1])
			var invalid *InvalidInputError
			name := "mach"
			if !(pair[0] > 1) {
				name = "gamma"
			}
			if !errors.As(err, &invalid) || invalid.Name != name {
				t.Fatalf("%v: %v", pair, err)
			}
		}
	}
	_, err := IsentropicAreaRatio(1.4, 0.0)
	if !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	_, err = IsentropicPressureRatio(float32(1.4), float32(1e20))
	if !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	if math.Abs(result(IsentropicTemperatureRatio(1.4, 1e10))(t)/2e19-1) >= 4*float64(epsilon[float64]()) {
		t.Fatal("large Mach")
	}
}
func TestReplayRejectsMutation(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + math.Ldexp(1, -40)} {
		_, failures := replayRows("isentropic_temperature_ratio", func(_ string, a []float64) (float64, error) {
			v, e := IsentropicTemperatureRatio(a[0], a[1])
			return v * factor, e
		})
		if len(failures) == 0 || !strings.HasPrefix(failureMessage("fixture", failures), "failed rows") {
			t.Fatal("mutation accepted")
		}
	}
}

package fluidcompressible

import (
	"errors"
	"math"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

// x28Rows reads one generated table of tests/expansion_x28/refs.rs (the Rust reference values); no value is typed here.
func x28Rows(t *testing.T, name string) [][]float64 {
	t.Helper()
	_, rest, ok := strings.Cut(string(repoFile(t, "tests/expansion_x28/refs.rs")), "const "+name+":")
	body, _, _ := strings.Cut(rest, "];")
	rows := [][]float64{}
	for _, m := range regexp.MustCompile(`\[([^\[\]]*)\]`).FindAllStringSubmatch(body[strings.Index(body, "= &")+3:], -1) {
		row := []float64{}
		for _, f := range strings.Split(m[1], ",") {
			row = append(row, must(strconv.ParseFloat(strings.ReplaceAll(strings.TrimSpace(f), "_", ""), 64)))
		}
		rows = append(rows, row)
	}
	if !ok || len(rows) == 0 {
		t.Fatalf("refs.rs: table %s is missing or empty", name)
	}
	return rows
}

// near compares each got with want to the relative tolerance tol.
func near(t *testing.T, got, want []float64, tol float64) {
	t.Helper()
	for i := range want {
		if math.Abs(got[i]-want[i]) > tol*math.Abs(want[i]) {
			t.Errorf("item %d: got %.15g, want %.15g", i, got[i], want[i])
		}
	}
}

func TestX28MatchesRust(t *testing.T) {
	for _, r := range x28Rows(t, "CONE") {
		f := must(ConicalShockFlowTaylorMaccoll(r[0], r[1], r[2]))
		near(t, []float64{f.ConeAngle, f.SurfaceMach, f.SurfacePressureRatio}, r[3:6], 1e-9)
		small := must(ConicalShockFlowTaylorMaccoll(float32(r[0]), float32(r[1]), float32(r[2])))
		near(t, []float64{float64(small.ConeAngle)}, r[3:4], 1e-3)
		weak := must(ConicalShockWaveAngleTaylorMaccoll(r[0], r[1], r[3], ShockBranchWeak))
		strong := must(ConicalShockWaveAngleTaylorMaccoll(r[0], r[1], r[3], ShockBranchStrong))
		if weak >= strong || (math.Abs(weak-r[2]) > 1e-7 && math.Abs(strong-r[2]) > 1e-7) ||
			must(ConicalShockMaxConeAngleTaylorMaccoll(r[0], r[1])) < r[3] {
			t.Errorf("row %v: weak %g strong %g", r, weak, strong)
		}
	}
	for _, r := range x28Rows(t, "POLAR") {
		theta, p, _ := ShockPolarPressure(r[0], r[1], r[2])
		u, v, _ := ShockPolarVelocity(r[0], r[1], r[2])
		near(t, []float64{theta, p, v / u}, []float64{r[3], r[5], math.Tan(r[3])}, 1e-11)
	}
	for _, r := range x28Rows(t, "REFL") {
		g := must(ObliqueShockRegularReflection(r[0], r[1], r[2], ShockBranchWeak))
		near(t, []float64{g.Deflection, g.IntermediateMach, g.ReflectedWaveAngle, g.DownstreamMach, g.PressureRatio, g.WallAngle},
			append(append([]float64{}, r[3:]...), r[5]-r[3]), 1e-10)
	}
	for _, r := range x28Rows(t, "END_WALL") {
		near(t, []float64{must(EndWallReflectedShockPressureRatio(r[0], r[1]))}, r[2:3], 1e-11)
	}
	for _, r := range x28Rows(t, "VIB") {
		near(t, []float64{must(VibrationalGamma(r[0], r[1], r[3])), must(VibrationalIsentropicMach(r[0], r[1], r[2], r[3])),
			must(VibrationalIsentropicPressureRatio(r[0], r[1], r[2], r[3]))}, r[4:7], 1e-11)
	}
	for _, r := range x28Rows(t, "VIB_SHOCK") {
		s := must(VibrationalNormalShock(r[0], r[1], r[2], r[3]))
		near(t, []float64{s.PressureRatio, s.DensityRatio, s.TemperatureRatio}, r[4:7], 1e-10)
	}
}

func TestX28EdgeCases(t *testing.T) {
	_, e1 := ConicalShockFlowTaylorMaccoll(1.4, 0.9, 0.5)
	_, e2 := ConicalShockFlowTaylorMaccoll(1.4, 2.0, 0.1)
	_, e3 := ConicalShockWaveAngleTaylorMaccoll(1.4, 2.0, 1.2, ShockBranchWeak)
	_, _, e4 := ShockPolarVelocity(1.0, 2.0, 1.0)
	_, e5 := EndWallReflectedShockPressureRatio(1.4, 0.5)
	_, e6 := VibrationalGamma(1.4, 0.0, 300.0)
	_, e7 := VibrationalIsentropicMach(1.4, 3055.0, 300.0, 400.0)
	_, e8 := VibrationalNormalShock(1.4, 3055.0, 0.9, 300.0)
	for i, c := range []struct{ err, kind error }{{e1, ErrInvalidInput}, {e2, ErrNoValue}, {e3, ErrNoValue}, {e4, ErrInvalidInput},
		{e5, ErrInvalidInput}, {e6, ErrInvalidInput}, {e7, ErrInvalidInput}, {e8, ErrInvalidInput}} {
		if !errors.Is(c.err, c.kind) {
			t.Errorf("case %d: got %v", i, c.err)
		}
	}
	s := must(VibrationalNormalShock(1.4, 3055.0, 1.0, 300.0))
	u, v, _ := ShockPolarVelocity(1.4, 2.0, math.Pi/2)
	near(t, []float64{must(EndWallReflectedShockPressureRatio(1.4, 1.0)), s.PressureRatio, s.DensityRatio, s.TemperatureRatio, u, v + 1},
		[]float64{1, 1, 1, 1, 0.375, 1}, 1e-14)
}

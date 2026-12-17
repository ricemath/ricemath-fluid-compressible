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
	src := string(repoFile(t, "tests/expansion_x28/refs.rs"))
	_, rest, ok := strings.Cut(src, "const "+name+":")
	if !ok {
		t.Fatalf("refs.rs: no table %s", name)
	}
	body, _, _ := strings.Cut(rest, "];")
	rows := make([][]float64, 0, 8)
	for _, m := range regexp.MustCompile(`\[([^\[\]]*)\]`).FindAllStringSubmatch(body[strings.Index(body, "= &")+3:], -1) {
		var row []float64
		for _, f := range strings.Split(m[1], ",") {
			row = append(row, must(strconv.ParseFloat(strings.ReplaceAll(strings.TrimSpace(f), "_", ""), 64)))
		}
		rows = append(rows, row)
	}
	if len(rows) == 0 {
		t.Fatalf("refs.rs: table %s is empty", name)
	}
	return rows
}

func near(t *testing.T, what string, got, want, tol float64) {
	t.Helper()
	if math.Abs(got-want) > tol*math.Abs(want) {
		t.Errorf("%s: got %.15g, want %.15g", what, got, want)
	}
}

func TestX28ConicalMatchesRust(t *testing.T) {
	for _, r := range x28Rows(t, "CONE") {
		f := must(ConicalShockFlowTaylorMaccoll(r[0], r[1], r[2]))
		near(t, "cone angle", f.ConeAngle, r[3], 1e-9)
		near(t, "surface mach", f.SurfaceMach, r[4], 1e-9)
		near(t, "pressure", f.SurfacePressureRatio, r[5], 1e-9)
		small := must(ConicalShockFlowTaylorMaccoll(float32(r[0]), float32(r[1]), float32(r[2])))
		near(t, "f32 cone angle", float64(small.ConeAngle), r[3], 1e-3)
	}
}

func TestX28ConicalInverse(t *testing.T) {
	for _, r := range x28Rows(t, "CONE") {
		weak := must(ConicalShockWaveAngleTaylorMaccoll(r[0], r[1], r[3], ShockBranchWeak))
		strong := must(ConicalShockWaveAngleTaylorMaccoll(r[0], r[1], r[3], ShockBranchStrong))
		if weak >= strong || (math.Abs(weak-r[2]) > 1e-7 && math.Abs(strong-r[2]) > 1e-7) {
			t.Errorf("row %v: weak %g strong %g", r, weak, strong)
		}
		if mx := must(ConicalShockMaxConeAngleTaylorMaccoll(r[0], r[1])); mx < r[3] {
			t.Errorf("row %v: max %g below the cone angle", r, mx)
		}
	}
}

func TestX28PolarAndReflection(t *testing.T) {
	for _, r := range x28Rows(t, "POLAR") {
		theta, p, _ := ShockPolarPressure(r[0], r[1], r[2])
		near(t, "theta", theta, r[3], 1e-11)
		near(t, "p", p, r[5], 1e-11)
		u, v, _ := ShockPolarVelocity(r[0], r[1], r[2])
		near(t, "v/u", v/u, math.Tan(r[3]), 1e-11)
	}
	for _, r := range x28Rows(t, "REFL") {
		g := must(ObliqueShockRegularReflection(r[0], r[1], r[2], ShockBranchWeak))
		want := append(append([]float64{}, r[3:]...), r[5]-r[3])
		for i, x := range []float64{g.Deflection, g.IntermediateMach, g.ReflectedWaveAngle, g.DownstreamMach, g.PressureRatio, g.WallAngle} {
			near(t, "reflection", x, want[i], 1e-10)
		}
	}
	for _, r := range x28Rows(t, "END_WALL") {
		near(t, "p5/p2", must(EndWallReflectedShockPressureRatio(r[0], r[1])), r[2], 1e-11)
	}
}

func TestX28VibrationalMatchesRust(t *testing.T) {
	for _, r := range x28Rows(t, "VIB") {
		near(t, "gamma", must(VibrationalGamma(r[0], r[1], r[3])), r[4], 1e-11)
		near(t, "mach", must(VibrationalIsentropicMach(r[0], r[1], r[2], r[3])), r[5], 1e-11)
		near(t, "p0/p", must(VibrationalIsentropicPressureRatio(r[0], r[1], r[2], r[3])), r[6], 1e-11)
	}
	for _, r := range x28Rows(t, "VIB_SHOCK") {
		s := must(VibrationalNormalShock(r[0], r[1], r[2], r[3]))
		near(t, "p", s.PressureRatio, r[4], 1e-10)
		near(t, "rho", s.DensityRatio, r[5], 1e-10)
		near(t, "T", s.TemperatureRatio, r[6], 1e-10)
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
	near(t, "mach 1 end wall", must(EndWallReflectedShockPressureRatio(1.4, 1.0)), 1, 1e-15)
	if s := must(VibrationalNormalShock(1.4, 3055.0, 1.0, 300.0)); s.PressureRatio != 1 || s.DensityRatio != 1 || s.TemperatureRatio != 1 {
		t.Errorf("mach 1 shock: %v", s)
	}
	u, v, _ := ShockPolarVelocity(1.4, 2.0, math.Pi/2)
	near(t, "normal u", u, 0.375, 1e-14)
	if math.Abs(v) > 1e-14 {
		t.Errorf("normal v: %g", v)
	}
}

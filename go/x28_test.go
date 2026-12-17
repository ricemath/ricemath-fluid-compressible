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
	_, err := ConicalShockWaveAngleTaylorMaccoll(1.4, 2.0, 1.2, ShockBranchWeak)
	if !errors.Is(err, ErrNoValue) {
		t.Errorf("detached cone: %v", err)
	}
}

func TestX28PolarAndReflection(t *testing.T) {
	for _, r := range x28Rows(t, "POLAR") {
		theta, p, err := ShockPolarPressure(r[0], r[1], r[2])
		if err != nil {
			t.Fatal(err)
		}
		near(t, "theta", theta, r[3], 1e-11)
		near(t, "p", p, r[5], 1e-11)
		u, v, err := ShockPolarVelocity(r[0], r[1], r[2])
		if err != nil {
			t.Fatal(err)
		}
		near(t, "v/u", v/u, math.Tan(r[3]), 1e-11)
	}
	for _, r := range x28Rows(t, "REFL") {
		g := must(ObliqueShockRegularReflection(r[0], r[1], r[2], ShockBranchWeak))
		near(t, "deflection", g.Deflection, r[3], 1e-11)
		near(t, "m2", g.IntermediateMach, r[4], 1e-11)
		near(t, "beta2", g.ReflectedWaveAngle, r[5], 1e-10)
		near(t, "m3", g.DownstreamMach, r[6], 1e-10)
		near(t, "p3", g.PressureRatio, r[7], 1e-10)
		near(t, "wall", g.WallAngle, r[5]-r[3], 1e-10)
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
	bad := func(name string, err error, kind error) {
		t.Helper()
		if !errors.Is(err, kind) {
			t.Errorf("%s: got %v", name, err)
		}
	}
	_, err := ConicalShockFlowTaylorMaccoll(1.4, 0.9, 0.5)
	bad("mach<1", err, ErrInvalidInput)
	_, err = ConicalShockFlowTaylorMaccoll(1.4, 2.0, 0.1)
	bad("below Mach angle", err, ErrNoValue)
	_, _, err = ShockPolarVelocity(1.0, 2.0, 1.0)
	bad("gamma", err, ErrInvalidInput)
	_, err = EndWallReflectedShockPressureRatio(1.4, 0.5)
	bad("end wall mach", err, ErrInvalidInput)
	_, err = VibrationalGamma(1.4, 0.0, 300.0)
	bad("theta_v", err, ErrInvalidInput)
	_, err = VibrationalIsentropicMach(1.4, 3055.0, 300.0, 400.0)
	bad("static above total", err, ErrInvalidInput)
	_, err = VibrationalNormalShock(1.4, 3055.0, 0.9, 300.0)
	bad("shock mach", err, ErrInvalidInput)
	one := must(EndWallReflectedShockPressureRatio(1.4, 1.0))
	near(t, "mach 1 end wall", one, 1, 1e-15)
	s := must(VibrationalNormalShock(1.4, 3055.0, 1.0, 300.0))
	if s.PressureRatio != 1 || s.DensityRatio != 1 || s.TemperatureRatio != 1 {
		t.Errorf("mach 1 shock: %v", s)
	}
	u, v, err := ShockPolarVelocity(1.4, 2.0, math.Pi/2)
	if err != nil {
		t.Fatal(err)
	}
	near(t, "normal u", u, 0.375, 1e-14)
	if math.Abs(v) > 1e-14 {
		t.Errorf("normal v: %g", v)
	}
}

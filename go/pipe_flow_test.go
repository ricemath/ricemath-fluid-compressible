package fluidcompressible

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// pipeRefs reads the reference rows of tests/pipe_flow/refs.rs in place: the rows of ISO then ADI.
func pipeRefs(t *testing.T) (iso, adi [][]float64) {
	t.Helper()
	text, err := os.ReadFile("../tests/pipe_flow/refs.rs")
	if err != nil {
		t.Fatal(err)
	}
	var into *[][]float64
	for _, line := range strings.Split(string(text), "\n") {
		line = strings.TrimSpace(line)
		switch {
		case strings.Contains(line, "const ISO"):
			into = &iso
		case strings.Contains(line, "const ADI"):
			into = &adi
		case into != nil && strings.HasPrefix(line, "[") && strings.HasSuffix(line, "],"):
			var row []float64
			for _, f := range strings.Split(strings.Trim(line, "[],"), ",") {
				v, err := strconv.ParseFloat(strings.ReplaceAll(strings.TrimSpace(f), "_", ""), 64)
				if err != nil {
					t.Fatal(err)
				}
				row = append(row, v)
			}
			*into = append(*into, row)
		}
	}
	if len(iso) == 0 || len(adi) == 0 {
		t.Fatal("no reference rows")
	}
	return iso, adi
}

func pipeClose(t *testing.T, name string, got, want, tol float64) {
	t.Helper()
	if math.Abs(got-want) > tol*math.Abs(want) {
		t.Errorf("%s: got %v, want %v", name, got, want)
	}
}

func TestPipeFlowIsothermalMatchesIntegration(t *testing.T) {
	iso, _ := pipeRefs(t)
	for _, r := range iso {
		p1, g, tt, gc, f, l, d, p2 := r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7]
		flow, err := IsothermalMassFlux(p1, p2, tt, gc, f, l, d)
		if err != nil || flow.Choked {
			t.Fatal(err, flow)
		}
		pipeClose(t, "flux", flow.MassFlux, g, 1e-9)
		out, err := IsothermalOutletPressure(p1, g, tt, gc, f, l, d)
		if err != nil {
			t.Fatal(err)
		}
		pipeClose(t, "outlet", out, p2, 1e-9)
		in, err := IsothermalInletPressure(p2, g, tt, gc, f, l, d)
		if err != nil {
			t.Fatal(err)
		}
		pipeClose(t, "inlet", in, p1, 1e-9)
	}
}

func TestPipeFlowAdiabaticMatchesIntegration(t *testing.T) {
	_, adi := pipeRefs(t)
	const r, t1, p1 = 287.05, 300.0, 3.0e5
	for _, row := range adi {
		gamma, m1, n, m2, pr, tr := row[0], row[1], row[2], row[3], row[4], row[5]
		flow, err := AdiabaticMassFlux(gamma, p1, t1, p1*pr, r, n)
		if err != nil || flow.Choked {
			t.Fatal(err, flow)
		}
		pipeClose(t, "mach1", flow.Mach1, m1, 1e-8)
		pipeClose(t, "mach2", flow.Mach2, m2, 1e-8)
		pipeClose(t, "t2", flow.Temperature2, t1*tr, 1e-9)
		pipeClose(t, "flux", flow.MassFlux, p1*m1*math.Sqrt(gamma/(r*t1)), 1e-8)
	}
}

func TestPipeFlowChokeAndVolume(t *testing.T) {
	if r, err := IsothermalChokePressureRatio(0.0); r != 1 || err != nil {
		t.Fatal(r, err)
	}
	for _, n := range []float64{1e-6, 0.01, 0.5, 4, 40, 1e4, 1e8} {
		r, err := IsothermalChokePressureRatio(n)
		if err != nil {
			t.Fatal(err)
		}
		pipeClose(t, "choke equation", r*r-1-2*math.Log(r), n, 1e-9)
	}
	flow, err := IsothermalMassFlux(5e5, 1e4, 300.0, 287.05, 0.02, 100.0, 0.05)
	if err != nil || !flow.Choked {
		t.Fatal(err, flow)
	}
	pipeClose(t, "choked flux", flow.MassFlux, flow.OutletPressure/math.Sqrt(287.05*300), 1e-12)
	a, err := AdiabaticMassFlux(1.4, 3e5, 300.0, 1e3, 287.05, 32.0)
	if err != nil || !a.Choked || a.Mach2 != 1 {
		t.Fatal(err, a)
	}
	q, err := VolumetricFlowAtReference(2.0, 287.05, 101325.0, 273.15)
	if err != nil {
		t.Fatal(err)
	}
	pipeClose(t, "volume", q, 2*287.05*273.15/101325, 1e-14)
	var f32 float32
	f32, err = VolumetricFlowAtReference[float32](2, 287.05, 101325, 273.15)
	if err != nil {
		t.Fatal(err)
	}
	pipeClose(t, "volume f32", float64(f32), q, 1e-5)
}

func TestPipeFlowInvalidInputs(t *testing.T) {
	_, err := IsothermalMassFlux(0.0, 4.5e5, 300.0, 287.05, 0.02, 100.0, 0.05)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "p1" || !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	_, err = IsothermalMassFlux(5e5, 6e5, 300.0, 287.05, 0.02, 100.0, 0.05)
	if !errors.As(err, &in) || in.Name != "p2" {
		t.Fatal(err)
	}
	_, err = IsothermalChokePressureRatio(-1.0)
	if !errors.As(err, &in) || in.Name != "loss" {
		t.Fatal(err)
	}
	_, err = AdiabaticMassFlux(1.0, 3e5, 300.0, 2e5, 287.05, 32.0)
	if !errors.As(err, &in) || in.Name != "gamma" {
		t.Fatal(err)
	}
	_, err = VolumetricFlowAtReference(1.0, 287.05, 1e5, math.Inf(1))
	if !errors.As(err, &in) || in.Name != "reference_temperature" {
		t.Fatal(err)
	}
	_, err = IsothermalInletPressure(1e5, 1000.0, 300.0, 287.05, 0.02, 100.0, 0.05)
	if !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

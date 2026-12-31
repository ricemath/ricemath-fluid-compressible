package fluidcompressible

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func nozzleRows(t *testing.T, name string) [][]float64 {
	t.Helper()
	var out [][]float64
	for _, line := range strings.Split(string(repoFile(t, "tests/data/nozzle_reference.tsv")), "\n") {
		f := strings.Split(line, "\t")
		if strings.HasPrefix(line, "#") || f[0] != name {
			continue
		}
		var row []float64
		for _, s := range f[1:] {
			v, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatal(err)
			}
			row = append(row, v)
		}
		out = append(out, row)
	}
	if len(out) == 0 {
		t.Fatalf("no rows %s", name)
	}
	return out
}

// nozzleBlock reads the number rows of one `const NAME` block of a generated Rust reference file.
func rustRows(t *testing.T, rel, name string) [][]float64 {
	t.Helper()
	var out [][]float64
	in := false
	for _, line := range strings.Split(string(repoFile(t, rel)), "\n") {
		line = strings.TrimSpace(line)
		switch {
		case strings.Contains(line, "const "+name+":"):
			in = true
		case in && strings.HasPrefix(line, "["):
			var row []float64
			for _, s := range strings.Split(strings.Trim(line, "[],"), ",") {
				v, err := strconv.ParseFloat(strings.ReplaceAll(strings.TrimSpace(s), "_", ""), 64)
				if err != nil {
					t.Fatal(err)
				}
				row = append(row, v)
			}
			out = append(out, row)
		case in && strings.HasPrefix(line, "]"):
			return out
		}
	}
	t.Fatalf("no block %s", name)
	return nil
}

func rustConst(t *testing.T, name string) float64 {
	t.Helper()
	for _, line := range strings.Split(string(repoFile(t, "tests/pipeline/refs_compression.rs")), "\n") {
		if strings.Contains(line, "const "+name+":") {
			s := strings.TrimSuffix(strings.TrimSpace(line[strings.Index(line, "=")+1:]), ";")
			v, err := strconv.ParseFloat(strings.ReplaceAll(strings.TrimSpace(s), "_", ""), 64)
			if err != nil {
				t.Fatal(err)
			}
			return v
		}
	}
	t.Fatalf("no const %s", name)
	return 0
}

func nearRel(t *testing.T, got, want, tol float64, what string, err error) {
	t.Helper()
	if err != nil {
		t.Fatalf("%s: %v", what, err)
	}
	if math.Abs(got-want) > tol*math.Max(math.Abs(want), 1e-300) {
		t.Fatalf("%s: got %v want %v", what, got, want)
	}
}

// Given the nozzle reference rows, when each function runs, then it agrees with the tolerance of tests/nozzle.rs.
func TestNozzleReference(t *testing.T) {
	for _, r := range nozzleRows(t, "critical") {
		v, err := NozzleCriticalPressureRatio(r[0])
		nearRel(t, v, r[1], 1e-11, "critical", err)
	}
	for _, r := range nozzleRows(t, "choked_param") {
		v, err := NozzleChokedFlowParameter(r[0])
		nearRel(t, v, r[1], 1e-11, "choked_param", err)
	}
	for _, r := range nozzleRows(t, "param") {
		v, err := NozzleMassFlowParameter(r[1], r[0])
		nearRel(t, v, r[2], 1e-11, "param", err)
	}
	for _, r := range nozzleRows(t, "ratios") {
		tol := 1e-11
		if r[1] < 1.01 {
			tol = 1e-8
		}
		p, err := NozzleRatios(r[1], r[0])
		nearRel(t, p.R1, r[2], tol, "r1", err)
		nearRel(t, p.R2, r[3], tol, "r2", err)
		nearRel(t, p.R3, r[4], tol, "r3", err)
	}
	for _, r := range nozzleRows(t, "cf") {
		tol := 1e-11
		if r[1] < 1.01 {
			tol = 1e-8
		}
		v, err := NozzleThrustCoefficient(r[1], r[2], r[0])
		nearRel(t, v, r[3], tol, "cf", err)
	}
	for _, r := range nozzleRows(t, "regime") {
		g, err := NozzleRegimeOf(r[1], r[2], r[0])
		if err != nil || float64(g) != math.Round(r[3]) {
			t.Fatalf("regime %v: got %v %v", r, g, err)
		}
	}
	for _, r := range nozzleRows(t, "shock") {
		tol := 1e-10
		if r[1] < 1.01 {
			tol = 1e-7
		}
		s, err := NozzleShockLocation(r[1], r[2], r[0])
		nearRel(t, s.ShockMach, r[3], tol, "ms", err)
		nearRel(t, s.ShockAreaRatio, r[4], tol, "as", err)
		nearRel(t, s.ExitMach, r[5], tol, "me", err)
		nearRel(t, s.TotalPressureRatio, r[6], tol, "pt", err)
	}
	nozzleReferenceFlows(t)
}

// Given the nozzle flow reference rows, when each function runs, then it agrees with the tolerance of tests/nozzle.rs.
func nozzleReferenceFlows(t *testing.T) {
	t.Helper()
	for _, r := range nozzleRows(t, "choked_mdot") {
		v, err := NozzleChokedMassFlow(r[0], r[1], r[2], r[3], r[4])
		nearRel(t, v, r[5], 1e-11, "mdot", err)
		a, err := NozzleThroatAreaForMassFlow(r[5], r[1], r[2], r[3], r[4])
		nearRel(t, a, r[0], 1e-11, "area", err)
	}
	for _, r := range nozzleRows(t, "discharge") {
		d, err := NozzleDischargeMassFlow(r[0], r[1], r[2], r[3], r[4], r[5], r[6])
		nearRel(t, d.MassFlow, r[7], 1e-11, "discharge", err)
		if d.Choked != (math.Round(r[8]) == 1) {
			t.Fatalf("choked %v", r)
		}
	}
	for _, r := range nozzleRows(t, "cstar") {
		v, err := NozzleCharacteristicVelocity(r[0], r[1], r[2])
		nearRel(t, v, r[3], 1e-11, "c*", err)
	}
	for _, r := range nozzleRows(t, "isp") {
		v, err := NozzleSpecificImpulse(r[0], r[1])
		nearRel(t, v, r[2], 1e-11, "isp", err)
	}
	v, err := NozzleThrust(0.001, 1e6, 1.5)
	nearRel(t, v, 1500, 1e-15, "thrust", err)
}

func wantInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != name {
		t.Fatalf("want invalid input %s, got %v", name, err)
	}
}

// Given invalid nozzle inputs, when a function runs, then it names the input; a shock outside ShockInside has no value.
func TestNozzleInvalid(t *testing.T) {
	_, err := NozzleCriticalPressureRatio(1.0)
	wantInvalid(t, err, "gamma")
	_, err = NozzleMassFlow(0.0, 1, 1e6, 300, 1.4, 287)
	wantInvalid(t, err, "area")
	_, err = NozzleDischargeMassFlow(1.0, 1e6, 300, 2e6, 1.4, 287, 1)
	wantInvalid(t, err, "back_pressure")
	_, err = NozzleRatios(0.5, 1.4)
	wantInvalid(t, err, "area_ratio")
	_, err = NozzleRegimeOf(2.0, 1.5, 1.4)
	wantInvalid(t, err, "back_pressure_ratio")
	_, err = NozzleShockLocation(2.0, 0.95, 1.4)
	if !errors.Is(err, ErrNoValue) {
		t.Fatalf("want no value, got %v", err)
	}
}

// formulaOf turns a reference number into a formula; the reference rows hold small whole numbers.
func formulaOf(x float64) PipelineFormula {
	return PipelineFormula(uint8(math.Round(x)))
}

func pipeCase(row []float64) (PipelineFormula, PipelineInput[float64], float64) {
	i := NewPipelineInput(row[1], row[2], row[3], row[4], row[5], row[6])
	i.ZAvg, i.Efficiency, i.Viscosity = row[7], row[8], row[9]
	return formulaOf(row[0]), i, row[10]
}

// Given the generated pipeline cases, when flow and the four inverses run, then they agree with tests/pipeline.rs.
func TestPipelineReference(t *testing.T) {
	for _, r := range rustRows(t, "tests/pipeline/refs.rs", "PAGE") {
		i := NewPipelineInput(0.693, 277.15, 160000, 0.340, 9.0e6, 2.0e6)
		i.Efficiency = r[1]
		q, err := PipelineFlow(formulaOf(r[0]), i)
		nearRel(t, q, r[3], 1e-12, "page", err)
		nearRel(t, q, r[2], 1e-5, "page text", err)
	}
	cases := rustRows(t, "tests/pipeline/refs.rs", "CASES")
	if len(cases) != 60 {
		t.Fatalf("cases %d", len(cases))
	}
	for _, r := range cases {
		f, i, want := pipeCase(r)
		q, err := PipelineFlow(f, i)
		nearRel(t, q, want, 1e-12, "flow", err)
		p1, err := PipelineInletPressure(f, i, want)
		nearRel(t, p1, i.P1, 1e-10, "p1", err)
		p2, err := PipelineOutletPressure(f, i, want)
		nearRel(t, p2, i.P2, 1e-10, "p2", err)
		l, err := PipelineLength(f, i, want)
		nearRel(t, l, i.Length, 1e-10, "length", err)
		d, err := PipelineDiameter(f, i, want)
		nearRel(t, d, i.Diameter, 1e-10, "diameter", err)
	}
}

// Given the page input, when PipelineFlowAll runs, then it equals the eight single flows; an invalid input errors.
func TestPipelineFlowAllAndInvalid(t *testing.T) {
	i := NewPipelineInput(0.693, 277.15, 160000, 0.340, 9.0e6, 2.0e6)
	all, err := PipelineFlowAll(i)
	if err != nil {
		t.Fatal(err)
	}
	for k, q := range all {
		one, flowErr := PipelineFlow(PipelineFormula(k), i)
		if flowErr != nil {
			t.Fatalf("formula %d: %v", k, flowErr)
		}
		if q != one {
			t.Fatalf("formula %d", k)
		}
	}
	bad := i
	bad.P2 = bad.P1
	_, err = PipelineFlowAll(bad)
	wantInvalid(t, err, "p2")
	bad = i
	bad.SG = 0
	_, err = PipelineFlow(PipelineWeymouth, bad)
	wantInvalid(t, err, "sg")
	_, err = PipelineOutletPressure(PipelineWeymouth, i, 1e9)
	if !errors.Is(err, ErrNoValue) {
		t.Fatalf("want no value, got %v", err)
	}
}

// Given NaN in a field ignored by a pipeline calculation, when it runs, then it names that invalid field.
func TestPipelineIgnoredFieldsRejectNaN(t *testing.T) {
	pipelineIgnoredFieldsRejectNaN[float32](t)
	pipelineIgnoredFieldsRejectNaN[float64](t)
}

func pipelineIgnoredFieldsRejectNaN[T Float](t *testing.T) {
	t.Helper()
	i := NewPipelineInput[T](0.693, 277.15, 160000, 0.340, 9.0e6, 2.0e6)
	q, err := PipelineFlow(PipelineWeymouth, i)
	if err != nil {
		t.Fatal(err)
	}
	bad := i
	bad.Viscosity = T(math.NaN())
	_, err = PipelineFlow(PipelineWeymouth, bad)
	wantInvalid(t, err, "viscosity")
	_, err = PipelineFlowAll(bad)
	wantInvalid(t, err, "viscosity")
	bad = i
	bad.P1 = T(math.NaN())
	_, err = PipelineInletPressure(PipelineWeymouth, bad, q)
	wantInvalid(t, err, "p1")
	bad = i
	bad.P2 = T(math.NaN())
	_, err = PipelineOutletPressure(PipelineWeymouth, bad, q)
	wantInvalid(t, err, "p2")
	bad = i
	bad.Length = T(math.NaN())
	_, err = PipelineLength(PipelineWeymouth, bad, q)
	wantInvalid(t, err, "length")
	bad = i
	bad.Diameter = T(math.NaN())
	_, err = PipelineDiameter(PipelineWeymouth, bad, q)
	wantInvalid(t, err, "diameter")
}

// Given the compression reference values, when each function runs, then it agrees with tests/compression.rs.
func TestCompressionReference(t *testing.T) {
	v, err := IsothermalWorkCompression(1e5, 1e6, 300.0, 1.0)
	nearRel(t, v, rustConst(t, "ISO_WORK"), 1e-13, "iso", err)
	v, err = IsentropicWorkCompression(300.0, 1.4, 1e5, 1e6, 1.0, 0.78)
	nearRel(t, v, rustConst(t, "ISEN_WORK"), 1e-13, "isen", err)
	v, err = IsentropicTRiseCompression(286.8, 54050.0, 432400.0, 1.4, 1.0)
	nearRel(t, v, rustConst(t, "T_RISE_ETA1"), 1e-13, "trise1", err)
	v, err = IsentropicTRiseCompression(286.8, 54050.0, 432400.0, 1.4, 0.78)
	nearRel(t, v, rustConst(t, "T_RISE_ETA078"), 1e-13, "trise078", err)
	n, err := PolytropicExponent(1.4, 0.78)
	nearRel(t, n, rustConst(t, "POLY_EXP"), 1e-13, "n", err)
	e, err := PolytropicEfficiencyFromExponent(1.4, n)
	nearRel(t, e, 0.78, 1e-13, "eta_p", err)
	s, err := IsentropicEfficiencyFromPolytropic(10.0, 1.4, 0.78)
	nearRel(t, s, rustConst(t, "ETA_S"), 1e-13, "eta_s", err)
	e, err = PolytropicEfficiencyFromIsentropic(10.0, 1.4, s)
	nearRel(t, e, 0.78, 1e-12, "eta_p back", err)
	w, err := CompressionPower(100.0, 2.0)
	nearRel(t, w, 200, 1e-15, "power", err)
	w, err = CompressionPowerMass(100.0, 0.02, 4.0)
	nearRel(t, w, 20000, 1e-15, "power mass", err)
	_, err = IsentropicWorkCompression(300.0, 1.0, 1e5, 1e6, 1.0, 0.78)
	wantInvalid(t, err, "k")
	_, err = IsentropicTRiseCompression(300.0, 1e5, 1e6, 1.4, 1.5)
	wantInvalid(t, err, "eta")
	_, err = CompressionPower(0.0, 1.0)
	wantInvalid(t, err, "work_per_mol")
}

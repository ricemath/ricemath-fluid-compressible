package fluidcompressible

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type smoothCase struct {
	plain func(g, m float64) (float64, error)
	u     func(g, m Measured[float64]) (Uncertain[float64], error)
	prop  func(v, s []float64, c [][]float64) (Propagated[float64], error)
}

func smoothCases() map[string]smoothCase {
	return map[string]smoothCase{
		"isentropic_temperature_ratio":   {IsentropicTemperatureRatio[float64], IsentropicTemperatureRatioU[float64], IsentropicTemperatureRatioPropagate[float64]},
		"isentropic_pressure_ratio":      {IsentropicPressureRatio[float64], IsentropicPressureRatioU[float64], IsentropicPressureRatioPropagate[float64]},
		"isentropic_density_ratio":       {IsentropicDensityRatio[float64], IsentropicDensityRatioU[float64], IsentropicDensityRatioPropagate[float64]},
		"isentropic_area_ratio":          {IsentropicAreaRatio[float64], IsentropicAreaRatioU[float64], IsentropicAreaRatioPropagate[float64]},
		"fanno_temperature_ratio":        {FannoTemperatureRatio[float64], FannoTemperatureRatioU[float64], FannoTemperatureRatioPropagate[float64]},
		"fanno_pressure_ratio":           {FannoPressureRatio[float64], FannoPressureRatioU[float64], FannoPressureRatioPropagate[float64]},
		"fanno_density_ratio":            {FannoDensityRatio[float64], FannoDensityRatioU[float64], FannoDensityRatioPropagate[float64]},
		"fanno_velocity_ratio":           {FannoVelocityRatio[float64], FannoVelocityRatioU[float64], FannoVelocityRatioPropagate[float64]},
		"normal_shock_mach":              {NormalShockMach[float64], NormalShockMachU[float64], NormalShockMachPropagate[float64]},
		"normal_shock_pressure_ratio":    {NormalShockPressureRatio[float64], NormalShockPressureRatioU[float64], NormalShockPressureRatioPropagate[float64]},
		"normal_shock_density_ratio":     {NormalShockDensityRatio[float64], NormalShockDensityRatioU[float64], NormalShockDensityRatioPropagate[float64]},
		"normal_shock_temperature_ratio": {NormalShockTemperatureRatio[float64], NormalShockTemperatureRatioU[float64], NormalShockTemperatureRatioPropagate[float64]},
		"rayleigh_pressure_ratio":        {RayleighPressureRatio[float64], RayleighPressureRatioU[float64], RayleighPressureRatioPropagate[float64]},
		"rayleigh_density_ratio":         {RayleighDensityRatio[float64], RayleighDensityRatioU[float64], RayleighDensityRatioPropagate[float64]},
		"rayleigh_velocity_ratio":        {RayleighVelocityRatio[float64], RayleighVelocityRatioU[float64], RayleighVelocityRatioPropagate[float64]},
		"rayleigh_temperature_ratio":     {RayleighTemperatureRatio[float64], RayleighTemperatureRatioU[float64], RayleighTemperatureRatioPropagate[float64]},
		"prandtl_meyer_angle":            {PrandtlMeyerAngle[float64], PrandtlMeyerAngleU[float64], PrandtlMeyerAnglePropagate[float64]},
	}
}

func relClose(a, b, tol float64) bool {
	return math.Abs(a-b) <= tol*math.Max(math.Abs(b), 1e-300)+1e-300
}

// Scenario "Smooth reference replay" and "Smooth function API coverage".
func TestSmoothReferenceReplay(t *testing.T) {
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	require(t, err == nil, err)
	cases := smoothCases()
	seen := map[string]int{}
	for _, line := range strings.Split(string(data), "\n") {
		f := strings.Split(line, "\t")
		c, ok := cases[f[0]]
		if line == "" || line[0] == '#' || !ok {
			continue
		}
		n := func(i int) float64 { return must(strconv.ParseFloat(f[i], 64)) }
		g, m, ug, um, o := n(2), n(3), 0.0, 0.0, 6
		withStd := f[4] != ""
		if withStd {
			ug, um = n(4), n(5)
		} else {
			o = 5 // rows of derivative-only functions have no standard deviations
		}
		plain, err := c.plain(g, m)
		require(t, err == nil, f[0], err)
		r, err := c.u(Measured[float64]{Value: g, StdDev: ug}, Measured[float64]{Value: m, StdDev: um})
		require(t, err == nil, f[0], err)
		require(t, math.Float64bits(r.Value) == math.Float64bits(plain), f[0], "bits")
		p, err := c.prop([]float64{g, m}, []float64{ug, um}, nil)
		require(t, err == nil, f[0], err)
		require(t, p.Output.Value == r.Value && p.Output.StdDev == r.StdDev, f[0])
		require(t, relClose(r.Value, n(o), 1e-13), f[0], r.Value, n(o))
		require(t, relClose(p.Gradient[0], n(o+1), 1e-11) && relClose(p.Gradient[1], n(o+2), 1e-11), f[0], p.Gradient, f[o+1], f[o+2])
		if withStd {
			require(t, relClose(r.StdDev, n(o+3), 1e-11), f[0], r.StdDev, n(o+3))
		}
		seen[f[0]]++
	}
	for name := range cases {
		require(t, seen[name] > 0, "no reference row for", name)
	}
}

// Scenario "Reference fixture integrity": the standalone copy is the canonical table.
func TestSmoothFixtureCopyIsIdentical(t *testing.T) {
	canon, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Skip("canonical table is not next to the module")
	}
	standalone, err := os.ReadFile("testdata/uncertain_reference.tsv")
	require(t, err == nil && bytes.Equal(canon, standalone), err)
}

// Scenario "Smooth propagation and units": correlation and exact inputs.
func TestSmoothCorrelationAndExact(t *testing.T) {
	v, s := []float64{1.4, 2}, []float64{0.01, 0.05}
	ind, err := IsentropicTemperatureRatioPropagate(v, s, nil)
	require(t, err == nil, err)
	g := ind.Gradient
	want := math.Sqrt(g[0]*g[0]*s[0]*s[0] + g[1]*g[1]*s[1]*s[1])
	require(t, relClose(ind.Output.StdDev, want, 1e-14), ind.Output.StdDev, want)
	cor, err := IsentropicTemperatureRatioPropagate(v, s, [][]float64{{1, 0.5}, {0.5, 1}})
	require(t, err == nil, err)
	want = math.Sqrt(g[0]*g[0]*s[0]*s[0] + g[1]*g[1]*s[1]*s[1] + 2*0.5*g[0]*g[1]*s[0]*s[1])
	require(t, relClose(cor.Output.StdDev, want, 1e-14), cor.Output.StdDev, want)
	ex, err := IsentropicTemperatureRatioU(Exact(1.4), Exact(2.0))
	require(t, err == nil && ex.StdDev == 0 && ex.Value == must(IsentropicTemperatureRatio(1.4, 2.0)), ex, err)
	_, err = IsentropicTemperatureRatioPropagate(v, s, [][]float64{{1, 0.5}, {0.4, 1}})
	require(t, errors.Is(err, ErrBadCorrelation), err)
	_, err = IsentropicTemperatureRatioPropagate(v[:1], s[:1], nil)
	require(t, errors.Is(err, ErrInvalidInput), err)
	// float32 works and rounds once
	r32, err := FannoTemperatureRatioU(Measured[float32]{Value: 1.4, StdDev: 0.01}, Measured[float32]{Value: 2, StdDev: 0.05})
	require(t, err == nil && r32.StdDev > 0, err)
}

// Scenario "Smooth diagnostics".
func TestSmoothDiagnostics(t *testing.T) {
	var bs *BadStdDevError
	_, err := FannoPressureRatioU(Measured[float64]{Value: 1.4, StdDev: -1}, Exact(2.0))
	require(t, errors.As(err, &bs) && bs.Input == "gamma", err)
	_, err = FannoPressureRatioU(Exact(1.4), Measured[float64]{Value: 2, StdDev: math.NaN()})
	require(t, errors.As(err, &bs) && bs.Input == "mach", err)
	var iv *InvalidInputError
	_, err = NormalShockMachU(Exact(1.4), Exact(0.5))
	require(t, errors.As(err, &iv) && iv.Name == "mach", err)
	_, err = IsentropicAreaRatioU(Exact(1.0), Exact(2.0))
	require(t, errors.As(err, &iv) && iv.Name == "gamma", err)
	// near_limit keeps the full result.
	r, err := NormalShockPressureRatioU(Measured[float64]{Value: 1.4, StdDev: 0.01}, Measured[float64]{Value: 1.02, StdDev: 0.05})
	plain := must(NormalShockPressureRatio(1.4, 1.02))
	require(t, err == nil && r.Warning != nil && r.Warning.String() == "near_limit: mach" && r.Value == plain && r.StdDev > 0, r, err)
	r, err = IsentropicTemperatureRatioU(Measured[float64]{Value: 1.01, StdDev: 0.01}, Exact(2.0))
	require(t, err == nil && r.Warning != nil && r.Warning.Input == "gamma", r, err)
	r, err = RayleighVelocityRatioU(Exact(1.4), Measured[float64]{Value: 0, StdDev: 0.1})
	require(t, err == nil && r.Warning != nil && r.Warning.Input == "mach", r, err)
}

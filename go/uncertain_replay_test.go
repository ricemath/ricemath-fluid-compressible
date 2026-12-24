package fluidcompressible

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// refOut is one output of a replayed function: the propagated result and the plain value.
type refOut struct {
	p     Propagated[float64]
	plain float64
}

type refFn struct {
	n    int
	outs []string // output suffixes after ':'; nil for one output
	run  func(br string, v, u []float64) ([]refOut, error)
}

func refRegime(br string) Regime {
	if br == "sub" {
		return RegimeSubsonic
	}
	return RegimeSupersonic
}

func refBranch(br string) ShockBranch {
	if br == "strong" {
		return ShockBranchStrong
	}
	return ShockBranchWeak
}

func single(plain func() (float64, error), p func() (Propagated[float64], error)) ([]refOut, error) {
	pv, err := plain()
	if err != nil {
		return nil, err
	}
	pp, err := p()
	return []refOut{{pp, pv}}, err
}

func two(plain func(g, x float64) (float64, error), p func(v, u []float64, c [][]float64) (Propagated[float64], error)) refFn {
	return refFn{n: 2, run: func(_ string, v, u []float64) ([]refOut, error) {
		return single(func() (float64, error) { return plain(v[0], v[1]) }, func() (Propagated[float64], error) { return p(v, u, nil) })
	}}
}

func three(plain func(g, x, y float64) (float64, error), p func(v, u []float64, c [][]float64) (Propagated[float64], error)) refFn {
	return refFn{n: 3, run: func(_ string, v, u []float64) ([]refOut, error) {
		return single(func() (float64, error) { return plain(v[0], v[1], v[2]) }, func() (Propagated[float64], error) { return p(v, u, nil) })
	}}
}

func withRegime(plain func(g, x float64, r Regime) (float64, error), p func(v, u []float64, c [][]float64, r Regime) (Propagated[float64], error)) refFn {
	return refFn{n: 2, run: func(br string, v, u []float64) ([]refOut, error) {
		r := refRegime(br)
		return single(func() (float64, error) { return plain(v[0], v[1], r) }, func() (Propagated[float64], error) { return p(v, u, nil, r) })
	}}
}

func refFns() map[string]refFn {
	return map[string]refFn{
		"fanno_friction_parameter":                   two(FannoFrictionParameter[float64], FannoFrictionParameterPropagate[float64]),
		"fanno_mach_from_friction_parameter":         withRegime(FannoMachFromFrictionParameter[float64], FannoMachFromFrictionParameterPropagate[float64]),
		"fanno_mach_from_total_pressure_ratio":       withRegime(FannoMachFromTotalPressureRatio[float64], FannoMachFromTotalPressureRatioPropagate[float64]),
		"isentropic_mach_from_area_ratio":            withRegime(IsentropicMachFromAreaRatio[float64], IsentropicMachFromAreaRatioPropagate[float64]),
		"rayleigh_mach_from_total_temperature_ratio": withRegime(RayleighMachFromTotalTemperatureRatio[float64], RayleighMachFromTotalTemperatureRatioPropagate[float64]),
		"rayleigh_mach_from_total_pressure_ratio":    withRegime(RayleighMachFromTotalPressureRatio[float64], RayleighMachFromTotalPressureRatioPropagate[float64]),
		"rayleigh_mach_from_pressure_ratio":          two(RayleighMachFromPressureRatio[float64], RayleighMachFromPressureRatioPropagate[float64]),
		"normal_shock_total_pressure_ratio":          two(NormalShockTotalPressureRatio[float64], NormalShockTotalPressureRatioPropagate[float64]),
		"normal_shock_pitot_ratio":                   two(NormalShockPitotRatio[float64], NormalShockPitotRatioPropagate[float64]),
		"oblique_shock_deflection":                   three(ObliqueShockDeflection[float64], ObliqueShockDeflectionPropagate[float64]),
		"oblique_shock_downstream_mach":              three(ObliqueShockDownstreamMach[float64], ObliqueShockDownstreamMachPropagate[float64]),
		"oblique_shock_max_deflection":               two(ObliqueShockMaxDeflection[float64], ObliqueShockMaxDeflectionPropagate[float64]),
		"oblique_shock_max_deflection_wave_angle":    two(ObliqueShockMaxDeflectionWaveAngle[float64], ObliqueShockMaxDeflectionWaveAnglePropagate[float64]),
		"oblique_shock_sonic_wave_angle":             two(ObliqueShockSonicWaveAngle[float64], ObliqueShockSonicWaveAnglePropagate[float64]),
		"oblique_shock_sonic_deflection":             two(ObliqueShockSonicDeflection[float64], ObliqueShockSonicDeflectionPropagate[float64]),
		"end_wall_reflected_shock_pressure_ratio":    two(EndWallReflectedShockPressureRatio[float64], EndWallReflectedShockPressureRatioPropagate[float64]),
		"vibrational_gamma":                          three(VibrationalGamma[float64], VibrationalGammaPropagate[float64]),
		"oblique_shock_wave_angle": {n: 3, run: func(br string, v, u []float64) ([]refOut, error) {
			b := refBranch(br)
			return single(func() (float64, error) { return ObliqueShockWaveAngle(v[0], v[1], v[2], b) },
				func() (Propagated[float64], error) { return ObliqueShockWaveAnglePropagate(v, u, nil, b) })
		}},
		"conical_shock_max_cone_angle_taylor_maccoll": two(ConicalShockMaxConeAngleTaylorMaccoll[float64], ConicalShockMaxConeAngleTaylorMaccollPropagate[float64]),
		"conical_shock_wave_angle_taylor_maccoll": {n: 3, run: func(br string, v, u []float64) ([]refOut, error) {
			b := refBranch(br)
			return single(func() (float64, error) { return ConicalShockWaveAngleTaylorMaccoll(v[0], v[1], v[2], b) },
				func() (Propagated[float64], error) { return ConicalShockWaveAngleTaylorMaccollPropagate(v, u, nil, b) })
		}},
		"vibrational_isentropic_mach": {n: 4, run: func(_ string, v, u []float64) ([]refOut, error) {
			return single(func() (float64, error) { return VibrationalIsentropicMach(v[0], v[1], v[2], v[3]) },
				func() (Propagated[float64], error) { return VibrationalIsentropicMachPropagate(v, u, nil) })
		}},
		"vibrational_isentropic_pressure_ratio": {n: 4, run: func(_ string, v, u []float64) ([]refOut, error) {
			return single(func() (float64, error) { return VibrationalIsentropicPressureRatio(v[0], v[1], v[2], v[3]) },
				func() (Propagated[float64], error) { return VibrationalIsentropicPressureRatioPropagate(v, u, nil) })
		}},
		"shock_polar_velocity": {n: 3, outs: []string{"u", "v"}, run: func(_ string, v, u []float64) ([]refOut, error) {
			pu, pv, err := ShockPolarVelocity(v[0], v[1], v[2])
			if err != nil {
				return nil, err
			}
			r, err := ShockPolarVelocityPropagate(v, u, nil)
			return []refOut{{r.U, pu}, {r.V, pv}}, err
		}},
		"shock_polar_pressure": {n: 3, outs: []string{"deflection", "pressure_ratio"}, run: func(_ string, v, u []float64) ([]refOut, error) {
			pt, pp, err := ShockPolarPressure(v[0], v[1], v[2])
			if err != nil {
				return nil, err
			}
			r, err := ShockPolarPressurePropagate(v, u, nil)
			return []refOut{{r.Deflection, pt}, {r.PressureRatio, pp}}, err
		}},
		"oblique_shock_regular_reflection": {n: 3, outs: []string{"deflection", "intermediate_mach", "reflected_wave_angle", "wall_angle", "downstream_mach", "pressure_ratio"}, run: func(br string, v, u []float64) ([]refOut, error) {
			b := refBranch(br)
			s, err := ObliqueShockRegularReflection(v[0], v[1], v[2], b)
			if err != nil {
				return nil, err
			}
			r, err := ObliqueShockRegularReflectionPropagate(v, u, nil, b)
			return []refOut{{r.Deflection, s.Deflection}, {r.IntermediateMach, s.IntermediateMach}, {r.ReflectedWaveAngle, s.ReflectedWaveAngle}, {r.WallAngle, s.WallAngle}, {r.DownstreamMach, s.DownstreamMach}, {r.PressureRatio, s.PressureRatio}}, err
		}},
		"vibrational_normal_shock": {n: 4, outs: []string{"pressure_ratio", "density_ratio", "temperature_ratio"}, run: func(_ string, v, u []float64) ([]refOut, error) {
			s, err := VibrationalNormalShock(v[0], v[1], v[2], v[3])
			if err != nil {
				return nil, err
			}
			r, err := VibrationalNormalShockPropagate(v, u, nil)
			return []refOut{{r.PressureRatio, s.PressureRatio}, {r.DensityRatio, s.DensityRatio}, {r.TemperatureRatio, s.TemperatureRatio}}, err
		}},
		"conical_shock_flow_taylor_maccoll": {n: 3, outs: []string{"cone_angle", "surface_mach", "surface_pressure_ratio"}, run: func(_ string, v, u []float64) ([]refOut, error) {
			s, err := ConicalShockFlowTaylorMaccoll(v[0], v[1], v[2])
			if err != nil {
				return nil, err
			}
			r, err := ConicalShockFlowTaylorMaccollPropagate(v, u, nil)
			return []refOut{{r.ConeAngle, s.ConeAngle}, {r.SurfaceMach, s.SurfaceMach}, {r.SurfacePressureRatio, s.SurfacePressureRatio}}, err
		}},
	}
}

func refClose(a, b float64) bool { return math.Abs(a-b) <= 1e-9*math.Abs(b)+1e-13 }

// peakClose is the tolerance of the derivatives of the largest cone angle: the golden-section
// search finds the peak wave angle to about 1e-8 and a partial derivative changes at first order with it.
func peakClose(a, b float64) bool { return math.Abs(a-b) <= 1e-6*math.Abs(b)+1e-13 }

// replayClose picks the tolerance of the reference rows of a function.
func replayClose(name string) func(a, b float64) bool {
	if name == "conical_shock_max_cone_angle_taylor_maccoll" {
		return peakClose
	}
	return refClose
}

// replayRow splits the numbers of a row into inputs, standard deviations and reference values.
func replayRow(fn refFn, fields []string) (v, u, ref []float64) {
	var nums []float64
	for _, s := range fields {
		if s != "" {
			nums = append(nums, must(strconv.ParseFloat(s, 64)))
		}
	}
	n := fn.n
	if n == 2 && len(nums) == 8 { // gamma, x, u_gamma, u_x, value, gradient, std_dev
		return nums[:2], nums[2:4], nums[4:7]
	}
	u = make([]float64, n)
	for i := range u {
		u[i] = 1e-5 * float64(i+1) * math.Abs(nums[i])
	}
	return nums[:n], u, nums[n : 2*n+1]
}

// replayOutput gives the index of the named output of a function.
func replayOutput(t *testing.T, fn refFn, suffix, row string) int {
	if fn.outs == nil {
		return 0
	}
	for i, o := range fn.outs {
		if o == suffix {
			return i
		}
	}
	require(t, false, "unknown output", row)
	return 0
}

// Scenario "Complete reference replay": the functions that cross seams, take a regime or a branch,
// or have several outputs. Each row gives value, gradient and standard deviation, and the
// plain bits of the nominal value.
func TestCompleteReferenceReplay(t *testing.T) {
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	require(t, err == nil, err)
	fns := refFns()
	seen := map[string]int{}
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || line[0] == '#' {
			continue
		}
		f := strings.Split(line, "\t")
		name, suffix, _ := strings.Cut(f[0], ":")
		if suffix == "" && name == "conical_shock_flow_taylor_maccoll" {
			suffix = f[1] // these rows name the output in the branch column
		}
		fn, ok := fns[name]
		if !ok {
			continue
		}
		v, u, ref := replayRow(fn, f[2:])
		n := fn.n
		k := replayOutput(t, fn, suffix, f[0])
		zero := make([]float64, n)
		outs, err := fn.run(f[1], v, zero)
		require(t, err == nil, line, err)
		o := outs[k]
		require(t, math.Float64bits(o.p.Output.Value) == math.Float64bits(o.plain), line, "plain bits")
		require(t, refClose(o.p.Output.Value, ref[0]), line, o.p.Output.Value, ref[0])
		require(t, o.p.Output.StdDev == 0, line)
		for i := 0; i < n; i++ {
			require(t, replayClose(name)(float64(o.p.Gradient[i]), ref[i+1]), line, i, o.p.Gradient[i], ref[i+1])
		}
		outs, err = fn.run(f[1], v, u)
		require(t, err == nil, line, err)
		var sum float64
		for i := 0; i < n; i++ {
			d := ref[i+1] * u[i]
			sum += d * d
		}
		require(t, replayClose(name)(outs[k].p.Output.StdDev, math.Sqrt(sum)), line, outs[k].p.Output.StdDev, math.Sqrt(sum))
		seen[name+":"+suffix]++
	}
	for name, fn := range fns {
		if fn.outs == nil {
			require(t, seen[name+":"] > 0, "no reference row for", name)
		}
		for _, o := range fn.outs {
			require(t, seen[name+":"+o] > 0, "no reference row for", name, o)
		}
	}
}

//go:build cgo

package fluidcompressiblecgo

import (
    "errors"
    "fmt"
    "math"
    "sync"
    "testing"

    fc "github.com/ricemath/ricemath-fluid-compressible-rust/go"
    "github.com/ricemath/ricemath-fluid-compressible-rust/go/internal/fixture"
)

type pair struct { name string; go64, c64, go32, c32 any }

var functions = []pair{
    {"isentropic_temperature_ratio", fc.IsentropicTemperatureRatio[float64], IsentropicTemperatureRatio, fc.IsentropicTemperatureRatio[float32], IsentropicTemperatureRatioF32},
    {"isentropic_pressure_ratio", fc.IsentropicPressureRatio[float64], IsentropicPressureRatio, fc.IsentropicPressureRatio[float32], IsentropicPressureRatioF32},
    {"isentropic_density_ratio", fc.IsentropicDensityRatio[float64], IsentropicDensityRatio, fc.IsentropicDensityRatio[float32], IsentropicDensityRatioF32},
    {"isentropic_area_ratio", fc.IsentropicAreaRatio[float64], IsentropicAreaRatio, fc.IsentropicAreaRatio[float32], IsentropicAreaRatioF32},
    {"isentropic_mach_from_temperature_ratio", fc.IsentropicMachFromTemperatureRatio[float64], IsentropicMachFromTemperatureRatio, fc.IsentropicMachFromTemperatureRatio[float32], IsentropicMachFromTemperatureRatioF32},
    {"isentropic_mach_from_pressure_ratio", fc.IsentropicMachFromPressureRatio[float64], IsentropicMachFromPressureRatio, fc.IsentropicMachFromPressureRatio[float32], IsentropicMachFromPressureRatioF32},
    {"isentropic_mach_from_density_ratio", fc.IsentropicMachFromDensityRatio[float64], IsentropicMachFromDensityRatio, fc.IsentropicMachFromDensityRatio[float32], IsentropicMachFromDensityRatioF32},
    {"isentropic_mach_from_area_ratio", fc.IsentropicMachFromAreaRatio[float64], IsentropicMachFromAreaRatio, fc.IsentropicMachFromAreaRatio[float32], IsentropicMachFromAreaRatioF32},
    {"normal_shock_mach", fc.NormalShockMach[float64], NormalShockMach, fc.NormalShockMach[float32], NormalShockMachF32},
    {"normal_shock_pressure_ratio", fc.NormalShockPressureRatio[float64], NormalShockPressureRatio, fc.NormalShockPressureRatio[float32], NormalShockPressureRatioF32},
    {"normal_shock_density_ratio", fc.NormalShockDensityRatio[float64], NormalShockDensityRatio, fc.NormalShockDensityRatio[float32], NormalShockDensityRatioF32},
    {"normal_shock_temperature_ratio", fc.NormalShockTemperatureRatio[float64], NormalShockTemperatureRatio, fc.NormalShockTemperatureRatio[float32], NormalShockTemperatureRatioF32},
    {"normal_shock_total_pressure_ratio", fc.NormalShockTotalPressureRatio[float64], NormalShockTotalPressureRatio, fc.NormalShockTotalPressureRatio[float32], NormalShockTotalPressureRatioF32},
    {"normal_shock_pitot_ratio", fc.NormalShockPitotRatio[float64], NormalShockPitotRatio, fc.NormalShockPitotRatio[float32], NormalShockPitotRatioF32},
    {"oblique_shock_deflection", fc.ObliqueShockDeflection[float64], ObliqueShockDeflection, fc.ObliqueShockDeflection[float32], ObliqueShockDeflectionF32},
    {"oblique_shock_downstream_mach", fc.ObliqueShockDownstreamMach[float64], ObliqueShockDownstreamMach, fc.ObliqueShockDownstreamMach[float32], ObliqueShockDownstreamMachF32},
    {"oblique_shock_max_deflection", fc.ObliqueShockMaxDeflection[float64], ObliqueShockMaxDeflection, fc.ObliqueShockMaxDeflection[float32], ObliqueShockMaxDeflectionF32},
    {"oblique_shock_max_deflection_wave_angle", fc.ObliqueShockMaxDeflectionWaveAngle[float64], ObliqueShockMaxDeflectionWaveAngle, fc.ObliqueShockMaxDeflectionWaveAngle[float32], ObliqueShockMaxDeflectionWaveAngleF32},
    {"oblique_shock_sonic_wave_angle", fc.ObliqueShockSonicWaveAngle[float64], ObliqueShockSonicWaveAngle, fc.ObliqueShockSonicWaveAngle[float32], ObliqueShockSonicWaveAngleF32},
    {"oblique_shock_sonic_deflection", fc.ObliqueShockSonicDeflection[float64], ObliqueShockSonicDeflection, fc.ObliqueShockSonicDeflection[float32], ObliqueShockSonicDeflectionF32},
    {"prandtl_meyer_angle", fc.PrandtlMeyerAngle[float64], PrandtlMeyerAngle, fc.PrandtlMeyerAngle[float32], PrandtlMeyerAngleF32},
    {"prandtl_meyer_max_angle", fc.PrandtlMeyerMaxAngle[float64], PrandtlMeyerMaxAngle, fc.PrandtlMeyerMaxAngle[float32], PrandtlMeyerMaxAngleF32},
    {"prandtl_meyer_mach", fc.PrandtlMeyerMach[float64], PrandtlMeyerMach, fc.PrandtlMeyerMach[float32], PrandtlMeyerMachF32},
    {"expansion_fan_mach", fc.ExpansionFanMach[float64], ExpansionFanMach, fc.ExpansionFanMach[float32], ExpansionFanMachF32},
    {"mach_angle", fc.MachAngle[float64], MachAngle, fc.MachAngle[float32], MachAngleF32},
    {"fanno_temperature_ratio", fc.FannoTemperatureRatio[float64], FannoTemperatureRatio, fc.FannoTemperatureRatio[float32], FannoTemperatureRatioF32},
    {"fanno_pressure_ratio", fc.FannoPressureRatio[float64], FannoPressureRatio, fc.FannoPressureRatio[float32], FannoPressureRatioF32},
    {"fanno_density_ratio", fc.FannoDensityRatio[float64], FannoDensityRatio, fc.FannoDensityRatio[float32], FannoDensityRatioF32},
    {"fanno_velocity_ratio", fc.FannoVelocityRatio[float64], FannoVelocityRatio, fc.FannoVelocityRatio[float32], FannoVelocityRatioF32},
    {"fanno_total_pressure_ratio", fc.FannoTotalPressureRatio[float64], FannoTotalPressureRatio, fc.FannoTotalPressureRatio[float32], FannoTotalPressureRatioF32},
    {"fanno_friction_parameter", fc.FannoFrictionParameter[float64], FannoFrictionParameter, fc.FannoFrictionParameter[float32], FannoFrictionParameterF32},
    {"rayleigh_pressure_ratio", fc.RayleighPressureRatio[float64], RayleighPressureRatio, fc.RayleighPressureRatio[float32], RayleighPressureRatioF32},
    {"rayleigh_temperature_ratio", fc.RayleighTemperatureRatio[float64], RayleighTemperatureRatio, fc.RayleighTemperatureRatio[float32], RayleighTemperatureRatioF32},
    {"rayleigh_density_ratio", fc.RayleighDensityRatio[float64], RayleighDensityRatio, fc.RayleighDensityRatio[float32], RayleighDensityRatioF32},
    {"rayleigh_velocity_ratio", fc.RayleighVelocityRatio[float64], RayleighVelocityRatio, fc.RayleighVelocityRatio[float32], RayleighVelocityRatioF32},
    {"rayleigh_total_temperature_ratio", fc.RayleighTotalTemperatureRatio[float64], RayleighTotalTemperatureRatio, fc.RayleighTotalTemperatureRatio[float32], RayleighTotalTemperatureRatioF32},
    {"rayleigh_total_pressure_ratio", fc.RayleighTotalPressureRatio[float64], RayleighTotalPressureRatio, fc.RayleighTotalPressureRatio[float32], RayleighTotalPressureRatioF32},
    {"normal_shock_mach_from_pressure_ratio", fc.NormalShockMachFromPressureRatio[float64], NormalShockMachFromPressureRatio, fc.NormalShockMachFromPressureRatio[float32], NormalShockMachFromPressureRatioF32},
    {"normal_shock_mach_from_density_ratio", fc.NormalShockMachFromDensityRatio[float64], NormalShockMachFromDensityRatio, fc.NormalShockMachFromDensityRatio[float32], NormalShockMachFromDensityRatioF32},
    {"normal_shock_mach_from_temperature_ratio", fc.NormalShockMachFromTemperatureRatio[float64], NormalShockMachFromTemperatureRatio, fc.NormalShockMachFromTemperatureRatio[float32], NormalShockMachFromTemperatureRatioF32},
    {"normal_shock_mach_from_total_pressure_ratio", fc.NormalShockMachFromTotalPressureRatio[float64], NormalShockMachFromTotalPressureRatio, fc.NormalShockMachFromTotalPressureRatio[float32], NormalShockMachFromTotalPressureRatioF32},
    {"normal_shock_mach_from_downstream_mach", fc.NormalShockMachFromDownstreamMach[float64], NormalShockMachFromDownstreamMach, fc.NormalShockMachFromDownstreamMach[float32], NormalShockMachFromDownstreamMachF32},
    {"fanno_mach_from_temperature_ratio", fc.FannoMachFromTemperatureRatio[float64], FannoMachFromTemperatureRatio, fc.FannoMachFromTemperatureRatio[float32], FannoMachFromTemperatureRatioF32},
    {"fanno_mach_from_pressure_ratio", fc.FannoMachFromPressureRatio[float64], FannoMachFromPressureRatio, fc.FannoMachFromPressureRatio[float32], FannoMachFromPressureRatioF32},
    {"rayleigh_mach_from_pressure_ratio", fc.RayleighMachFromPressureRatio[float64], RayleighMachFromPressureRatio, fc.RayleighMachFromPressureRatio[float32], RayleighMachFromPressureRatioF32},
    {"fanno_mach_from_friction_parameter", fc.FannoMachFromFrictionParameter[float64], FannoMachFromFrictionParameter, fc.FannoMachFromFrictionParameter[float32], FannoMachFromFrictionParameterF32},
    {"fanno_mach_from_total_pressure_ratio", fc.FannoMachFromTotalPressureRatio[float64], FannoMachFromTotalPressureRatio, fc.FannoMachFromTotalPressureRatio[float32], FannoMachFromTotalPressureRatioF32},
    {"rayleigh_mach_from_total_temperature_ratio", fc.RayleighMachFromTotalTemperatureRatio[float64], RayleighMachFromTotalTemperatureRatio, fc.RayleighMachFromTotalTemperatureRatio[float32], RayleighMachFromTotalTemperatureRatioF32},
    {"rayleigh_mach_from_total_pressure_ratio", fc.RayleighMachFromTotalPressureRatio[float64], RayleighMachFromTotalPressureRatio, fc.RayleighMachFromTotalPressureRatio[float32], RayleighMachFromTotalPressureRatioF32},
    {"oblique_shock_wave_angle", fc.ObliqueShockWaveAngle[float64], ObliqueShockWaveAngle, fc.ObliqueShockWaveAngle[float32], ObliqueShockWaveAngleF32},
}

func invoke[T fc.Float](f any, branch string, a []T) (T, error) {
    switch f := f.(type) {
    case func(T) (T, error): return f(a[0])
    case func(T, T) (T, error): return f(a[0], a[1])
    case func(T, T, T) (T, error): return f(a[0], a[1], a[2])
    case func(T, T, fc.Regime) (T, error):
        r := fc.RegimeSubsonic
        if branch == "supersonic" { r = fc.RegimeSupersonic }
        if branch == "invalid" { r = fc.Regime(-1) }
        return f(a[0], a[1], r)
    case func(T, T, T, fc.ShockBranch) (T, error):
        b := fc.ShockBranchWeak
        if branch == "strong" { b = fc.ShockBranchStrong }
        if branch == "invalid" { b = fc.ShockBranch(-1) }
        return f(a[0], a[1], a[2], b)
    default: panic("unsupported signature")
    }
}

func number(s string) float64 {
    v, ok, err := fixture.Float(s)
    if err != nil || !ok { panic(fmt.Sprintf("invalid fixture number %q: %v", s, err)) }
    return v
}

func arguments[T fc.Float](table *fixture.Table, row []string) []T {
    a := make([]T, 0, 3)
    for _, column := range []string{"gamma", "a1", "a2"} {
        if s := row[table.Col(column)]; s != "-" { a = append(a, T(number(s))) }
    }
    return a
}

func errorKind(err error) string {
    var invalid *fc.InvalidInputError
    var noValue *fc.NoValueError
    var noConvergence *fc.NoConvergenceError
    switch {
    case err == nil: return "-"
    case errors.As(err, &invalid): return "InvalidInput:" + invalid.Name
    case errors.As(err, &noValue): return "NoValue"
    case errors.As(err, &noConvergence): return "NoConvergence"
    default: return "unexpected: " + err.Error()
    }
}

// Given every ABI function and fixture row, both implementations satisfy the oracle bounds.
func TestAgreement(t *testing.T) {
    replay[float64](t, "values.tsv", 0x1p-52, false)
    replay[float32](t, "values_f32.tsv", 0x1p-23, true)
}

func replay[T fc.Float](t *testing.T, file string, eps float64, f32 bool) {
    t.Helper()
    table, err := fixture.Read("../../tests/fixtures/" + file)
    if err != nil { t.Fatal(err) }
    equal, values, rows := 0, 0, 0
    for _, p := range functions {
        goFn, cFn := p.go64, p.c64
        if f32 { goFn, cFn = p.go32, p.c32 }
        seen := 0
        for _, row := range table.Rows {
            get := func(c string) string { return row[table.Col(c)] }
            if get("function") != p.name { continue }
            seen++; rows++
            a := arguments[T](table, row)
            g, ge := invoke(goFn, get("branch"), a)
            c, ce := invoke(cFn, get("branch"), a)
            if errorKind(ge) != get("error") || errorKind(ce) != get("error") {
                t.Errorf("%s %s %v: oracle %s, Go %v, cgo %v", file, p.name, a, get("error"), ge, ce)
                continue
            }
            if ge != nil { continue }
            values++
            if math.Float64bits(float64(g)) == math.Float64bits(float64(c)) { equal++ }
            o := number(get("o"))
            bound := number(get("k")) * eps * number(get("scale"))
            if !(math.Abs(float64(g)-o) <= bound && math.Abs(float64(c)-o) <= bound && math.Abs(float64(g)-float64(c)) <= 2*bound) {
                t.Errorf("%s %s %v: Go %g cgo %g oracle %g bound %g", file, p.name, a, g, c, o, bound)
            }
        }
        if seen == 0 { t.Errorf("no fixture rows for %s", p.name) }
    }
    t.Logf("%s: %d rows, %d values, %d equal bits", file, rows, values, equal)
}

func firstGood(tb testing.TB, name string) (*fixture.Table, []string) {
    tb.Helper()
    table, err := fixture.Read("../../tests/fixtures/values.tsv")
    if err != nil { tb.Fatal(err) }
    for _, row := range table.Rows {
        if row[table.Col("function")] == name && row[table.Col("error")] == "-" { return table, row }
    }
    tb.Fatalf("no valid fixture for %s", name)
    return nil, nil
}

// Given invalid inputs, errors.As exposes the same input name in both packages.
func TestInvalidInputs(t *testing.T) {
    for _, p := range functions {
        table, row := firstGood(t, p.name)
        a := arguments[float64](table, row)
        b := row[table.Col("branch")]
        for i := range a {
            saved := a[i]
            for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1} {
                a[i] = bad
                _, ge := invoke(p.go64, b, a)
                _, ce := invoke(p.c64, b, a)
                var invalid *fc.InvalidInputError
                if !errors.As(ce, &invalid) || invalid.Reason == "" || errorKind(ce) != errorKind(ge) {
                    t.Errorf("%s input %d: Go %v, cgo %v", p.name, i, ge, ce)
                }
            }
            a[i] = saved
        }
        if b != "-" {
            _, ge := invoke(p.go64, "invalid", a)
            _, ce := invoke(p.c64, "invalid", a)
            if errorKind(ge) != errorKind(ce) || !errors.Is(ce, fc.ErrInvalidInput) { t.Errorf("%s: Go %v, cgo %v", p.name, ge, ce) }
        }
    }
}

// Given eight concurrent callers, each receives its own value or error record.
func TestConcurrentCalls(t *testing.T) {
    var wg sync.WaitGroup
    for worker := range 8 {
        wg.Add(1)
        go func() {
            defer wg.Done()
            mach := float64(worker + 1)
            want, err := fc.IsentropicTemperatureRatio(1.4, mach)
            if err != nil { t.Error(err); return }
            for range 100 {
                got, err := IsentropicTemperatureRatio(1.4, mach)
                if err != nil || got != want { t.Errorf("worker %d: got %g %v, want %g", worker, got, err, want) }
                gamma, badMach, name := 1.4, -mach, "mach"
                if worker%2 == 0 { gamma, name = 1, "gamma" }
                _, err = IsentropicTemperatureRatio(gamma, badMach)
                var invalid *fc.InvalidInputError
                if !errors.As(err, &invalid) || invalid.Name != name || invalid.Reason == "" { t.Errorf("worker %d: wrong error %v", worker, err) }
            }
        }()
    }
    wg.Wait()
}

var benchmarkValue float64

func benchmark(b *testing.B, name string, f func(float64, float64) (float64, error)) {
    table, row := firstGood(b, name)
    a := arguments[float64](table, row)
    b.ResetTimer()
    for range b.N {
        v, err := f(a[0], a[1])
        if err != nil { b.Fatal(err) }
        benchmarkValue = v
    }
}

func BenchmarkRayleighPressureRatioGo(b *testing.B) { benchmark(b, "rayleigh_pressure_ratio", fc.RayleighPressureRatio[float64]) }
func BenchmarkRayleighPressureRatioCgo(b *testing.B) { benchmark(b, "rayleigh_pressure_ratio", RayleighPressureRatio) }
func BenchmarkIsentropicTemperatureRatioGo(b *testing.B) { benchmark(b, "isentropic_temperature_ratio", fc.IsentropicTemperatureRatio[float64]) }
func BenchmarkIsentropicTemperatureRatioCgo(b *testing.B) { benchmark(b, "isentropic_temperature_ratio", IsentropicTemperatureRatio) }

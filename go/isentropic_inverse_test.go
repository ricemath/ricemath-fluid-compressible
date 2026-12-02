package fluidcompressible

import (
	"errors"
	"math"
	"testing"
)

func replayIsentropicInverse[T Float](t *testing.T) {
	t.Helper()
	names := []string{"temperature_ratio", "pressure_ratio", "density_ratio", "area_ratio"}
	functions := []any{IsentropicMachFromTemperatureRatio[T], IsentropicMachFromPressureRatio[T], IsentropicMachFromDensityRatio[T], IsentropicMachFromAreaRatio[T]}
	counts := [4][2]int{{121, 13}, {115, 13}, {115, 13}, {121, 19}}
	if is32[T]() {
		counts = [4][2]int{{121, 13}, {110, 13}, {112, 13}, {118, 19}}
	}
	for i, f := range functions {
		r := replay[T](t, "isentropic_mach_from_"+names[i], f)
		t.Logf("%s: %+v", names[i], r)
		require(t, r.rows == counts[i][0] && r.errorRows == counts[i][1], names[i], r)
	}
}

func TestIsentropicMachFromAreaRatioReplayF64(t *testing.T) { replayIsentropicInverse[float64](t) }
func TestIsentropicMachFromAreaRatioReplayF32(t *testing.T) { replayIsentropicInverse[float32](t) }

func TestIsentropicMachFromDensityRatioRoundTripReturnsTheMachNumber(t *testing.T) {
	for _, g := range []float64{1.4, 1.1, 5.0 / 3} {
		for _, m := range []float64{0.05, 0.5, 2, 8} {
			branch := choose(m < 1, RegimeSubsonic, RegimeSupersonic)
			results := []float64{
				must(IsentropicMachFromTemperatureRatio(g, must(IsentropicTemperatureRatio(g, m)))),
				must(IsentropicMachFromPressureRatio(g, must(IsentropicPressureRatio(g, m)))),
				must(IsentropicMachFromDensityRatio(g, must(IsentropicDensityRatio(g, m)))),
				must(IsentropicMachFromAreaRatio(g, must(IsentropicAreaRatio(g, m)), branch)),
			}
			for _, got := range results {
				require(t, math.Abs(got-m) <= 1e-10*m, g, m, got)
			}
		}
	}
}

func TestIsentropicMachFromAreaRatioOfOneIsMachOneOnBothBranches(t *testing.T) {
	for _, branch := range []Regime{RegimeSubsonic, RegimeSupersonic} {
		require(t, must(IsentropicMachFromAreaRatio(1.4, 1.0, branch)) == 1, branch)
	}
}

func TestIsentropicMachFromPressureRatioBelowOneHasNoMachNumber(t *testing.T) {
	for _, f := range []func(float64, float64) (float64, error){IsentropicMachFromTemperatureRatio[float64], IsentropicMachFromPressureRatio[float64], IsentropicMachFromDensityRatio[float64]} {
		_, err := f(1.4, 0.5)
		require(t, errors.Is(err, ErrNoValue), err)
	}
	for _, branch := range []Regime{RegimeSubsonic, RegimeSupersonic} {
		_, err := IsentropicMachFromAreaRatio(1.4, 0.5, branch)
		require(t, errors.Is(err, ErrNoValue), err)
	}
}

func TestIsentropicMachFromTemperatureRatioOfOneIsMachZero(t *testing.T) {
	require(t, must(IsentropicMachFromTemperatureRatio(1.4, 1.0)) == 0, "temperature ratio one")
}
